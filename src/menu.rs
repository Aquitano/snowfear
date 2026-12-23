//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    controls::{Controls, Press},
    effects::Say,
    gear::{Gear, Kit},
    player::Player,
    run::{Destination, NAMES, Run, Screen, Upgrade},
    sky::{clock, part_of_day},
    sound::Cue,
    stops::Stop,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    Bench,
    Pause,
    Kit,
}

#[derive(Resource, Default)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    /// The player it belongs to.
    pub who: usize,
    /// Who is out there while it is read. The train does not leave without them.
    pub outside: Option<usize>,
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    /// Whether this player has to stand still for it. The other one can go on.
    pub fn holds(&self, who: usize) -> bool {
        match self.kind {
            None => false,
            Some(MenuKind::Pause | MenuKind::Kit) => true,
            Some(MenuKind::Routes | MenuKind::Bench) => self.who == who,
        }
    }

    /// Whether this player can work it.
    pub fn listens_to(&self, who: usize) -> bool {
        self.kind == Some(MenuKind::Pause) || self.who == who
    }

    pub fn open(&mut self, kind: MenuKind, who: usize) {
        *self = Self {
            kind: Some(kind),
            cursor: 0,
            who,
            outside: self.outside,
        };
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
            (Some(kind), None) => kind.note(run, self.who),
        }
    }

    fn waits_for(&self) -> Option<usize> {
        self.outside.filter(|_| self.kind == Some(MenuKind::Routes))
    }
}

/// What the mouse does on the open page.
#[derive(Resource, Default)]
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

    fn note(self, run: &Run, who: usize) -> String {
        match self {
            MenuKind::Bench if run.is_together() => {
                format!("You have {} scrap. This is for {}.", run.scrap, NAMES[who])
            }
            MenuKind::Kit if run.is_together() => format!("{} chooses.", NAMES[who]),
            MenuKind::Routes => format!("The engine burns coal. You have {}.", run.coal),
            MenuKind::Bench => format!("You have {} scrap.", run.scrap),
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
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<Cue>,
    mut screen: ResMut<NextState<Screen>>,
    mouse: Res<Mouse>,
    mut in_trouble: Local<Vec<usize>>,
    mut players: Query<(&Player, &mut Controls)>,
) {
    let known = std::mem::take(&mut *in_trouble);
    in_trouble.extend(
        players
            .iter()
            .filter(|(player, _)| player.held || !player.is_up())
            .map(|(player, _)| player.who),
    );
    // Nobody reads on when the other one falls or is grabbed, or they would miss the call.
    let is_called = in_trouble
        .iter()
        .any(|who| *who != menu.who && !known.contains(who));
    let outside = players.iter().find(|(player, _)| !player.aboard);
    menu.outside = outside.map(|(player, _)| player.who);
    let mut wants = Wants::default();
    for (player, controls) in &players {
        if menu.is_open() && menu.listens_to(player.who) {
            wants.cancel |= controls.cancel || controls.pause;
            wants.confirm |= controls.confirm;
            wants.step += controls.step;
            wants.digit = wants.digit.or(controls.digit);
        }
    }
    let is_furniture = matches!(menu.kind, Some(MenuKind::Routes | MenuKind::Bench));
    // Somebody reading closes the page with this key. The other one still wants to pause.
    let pausing = players
        .iter()
        .find(|(_, controls)| controls.pause)
        .filter(|_| menu.kind.is_none() || is_furniture && !wants.cancel);
    if let Some((player, _)) = pausing {
        menu.open(MenuKind::Pause, player.who);
        cues.write(Cue::MenuOpen);
        return;
    }
    let Some(kind) = menu.kind else {
        return;
    };
    // Walking off closes what stands in the car, and so does somebody grabbing the player.
    let torn_away = players
        .iter()
        .any(|(player, _)| player.who == menu.who && (player.dazed > 0.0 || !player.is_up()));
    let closes = wants.cancel || mouse.clicked && mouse.beside;
    if kind != MenuKind::Kit && closes
        || is_furniture && (wants.step.x != 0 || torn_away || is_called)
    {
        menu.kind = None;
        cues.write(Cue::MenuClose);
        for (_, mut controls) in &mut players {
            // On a gamepad the button that closes a page also drops things.
            controls.drop = Press::default();
        }
        return;
    }
    let who = menu.who;
    let rows = menu.rows(&run);
    let sideways = kind == MenuKind::Kit;
    let step = wants.step.y + if sideways { wants.step.x } else { 0 };
    if step != 0 {
        menu.cursor = (menu.cursor as i32 + step).rem_euclid(rows.len() as i32) as usize;
        cues.write(Cue::MenuMove);
    }
    let by_digit = wants.digit.filter(|digit| *digit < rows.len());
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let under_mouse = mouse.row.filter(|row| *row < rows.len());
    if let Some(row) = under_mouse
        && menu.cursor != row
    {
        menu.cursor = row;
        cues.write(Cue::MenuMove);
    }
    let confirmed = by_digit.is_some() || mouse.clicked && under_mouse.is_some() || wants.confirm;
    if !confirmed {
        return;
    }
    if !rows[menu.cursor].enabled {
        cues.write(Cue::MenuRefuse);
        return;
    }
    cues.write(Cue::MenuConfirm);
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
            cues.write(Cue::Repair);
        }
        MenuKind::Kit => {
            run.crew[who].equip(Kit::ALL[menu.cursor]);
            menu.kind = None;
            if who + 1 < run.crew.len() {
                menu.open(MenuKind::Kit, who + 1);
                return;
            }
            say.write(Say::new(if run.is_together() {
                "Home, for two. Half of what stands here is yours. Remember how it looks."
            } else {
                "Home. One car of it, anyway. The rest is still frozen shut."
            }));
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

/// What everybody who can work the page asks of it.
#[derive(Default)]
struct Wants {
    cancel: bool,
    confirm: bool,
    step: IVec2,
    digit: Option<usize>,
}

/// The world stands still behind the pause page only. Other menus are part of the world.
pub fn hold_time(menu: Res<Menu>, mut time: ResMut<Time<Virtual>>) {
    let paused = menu.kind == Some(MenuKind::Pause);
    if paused != time.is_paused() {
        if paused { time.pause() } else { time.unpause() }
    }
}
