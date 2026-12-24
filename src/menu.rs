//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    controls::Controls,
    effects::{Banner, Say},
    furnish::{Placing, What},
    learn::Recipe,
    player::Player,
    rival::Radio,
    run::{Job, Journey, Loot, Run, Screen},
    sound::{By, Cue, by},
    strangers::Stranger,
    train::{Cost, Kind},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    /// What this kind of bench can make.
    Bench(Kind),
    Build,
    /// Three cards, one of them stays.
    Learn,
    Pause,
}

/// How many rows a page shows at once.
pub const ROWS: usize = 6;

#[derive(Resource, Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    /// Seconds it has been open.
    age: f32,
}

/// A page that opens by itself takes no key before this, so nobody chooses what they have not seen.
const TIME_TO_LOOK: f32 = 0.45;

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn stops_the_world(&self) -> bool {
        matches!(self.kind, Some(MenuKind::Pause | MenuKind::Learn))
    }

    /// The cursor starts on the first thing that can be chosen.
    pub fn open(&mut self, kind: MenuKind, run: &Run) {
        let rows = menu_rows(kind, run);
        *self = Self {
            kind: Some(kind),
            cursor: rows.iter().position(|row| row.enabled).unwrap_or(0),
            ..default()
        };
    }

    /// The first row that is shown. A long list moves on with the cursor.
    pub fn first_row(&self) -> usize {
        (self.cursor + 1).saturating_sub(ROWS)
    }

    /// What can be chosen on the open page.
    pub fn rows(&self, run: &Run) -> Vec<MenuRow> {
        self.kind.map_or(Vec::new(), |kind| menu_rows(kind, run))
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
            MenuKind::Bench(Kind::Stand) => "GUN STAND",
            MenuKind::Bench(_) => "WORKBENCH",
            MenuKind::Build => "BUILD",
            MenuKind::Learn => "YOU LEARN",
            MenuKind::Pause => "PAUSE",
        }
    }

    pub fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => format!("{:.0} seconds ahead", run.rival.gap),
            MenuKind::Learn if run.trips == 0 && run.level == 1 => {
                "You have been here before.".into()
            }
            MenuKind::Learn => format!("Level {}. Take one.", run.level),
            MenuKind::Bench(_) | MenuKind::Build => {
                format!("Wood: {}  Scrap: {}", run.wood, run.scrap)
            }
            MenuKind::Pause => String::new(),
        }
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "wood", "scrap"],
            MenuKind::Bench(_) | MenuKind::Build => ["wood", "scrap", ""],
            MenuKind::Learn => ["", "", " "],
            MenuKind::Pause => [""; 3],
        }
    }
}

fn dots(count: u8) -> String {
    "*".repeat(count as usize)
}

fn prices(cost: Cost) -> [String; 3] {
    let number = |amount: u32| match amount {
        0 => String::new(),
        _ => amount.to_string(),
    };
    [number(cost.wood), number(cost.scrap), String::new()]
}

fn recipes(run: &Run, bench: Kind) -> Vec<Recipe> {
    run.known
        .iter()
        .copied()
        .filter(|recipe| recipe.bench() == bench && !run.has_made(*recipe))
        .collect()
}

fn menu_rows(kind: MenuKind, run: &Run) -> Vec<MenuRow> {
    let plain = |label: &str, detail: &'static str| MenuRow {
        label: label.into(),
        cells: default(),
        detail,
        enabled: true,
    };
    match kind {
        MenuKind::Routes if matches!(run.journey, Journey::Leg { .. }) => vec![
            plain("Leave it", "Keep driving."),
            MenuRow {
                enabled: !run.rival.is_called && run.rival.phase.is_none(),
                ..plain("Blow the whistle", "It will hear you, and come at once.")
            },
        ],
        MenuKind::Routes => run
            .forks
            .iter()
            .map(|fork| {
                let [coal, wood, scrap] = fork.stop.riches();
                MenuRow {
                    label: fork.stop.name().into(),
                    cells: [dots(coal), dots(wood), dots(scrap)],
                    detail: if fork.has_a_queue {
                        "Many tracks in the snow there. All of them end."
                    } else {
                        fork.stop.about()
                    },
                    enabled: true,
                }
            })
            .collect(),
        MenuKind::Bench(bench) => {
            let recipes = recipes(run, bench);
            if recipes.is_empty() {
                return vec![MenuRow {
                    enabled: false,
                    ..plain(
                        "Nothing to make",
                        "Drawings are in the chests of the other train.",
                    )
                }];
            }
            recipes
                .into_iter()
                .map(|recipe| {
                    let is_lying_there = run.job(bench).is_some_and(|job| job.recipe == recipe);
                    MenuRow {
                        label: if is_lying_there {
                            format!("{} (begun)", recipe.name())
                        } else {
                            recipe.name().into()
                        },
                        cells: prices(recipe.cost()),
                        detail: recipe.about(),
                        enabled: true,
                    }
                })
                .collect()
        }
        MenuKind::Build => {
            let found = run
                .unpacked
                .iter()
                .map(|kind| plain(kind.make().title, kind.make().about));
            let plans = run.plans.iter().map(|&kind| {
                let make = kind.make();
                // A second watchdog is always welcome.
                let is_there =
                    kind != Kind::Watchdog && run.belongings.iter().any(|thing| thing.kind == kind);
                MenuRow {
                    label: make.title.into(),
                    cells: prices(make.cost),
                    detail: if is_there {
                        "You have one."
                    } else {
                        make.about
                    },
                    enabled: !is_there,
                }
            });
            found.chain(plans).collect()
        }
        MenuKind::Learn => run
            .cards
            .iter()
            .map(|card| MenuRow {
                cells: [String::new(), String::new(), card.kind().into()],
                ..plain(&format!("{}\n{}", card.name(), card.about()), "")
            })
            .collect(),
        MenuKind::Pause => vec![plain("Keep going", ""), plain("Give up", "End this round.")],
    }
}

