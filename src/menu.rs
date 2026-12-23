//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    controls::Controls,
    effects::Say,
    gear::{Gear, Kit},
    player::Player,
    run::{Destination, Journey, NAMES, Run, Screen, Upgrade},
    sky::{clock, part_of_day},
    sound::{By, Cue},
    stops::Stop,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    Bench,
    Pause,
    Kit,
}

/// What one player reads.
#[derive(Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    who: usize,
    /// Who is out there while it is read. The train does not leave without them.
    outside: Option<usize>,
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn open(&mut self, kind: MenuKind) {
        self.kind = Some(kind);
        self.cursor = 0;
    }

    /// Puts away what stands in the car, because they are needed elsewhere.
    pub fn look_up(&mut self) {
        if matches!(self.kind, Some(MenuKind::Routes | MenuKind::Bench)) {
            self.kind = None;
        }
    }

    /// What can be chosen on the open page.
    pub fn rows(&self, run: &Run) -> Vec<MenuRow> {
        let mut rows = self
            .kind
            .map_or(Vec::new(), |kind| menu_rows(kind, run, self.who));
        for row in &mut rows {
            row.enabled &= self.waits_for().is_none();
        }
        rows
    }

    /// Next to the title.
    pub fn note(&self, run: &Run) -> String {
        match (self.kind, self.waits_for()) {
            (None, _) => String::new(),
            (_, Some(who)) => format!("The train waits for {}.", NAMES[who]),
            (Some(kind), None) => kind.note(run),
        }
    }

    fn waits_for(&self) -> Option<usize> {
        self.outside.filter(|_| self.kind == Some(MenuKind::Routes))
    }
}

/// One for each player.
#[derive(Resource)]
pub struct Menus(pub [Menu; 2]);

impl Default for Menus {
    fn default() -> Self {
        Self([0, 1].map(|who| Menu { who, ..default() }))
    }
}

impl Menus {
    /// Whether this player has to stand still for a page.
    pub fn holds(&self, who: usize) -> bool {
        self.0[who].is_open()
    }

    /// The world stands still when everybody pauses. Other pages are part of the world.
    pub fn is_paused(&self, players: usize) -> bool {
        self.0[..players]
            .iter()
            .all(|menu| menu.kind == Some(MenuKind::Pause))
    }
}

/// What the mouse does on the open page.
#[derive(Resource, Default, Clone, Debug)]
pub struct Mouse {
    /// The row under it, if it has just moved or clicked.
    pub row: Option<usize>,
    pub clicked: bool,
    /// It is not over the page.
    pub beside: bool,
}

pub struct MenuRow {
    pub label: String,
    /// Under the headings of the page.
    pub cells: [String; 3],
    pub detail: &'static str,
    pub enabled: bool,
}

impl MenuKind {
    pub fn title(self) -> &'static str {
        match self {
            MenuKind::Routes => "WHERE TO",
            MenuKind::Bench => "WORKBENCH",
            MenuKind::Pause => "PAUSED",
            MenuKind::Kit => "WHAT DID YOU KEEP?",
        }
    }

    fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => format!("The engine burns coal. You have {}.", run.coal),
            MenuKind::Bench => format!("You have {} scrap.", run.scrap),
            MenuKind::Pause if run.is_together() => "The train goes on until both pause.".into(),
            MenuKind::Pause => String::new(),
            MenuKind::Kit => "One coat, one job, one set of tools.".into(),
        }
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "hours", "you arrive"],
            MenuKind::Bench => ["scrap", "", ""],
            MenuKind::Pause | MenuKind::Kit => [""; 3],
        }
    }
}

const DESTINATIONS: [Destination; 4] = [
    Destination::Stop(Stop::Halt),
    Destination::Stop(Stop::Post),
    Destination::Stop(Stop::ColdStore),
    Destination::Gap,
];

