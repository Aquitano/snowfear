//! Pages with a few rows to pick from.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    effects::Say,
    gear::{Gear, Kit},
    hud::pages::{Pick, Sheet},
    player::Player,
    run::{Destination, Run, Screen, Upgrade},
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
}

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn open(&mut self, kind: MenuKind) {
        *self = Self {
            kind: Some(kind),
            cursor: 0,
        };
    }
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

    /// Next to the title.
    pub fn note(self, run: &Run) -> String {
        match self {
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

pub fn menu_rows(kind: MenuKind, run: &Run) -> Vec<MenuRow> {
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
                let owned = run.owns(upgrade);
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
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<Cue>,
    mut screen: ResMut<NextState<Screen>>,
    window: Single<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut mouse_moves: MessageReader<CursorMoved>,
    picks: Query<(&Pick, &ComputedNode, &UiGlobalTransform)>,
    sheet: Single<(&ComputedNode, &UiGlobalTransform), With<Sheet>>,
    player: Single<&Player>,
) {
    let mouse_moved = mouse_moves.read().count() > 0;
    let Some(kind) = menu.kind else {
        if keys.just_pressed(KeyCode::Escape) {
            menu.open(MenuKind::Pause);
            cues.write(Cue::MenuOpen);
        }
        return;
    };
    // Walking off closes what stands in the car, and so does somebody grabbing the player.
    let is_furniture = matches!(kind, MenuKind::Routes | MenuKind::Bench);
    let walks_off = keys.any_just_pressed([
        KeyCode::KeyA,
        KeyCode::KeyD,
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
    ]);
    let clicked = mouse.just_pressed(MouseButton::Left);
    let (sheet, sheet_place) = *sheet;
    let clicks_beside = clicked
        && window
            .physical_cursor_position()
            .is_some_and(|at| !sheet.contains_point(*sheet_place, at));
    if kind != MenuKind::Kit && (keys.just_pressed(KeyCode::Escape) || clicks_beside)
        || is_furniture && (walks_off || player.dazed > 0.0)
    {
        menu.kind = None;
        cues.write(Cue::MenuClose);
        return;
    }
    let rows = menu_rows(kind, &run);
    let sideways = kind == MenuKind::Kit;
    if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown])
        || sideways && keys.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight])
    {
        menu.cursor = (menu.cursor + 1) % rows.len();
        cues.write(Cue::MenuMove);
    }
    if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp])
        || sideways && keys.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft])
    {
        menu.cursor = (menu.cursor + rows.len() - 1) % rows.len();
        cues.write(Cue::MenuMove);
    }
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ];
    let by_digit = digits[..rows.len()]
        .iter()
        .position(|digit| keys.just_pressed(*digit));
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let under_mouse = window
        .physical_cursor_position()
        .filter(|_| mouse_moved || clicked)
        .and_then(|at| {
            picks
                .iter()
                .find(|(pick, node, place)| pick.0 < rows.len() && node.contains_point(**place, at))
                .map(|(pick, ..)| pick.0)
        });
    if let Some(row) = under_mouse
        && menu.cursor != row
    {
        menu.cursor = row;
        cues.write(Cue::MenuMove);
    }
    let confirmed = by_digit.is_some()
        || clicked && under_mouse.is_some()
        || keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]);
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
            run.buy(Upgrade::ALL[menu.cursor]);
            cues.write(Cue::Repair);
        }
        MenuKind::Kit => {
            run.equip(Kit::ALL[menu.cursor]);
            menu.kind = None;
            say.write(Say::new(
                "Home. One car of it, anyway. The rest is still frozen shut.",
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

/// The world stands still behind the pause page only. Other menus are part of the world.
pub fn hold_time(menu: Res<Menu>, mut time: ResMut<Time<Virtual>>) {
    let paused = menu.kind == Some(MenuKind::Pause);
    if paused != time.is_paused() {
        if paused { time.pause() } else { time.unpause() }
    }
}