/// Offers something to learn as soon as nothing is after the player.
pub fn offer_lessons(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut menu: ResMut<Menu>,
    player: Single<&Player>,
    strangers: Query<&Stranger>,
    banner: Res<Banner>,
    mut calm_for: Local<f32>,
) {
    let is_calm = !strangers.iter().any(|other| other.is_hunting())
        && player.leap.is_none()
        && player.placing.is_none()
        // What has just been finished has its moment first.
        && banner.left <= 0.0;
    *calm_for = if is_calm {
        *calm_for + time.delta_secs()
    } else {
        0.0
    };
    let is_due = run.lessons > 0 && run.ending.is_none() && *calm_for > 0.9;
    if !is_due || menu.is_open() {
        return;
    }
    run.deal_cards();
    if run.cards.is_empty() {
        run.lessons = 0;
        return;
    }
    menu.open(MenuKind::Learn, &run);
}

pub fn use_menu(
    time: Res<Time<Real>>,
    controls: Res<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    mut screen: ResMut<NextState<Screen>>,
    mut player: Single<&mut Player>,
) {
    let Some(kind) = menu.kind else {
        if controls.pause && player.placing.is_none() {
            menu.open(MenuKind::Pause, &run);
            cues.write(by(Cue::MenuOpen));
        }
        return;
    };
    menu.age += time.delta_secs().min(0.05);
    let mouse = &controls.mouse;
    // Nobody gets away from a lesson, and somebody who is pushed does not read on.
    let may_close = kind != MenuKind::Learn;
    let closes = controls.pause || mouse.clicked && mouse.beside;
    let is_torn_away = player.dazed > 0.0 && kind != MenuKind::Pause;
    if may_close && (closes || is_torn_away) {
        menu.kind = None;
        cues.write(by(Cue::MenuClose));
        return;
    }
    let rows = menu.rows(&run);
    if rows.is_empty() {
        menu.kind = None;
        return;
    }
    menu.cursor = menu.cursor.min(rows.len() - 1);
    if controls.step != 0 {
        menu.cursor = (menu.cursor as i32 + controls.step).rem_euclid(rows.len() as i32) as usize;
        cues.write(by(Cue::MenuMove));
    }
    // Keys and mouse mean the rows that are shown.
    let first = menu.first_row();
    let is_a_row = |row: &usize| *row < rows.len();
    let by_digit = controls.digit.map(|digit| first + digit).filter(is_a_row);
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let under_mouse = mouse.row.map(|row| first + row).filter(is_a_row);
    if let Some(row) = under_mouse
        && menu.cursor != row
    {
        menu.cursor = row;
        cues.write(by(Cue::MenuMove));
    }
    let clicked = mouse.clicked && under_mouse.is_some();
    if by_digit.is_none() && !clicked && !controls.confirm {
        return;
    }
    if kind == MenuKind::Learn && menu.age < TIME_TO_LOOK {
        return;
    }
    if !rows[menu.cursor].enabled {
        cues.write(by(Cue::MenuRefuse));
        return;
    }
    cues.write(by(Cue::MenuConfirm));
    let row = menu.cursor;
    menu.kind = None;
    match kind {
        MenuKind::Routes if matches!(run.journey, Journey::Leg { .. }) => {
            if row == 1 {
                run.rival.is_called = true;
                cues.write(by(Cue::Whistle));
                radio.write(Radio::Called);
            }
        }
        MenuKind::Routes => {
            let Some(fork) = run.forks.get(row).copied() else {
                return;
            };
            run.depart(fork.stop);
            run.forks = vec![fork];
            say.write(Say::new(format!("Next stop: {}.", fork.stop.name())));
        }
        MenuKind::Bench(bench) => {
            let Some(recipe) = recipes(&run, bench).get(row).copied() else {
                return;
            };
            let old = run.job(bench);
            if old.is_some_and(|job| job.recipe == recipe) {
                return;
            }
            // What was put into the last one comes back.
            if let Some(Job { paid, .. }) = old {
                run.wood += paid.wood;
                run.scrap += paid.scrap;
            }
            *run.job_mut(bench) = Some(Job {
                recipe,
                paid: Cost::default(),
            });
            cues.write(by(Cue::Chalk));
            if run.wood + run.scrap > 0 {
                say.write(Say::new("Click the bench to drop the pieces in."));
            }
        }
        MenuKind::Build => {
            let what = match row.checked_sub(run.unpacked.len()) {
                None => What::Unpacked(run.unpacked[row]),
                Some(plan) => What::Plan(run.plans[plan]),
            };
            player.placing = Some(Placing::new(what));
        }
        MenuKind::Learn => {
            let Some(card) = run.cards.get(row).copied() else {
                return;
            };
            run.learn(card);
            cues.write(by(Cue::LevelUp));
        }
        MenuKind::Pause => {
            if row == 1 {
                screen.set(Screen::Title);
            }
        }
    }
}

impl Run {
    /// What lies in the stores, for the numbers on top.
    pub fn stored(&self, loot: Loot) -> u32 {
        match loot {
            Loot::Coal => self.coal,
            Loot::Wood => self.wood,
            Loot::Scrap => self.scrap,
            _ => self.rounds,
        }
    }
}
