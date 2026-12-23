//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    controls::Controls,
    effects::Say,
    furnish::{Placing, What},
    gear::Gear,
    player::Player,
    run::{Destination, Journey, NAMES, Run, Screen, Upgrade},
    sky::{clock, part_of_day},
    sound::{By, Cue},
    stops::Stop,
    train::{BUILT, Kind},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    Bench,
    Pause,
    Build,
}

/// How many rows a page shows at once.
pub const ROWS: usize = 5;

/// What one player reads.
#[derive(Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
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
        if matches!(
            self.kind,
            Some(MenuKind::Routes | MenuKind::Bench | MenuKind::Build)
        ) {
            self.kind = None;
        }
    }

    /// The first row that is shown. A long list moves on with the cursor.
    pub fn first_row(&self) -> usize {
        (self.cursor + 1).saturating_sub(ROWS)
    }

    /// What can be chosen on the open page.
    pub fn rows(&self, run: &Run, who: usize) -> Vec<MenuRow> {
        let mut rows = self
            .kind
            .map_or(Vec::new(), |kind| menu_rows(kind, run, who));
        for row in &mut rows {
            row.enabled &= self.waits_for().is_none();
        }
        rows
    }

    /// Next to the title.
    pub fn note(&self, run: &Run) -> String {
        match (self.kind, self.waits_for()) {
            (None, _) => String::new(),
            (_, Some(who)) => format!("Waiting for {}.", NAMES[who]),
            (Some(kind), None) => kind.note(run),
        }
    }

    fn waits_for(&self) -> Option<usize> {
        self.outside.filter(|_| self.kind == Some(MenuKind::Routes))
    }
}

/// One for each player.
#[derive(Resource, Default)]
pub struct Menus(pub [Menu; 2]);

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
            MenuKind::Routes => "ROUTE",
            MenuKind::Bench => "BENCH",
            MenuKind::Pause => "PAUSE",
            MenuKind::Build => "BUILD",
        }
    }

    fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => format!("Coal: {}", run.coal),
            MenuKind::Bench => format!("Scrap: {}", run.scrap),
            MenuKind::Pause if run.is_together() => "Both players must pause.".into(),
            MenuKind::Pause => String::new(),
            MenuKind::Build => format!("Wood: {}  Scrap: {}", run.wood, run.scrap),
        }
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "hours", "arrival"],
            MenuKind::Bench => ["scrap", "", ""],
            MenuKind::Build => ["wood", "scrap", ""],
            MenuKind::Pause => [""; 3],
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
                        ("The Gap", "The south line. Nobody comes back.")
                    }
                    Destination::Gap => ("The Gap", "Snowed in. Repair the plough."),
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
                    Upgrade::Gear(Gear::Flare) => {
                        ("Flare", "Drives them back. Burns what it touches.")
                    }
                    Upgrade::Gear(Gear::FireCan) => {
                        ("Fire can", "A short fire outside. It draws them close.")
                    }
                    Upgrade::Bag => ("Bigger bag", "Carry six items."),
                    Upgrade::Lining => ("Coat lining", "Lose less warmth outside."),
                    Upgrade::Cleats => ("Ice cleats", "Walk faster."),
                };
                let owned = run.crew[who].owns(upgrade);
                MenuRow {
                    label: name.into(),
                    cells: [
                        match owned {
                            true => "owned".into(),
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
        MenuKind::Build => {
            let found = run.unpacked.iter().map(|kind| MenuRow {
                label: capital(kind.make().name),
                cells: default(),
                detail: kind.make().about,
                enabled: true,
            });
            let built = BUILT.iter().map(|&kind| {
                let make = kind.make();
                let is_heated = |car| run.is_heated(car);
                let is_needed = kind != Kind::Stove || !(0..run.cars_open).all(is_heated);
                let number = |amount: u32| match amount {
                    0 => String::new(),
                    _ => amount.to_string(),
                };
                MenuRow {
                    label: capital(make.name),
                    cells: [
                        number(make.cost.wood),
                        number(make.cost.scrap),
                        String::new(),
                    ],
                    detail: if is_needed {
                        make.about
                    } else {
                        "Every open car has one."
                    },
                    enabled: is_needed && run.can_afford(make.cost),
                }
            });
            found.chain(built).collect()
        }
        MenuKind::Pause => [("Keep going", ""), ("Start over", "End this run.")]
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

fn capital(name: &str) -> String {
    let (first, rest) = name.split_at(1);
    first.to_uppercase() + rest
}

pub fn use_menu(
    mut menus: ResMut<Menus>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut screen: ResMut<NextState<Screen>>,
    mut players: Query<(&mut Player, &Controls)>,
) {
    let outside: Vec<usize> = players
        .iter()
        .filter(|(player, _)| !player.aboard)
        .map(|(player, _)| player.who)
        .collect();
    for (mut player, controls) in &mut players {
        let who = player.who;
        let mut cue = |cue| {
            cues.write(By(who, cue));
        };
        let menu = &mut menus.0[who];
        menu.outside = outside.iter().find(|other| **other != who).copied();
        let Some(kind) = menu.kind else {
            if controls.pause {
                menu.open(MenuKind::Pause);
                cue(Cue::MenuOpen);
            }
            continue;
        };
        // Walking off closes what stands in the car, and so does somebody grabbing the player.
        let is_furniture = matches!(kind, MenuKind::Routes | MenuKind::Bench | MenuKind::Build);
        let torn_away = player.dazed > 0.0 || !player.is_up();
        // The other one has set the points already.
        let too_late = kind == MenuKind::Routes && matches!(run.journey, Journey::Leg { .. });
        let mouse = &controls.mouse;
        let closes = controls.pause || mouse.clicked && mouse.beside;
        if closes || is_furniture && (controls.step.x != 0 || torn_away || too_late) {
            menu.kind = None;
            cue(Cue::MenuClose);
            continue;
        }
        let rows = menu.rows(&run, who);
        // The other one may have put up a find that was listed here.
        menu.cursor = menu.cursor.min(rows.len() - 1);
        let step = controls.step.y;
        if step != 0 {
            menu.cursor = (menu.cursor as i32 + step).rem_euclid(rows.len() as i32) as usize;
            cue(Cue::MenuMove);
        }
        // Keys and mouse mean the rows that are shown.
        let first = menu.first_row();
        let by_digit = (controls.digit.map(|digit| first + digit)).filter(|row| *row < rows.len());
        if let Some(row) = by_digit {
            menu.cursor = row;
        }
        let under_mouse = (mouse.row.map(|row| first + row)).filter(|row| *row < rows.len());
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
                    Destination::Stop(stop) => Say::new(format!("Route set for {}.", stop.name())),
                    Destination::Gap => Say::new("Route set for the Gap."),
                });
            }
            MenuKind::Bench => {
                run.buy(who, Upgrade::ALL[menu.cursor]);
                cue(Cue::Repair);
            }
            MenuKind::Build => {
                let what = match menu.cursor.checked_sub(run.unpacked.len()) {
                    None => What::Unpacked(run.unpacked[menu.cursor]),
                    Some(built) => What::New(BUILT[built]),
                };
                player.placing = Some(Placing::new(what));
                menu.kind = None;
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