fn menu_rows(kind: MenuKind, run: &Run, who: usize) -> Vec<MenuRow> {
    match kind {
        MenuKind::Routes => DESTINATIONS
            .iter()
            .map(|&to| {
                let (name, detail) = match to {
                    Destination::Stop(stop) => (stop.name(), stop.about()),
                    Destination::Gap if run.plough => {
                        ("The Gap", "The line south. Nobody has come back up it.")
                    }
                    Destination::Gap => (
                        "The Gap",
                        "The line south is snowed in. It needs a working plough.",
                    ),
                };
                let hours = Run::travel_hours(to);
                let arrival = run.hour + hours;
                MenuRow {
                    label: name.into(),
                    cells: [
                        run.coal_cost(to).to_string(),
                        format!("{hours:.0}"),
                        format!("{}, {}", clock(arrival), part_of_day(arrival)),
                    ],
                    detail,
                    enabled: run.can_travel(to),
                }
            })
            .collect(),
        MenuKind::Bench => Upgrade::ALL
            .iter()
            .map(|&upgrade| {
                let (name, detail) = match upgrade {
                    Upgrade::Gear(Gear::Flare) => (
                        "Flare",
                        "They keep away from it. It burns whatever you hold it to.",
                    ),
                    Upgrade::Gear(Gear::FireCan) => (
                        "Fire can",
                        "Warm for half a minute, outside. They come to look.",
                    ),
                    Upgrade::Gear(Gear::BellLine) => (
                        "Bell line",
                        "Rings once when something passes, and trips it. Works aboard too.",
                    ),
                    Upgrade::Bag => ("Bigger bag", "Carry six things instead of four."),
                    Upgrade::Lining => ("Coat lining", "You lose a third less warmth outside."),
                    Upgrade::Cleats => ("Ice cleats", "You walk faster."),
                };
                let owned = run.crew[who].owns(upgrade);
                MenuRow {
                    label: name.into(),
                    cells: [
                        match owned {
                            true => "done".into(),
                            false => upgrade.cost().to_string(),
                        },
                        String::new(),
                        String::new(),
                    ],
                    detail,
                    enabled: !owned && run.scrap >= upgrade.cost(),
                }
            })
            .collect(),
        MenuKind::Kit => Kit::ALL
            .iter()
            .map(|kit| MenuRow {
                label: kit.name().into(),
                cells: default(),
                detail: kit.about(),
                enabled: true,
            })
            .collect(),
        MenuKind::Pause => [
            ("Keep going", ""),
            ("Start over", "This run is lost. Back to the title."),
        ]
        .into_iter()
        .map(|(label, detail)| MenuRow {
            label: label.into(),
            cells: default(),
            detail,
            enabled: true,
        })
        .collect(),
    }
}

pub fn use_menu(
    mut menus: ResMut<Menus>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut screen: ResMut<NextState<Screen>>,
    players: Query<(&Player, &Controls)>,
) {
    for (player, controls) in &players {
        let who = player.who;
        let mut cue = |cue| {
            cues.write(By(who, cue));
        };
        let menu = &mut menus.0[who];
        menu.outside = players
            .iter()
            .find(|(other, _)| other.who != who && !other.aboard)
            .map(|(other, _)| other.who);
        let Some(kind) = menu.kind else {
            if controls.pause {
                menu.open(MenuKind::Pause);
                cue(Cue::MenuOpen);
            }
            continue;
        };
        // Walking off closes what stands in the car, and so does somebody grabbing the player.
        let is_furniture = matches!(kind, MenuKind::Routes | MenuKind::Bench);
        let torn_away = player.dazed > 0.0 || !player.is_up();
        // The other one has set the points already.
        let too_late = kind == MenuKind::Routes && matches!(run.journey, Journey::Leg { .. });
        let mouse = &controls.mouse;
        let closes = controls.pause || mouse.clicked && mouse.beside;
        if kind != MenuKind::Kit && closes
            || is_furniture && (controls.step.x != 0 || torn_away || too_late)
        {
            menu.kind = None;
            cue(Cue::MenuClose);
            continue;
        }
        let rows = menu.rows(&run);
        let sideways = if kind == MenuKind::Kit {
            controls.step.x
        } else {
            0
        };
        let step = controls.step.y + sideways;
        if step != 0 {
            menu.cursor = (menu.cursor as i32 + step).rem_euclid(rows.len() as i32) as usize;
            cue(Cue::MenuMove);
        }
        let by_digit = controls.digit.filter(|digit| *digit < rows.len());
        if let Some(row) = by_digit {
            menu.cursor = row;
        }
        let under_mouse = mouse.row.filter(|row| *row < rows.len());
        if let Some(row) = under_mouse
            && menu.cursor != row
        {
            menu.cursor = row;
            cue(Cue::MenuMove);
        }
        let clicked = mouse.clicked && under_mouse.is_some();
        if by_digit.is_none() && !clicked && !controls.confirm {
            continue;
        }
        if !rows[menu.cursor].enabled {
            cue(Cue::MenuRefuse);
            continue;
        }
        cue(Cue::MenuConfirm);
        match kind {
            MenuKind::Routes => {
                let to = DESTINATIONS[menu.cursor];
                run.depart(to);
                menu.kind = None;
                say.write(match to {
                    Destination::Stop(stop) => Say::new(format!("Points set for {}.", stop.name())),
                    Destination::Gap => {
                        Say::new("Points set for the Gap. Whatever is aboard crosses with you.")
                    }
                });
            }
            MenuKind::Bench => {
                run.buy(who, Upgrade::ALL[menu.cursor]);
                cue(Cue::Repair);
            }
            MenuKind::Kit => {
                run.crew[who].equip(Kit::ALL[menu.cursor]);
                menu.kind = None;
                say.write(Say::to(
                    who,
                    if run.is_together() {
                        "Home, for two. Half of what stands here is yours. Remember how it looks."
                    } else {
                        "Home. One car of it, anyway. The rest is still frozen shut."
                    },
                ));
            }
            MenuKind::Pause => {
                let start_over = menu.cursor == 1;
                menu.kind = None;
                if start_over {
                    screen.set(Screen::Title);
                }
            }
        }
    }
}
