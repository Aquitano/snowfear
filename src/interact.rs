//! What the player can do with the thing in front of them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    effects::{Effects, Particle, Say, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    journey::{Blackout, Motion, Wake},
    player::{Dropped, Player, swing_reaches},
    room::Item,
    run::{
        Destination, Disguise, HEATING_SCRAP, Intruder, Journey, Loot, PLOUGH_SCRAP, Run, Screen,
        Upgrade,
    },
    stops::{Container, ContainerKind, Stop, StuckDoor},
    strangers::Stranger,
    train::{BELONGINGS, DOOR_Y, TRAIN_WIDTH},
};

#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Stove,
    RouteTable,
    Bunk,
    Workbench,
    PloughLever,
    CarDoor(usize),
    StepOut,
    Board,
    Belonging,
    Search,
    StuckDoor,
    PickUp,
    Smash,
}

#[derive(Resource, Default)]
pub struct Target {
    pub entity: Option<Entity>,
    pub action: Option<Action>,
    /// Progress of a long press, 0 to 1.
    pub held: f32,
    /// The key went down on this target. Holding on after one thing breaks does not break the next.
    pressed_here: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    Bench,
    Pause,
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

    fn open(&mut self, kind: MenuKind) {
        *self = Self {
            kind: Some(kind),
            cursor: 0,
        };
    }
}

pub struct MenuRow {
    pub label: String,
    pub detail: &'static str,
    pub enabled: bool,
}

const REACH: f32 = 1.55;
const SEARCH_SECONDS: f32 = 0.5;
const PRY_SECONDS: f32 = 1.4;
const DESTROY_SECONDS: f32 = 0.8;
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
                MenuRow {
                    label: format!("{name}   {} coal", run.coal_cost(to)),
                    detail,
                    enabled: run.can_travel(to),
                }
            })
            .collect(),
        MenuKind::Bench => Upgrade::ALL
            .iter()
            .map(|&upgrade| {
                let (name, detail) = match upgrade {
                    Upgrade::Flare => (
                        "Flare",
                        "They keep away from it. It burns whatever you hold it to.",
                    ),
                    Upgrade::Bag => ("Bigger bag", "Carry six things instead of four."),
                    Upgrade::Lining => ("Coat lining", "You lose a third less warmth outside."),
                    Upgrade::Cleats => ("Ice cleats", "You walk faster."),
                };
                let owned = run.owns(upgrade);
                MenuRow {
                    label: match owned {
                        true => format!("{name}   done"),
                        false => format!("{name}   {} scrap", upgrade.cost()),
                    },
                    detail,
                    enabled: !owned && run.scrap >= upgrade.cost(),
                }
            })
            .collect(),
        MenuKind::Pause => [
            (
                "Keep going",
                "WASD walk   E use   SPACE hit   F flare   Q drop   ESC back",
            ),
            ("Start over", "Back to the title."),
        ]
        .into_iter()
        .map(|(label, detail)| MenuRow {
            label: label.into(),
            detail,
            enabled: true,
        })
        .collect(),
    }
}

/// Key and label of everything the player can do with the target.
pub fn prompts(action: Action, run: &Run) -> Vec<(&'static str, String)> {
    let one = |label: &str| vec![("E", label.to_string())];
    match action {
        Action::Stove => one("Check the stove"),
        Action::RouteTable => one("Route table"),
        Action::Bunk => one("Sleep"),
        Action::Workbench => one("Workbench"),
        Action::PloughLever if run.plough => one("Plough"),
        Action::PloughLever => one(&format!("Mend the plough ({PLOUGH_SCRAP} scrap)")),
        Action::CarDoor(1) => one(&format!("Mend the heating ({HEATING_SCRAP} scrap)")),
        Action::CarDoor(_) => one("Try the door"),
        Action::StepOut => one("Go outside"),
        Action::Board => one("Get back aboard and leave"),
        Action::Belonging => {
            let mut prompts = one("Look");
            if run.flares > 0 {
                prompts.push(("hold F", format!("Burn it (flares: {})", run.flares)));
            }
            prompts.push(("hold SPACE", "Smash it".into()));
            prompts
        }
        Action::Search => vec![("hold E", "Search".into())],
        Action::StuckDoor if run.has_bar => vec![("hold E", "Pry it open".into())],
        Action::StuckDoor => one("Try the door"),
        Action::PickUp => one("Pick up"),
        Action::Smash => vec![("SPACE", "Smash".into())],
    }
}

pub fn pick_target(
    menu: Res<Menu>,
    run: Res<Run>,
    player: Single<(&Player, &Pos)>,
    strangers: Query<&Stranger>,
    options: Query<(Entity, &Pos, &Action)>,
    mut target: ResMut<Target>,
) {
    let (player, pos) = *player;
    let fighting = strangers
        .iter()
        .any(|stranger| stranger.aboard && player.aboard);
    let best = options
        .iter()
        .filter(|(_, at, action)| {
            let same_side = (at.tile.x < TRAIN_WIDTH) == player.aboard;
            let is_done = matches!(action, Action::CarDoor(car) if *car < run.cars_open);
            same_side && !is_done && !menu.is_open() && !(fighting && **action == Action::Belonging)
        })
        .filter_map(|(entity, at, action)| {
            let away = at.tile - pos.tile;
            let ahead = away.normalize_or_zero().dot(player.facing);
            let in_reach = match action {
                Action::Smash => swing_reaches(pos.tile, player.facing, at.tile),
                _ => away.length() < REACH,
            };
            in_reach.then_some((entity, *action, away.length() - ahead * 0.45))
        })
        .min_by(|(.., a), (.., b)| a.total_cmp(b));
    let entity = best.map(|(entity, ..)| entity);
    if entity != target.entity {
        target.held = 0.0;
        target.pressed_here = false;
    }
    target.entity = entity;
    target.action = best.map(|(_, action, _)| action);
}

pub fn use_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut screen: ResMut<NextState<Screen>>,
) {
    let Some(kind) = menu.kind else {
        if keys.just_pressed(KeyCode::Escape) {
            menu.open(MenuKind::Pause);
        }
        return;
    };
    if keys.just_pressed(KeyCode::Escape) {
        menu.kind = None;
        return;
    }
    let rows = menu_rows(kind, &run);
    if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        menu.cursor = (menu.cursor + 1) % rows.len();
    }
    if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        menu.cursor = (menu.cursor + rows.len() - 1) % rows.len();
    }
    let digits = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
    ];
    let by_digit = digits[..rows.len()]
        .iter()
        .position(|digit| keys.just_pressed(*digit));
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let confirmed = by_digit.is_some() || keys.any_just_pressed([KeyCode::KeyE, KeyCode::Enter]);
    if !confirmed || !rows[menu.cursor].enabled {
        return;
    }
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
        MenuKind::Bench => run.buy(Upgrade::ALL[menu.cursor]),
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

/// Fixtures and doors of the train, and the doorstep.
pub fn act_on_train(
    keys: Res<ButtonInput<KeyCode>>,
    target: Res<Target>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    motion: Res<Motion>,
    mut blackout: ResMut<Blackout>,
    mut say: MessageWriter<Say>,
    player: Single<(&mut Player, &mut Pos)>,
    strangers: Query<(&Stranger, &Pos), Without<Player>>,
) {
    if !keys.just_pressed(KeyCode::KeyE) || menu.is_open() || blackout.is_running() {
        return;
    }
    let (mut player, mut pos) = player.into_inner();
    let mut tell = |line: &str| {
        say.write(Say::new(line));
    };
    match target.action {
        Some(Action::Stove) => {
            tell(&format!(
                "It burns well. {} coal left in the tender. It must never go out.",
                run.coal
            ));
        }
        Some(Action::RouteTable) => match run.journey {
            Journey::Leg { .. } => tell("The points are set. No turning round on a single line."),
            _ => menu.open(MenuKind::Routes),
        },
        Some(Action::Workbench) => menu.open(MenuKind::Bench),
        Some(Action::Bunk) => match run.journey {
            _ if matches!(run.intruder, Some(Intruder::Loose { .. })) => tell("Not now."),
            Journey::Leg {
                to: Destination::Gap,
                ..
            } => tell("Not on this stretch."),
            Journey::Leg { left, .. } if left > 14.0 => blackout.start(Wake::Rested),
            Journey::Leg { .. } => tell("You are nearly there."),
            Journey::Rolling => tell("Set a course first. The stove will not wait."),
            Journey::Docked(_) => tell("Not while the train stands still."),
        },
        Some(Action::PloughLever) if run.plough => {
            tell("The plough answers. It is ready for the Gap.")
        }
        Some(Action::PloughLever) if run.scrap >= PLOUGH_SCRAP => {
            run.scrap -= PLOUGH_SCRAP;
            run.plough = true;
            tell("The plough drops and bites. The line south is open.");
        }
        Some(Action::PloughLever) => tell("The linkage to the plough has sheared off."),
        Some(Action::CarDoor(1)) if run.scrap >= HEATING_SCRAP => {
            run.scrap -= HEATING_SCRAP;
            run.cars_open = 2;
            tell(
                "The pipes knock. The ice lets go of the door. A workshop, and somebody's things.",
            );
        }
        Some(Action::CarDoor(1)) => tell("Frozen shut. The heating pipe behind it has burst."),
        Some(Action::CarDoor(_)) if run.has_key => {
            run.cars_open = 3;
            tell("The brass key turns. The plough controls.");
        }
        Some(Action::CarDoor(_)) => {
            tell("Locked. A tag on the handle says KEY AT HALT 14, STOREROOM.")
        }
        Some(Action::StepOut) if matches!(run.journey, Journey::Docked(_)) => {
            player.aboard = false;
            player.facing = Vec2::X;
            pos.tile = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y);
        }
        Some(Action::StepOut) if motion.speed > 0.0 => tell("Nothing but snow going past."),
        Some(Action::Board) => {
            let followed = strangers
                .iter()
                .any(|(stranger, at)| stranger.is_hunting() && at.tile.distance(pos.tile) < 7.0);
            let count = |loot: Loot| run.bag.iter().filter(|other| **other == loot).count();
            let (coal, scrap, flares, key) = (
                count(Loot::Coal),
                count(Loot::Scrap),
                count(Loot::Flare),
                count(Loot::CarKey),
            );
            let mut lines = vec![format!("+{} coal, +{} scrap", coal * 2, scrap * 2)];
            if flares > 0 {
                lines.push(format!("+{flares} flares"));
            }
            if key > 0 {
                lines.push("and the key to car 3".into());
            }
            tell(&if run.bag.is_empty() {
                "Back aboard with empty hands.".into()
            } else {
                format!("Back aboard. {}.", lines.join(", "))
            });
            run.unload_bag();
            run.finish_trip(followed);
            player.aboard = true;
            player.facing = Vec2::NEG_X;
            pos.tile = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y);
        }
        _ => {}
    }
}

pub fn act_outside(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut target: ResMut<Target>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut containers: Query<(&mut Container, &Pos)>,
    doors: Query<(&StuckDoor, &Pos)>,
    dropped: Query<&Dropped>,
) {
    let (Some(entity), Some(action)) = (target.entity, target.action) else {
        return;
    };
    let seconds = match action {
        Action::Search => SEARCH_SECONDS,
        Action::StuckDoor if run.has_bar => PRY_SECONDS,
        Action::StuckDoor => {
            if keys.just_pressed(KeyCode::KeyE) {
                say.write(Say::new(
                    "Jammed solid. You would need something to lever it with.",
                ));
            }
            return;
        }
        Action::PickUp => 0.0,
        _ => return,
    };
    if !keys.pressed(KeyCode::KeyE) {
        target.held = 0.0;
        return;
    }
    if seconds == 0.0 && !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let bag_full = run.bag.len() >= run.bag_size();
    let refuse = |say: &mut MessageWriter<Say>| {
        if keys.just_pressed(KeyCode::KeyE) {
            say.write(Say::new("Your bag is full. Q drops something."));
        }
    };
    if action == Action::PickUp && bag_full {
        refuse(&mut say);
        return;
    }
    target.held += time.delta_secs() / seconds.max(0.001);
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    match action {
        Action::PickUp => {
            if let Ok(Dropped(loot)) = dropped.get(entity) {
                run.bag.push(*loot);
                commands.entity(entity).despawn();
            }
        }
        Action::Search => {
            let Ok((mut container, _)) = containers.get_mut(entity) else {
                return;
            };
            if container.kind == ContainerKind::BarLocker && !run.has_bar {
                run.has_bar = true;
                say.write(Say::new(
                    "A pry bar. It opens doors, and it hits harder than a shovel.",
                ));
            } else if let Some(loot) = container.loot {
                if bag_full {
                    say.write(Say::new(format!(
                        "Your bag is full. You leave {}.",
                        loot.name()
                    )));
                    return;
                }
                run.bag.push(loot);
                container.loot = None;
                say.write(Say::new(format!("You take {}.", loot.name())));
            } else {
                say.write(Say::new("Empty."));
            }
            let emptied = match container.kind {
                ContainerKind::CoalHeap | ContainerKind::ScrapPile => Look::Leavings,
                _ => Look::Locker { open: true },
            };
            commands
                .entity(entity)
                .remove::<Action>()
                .insert(art.sprite(emptied));
        }
        Action::StuckDoor => {
            if let Ok((door, at)) = doors.get(entity) {
                run.storeroom_open = true;
                ground.outside_blocked.remove(&door.cell);
                commands.entity(entity).despawn();
                spray(
                    &mut commands,
                    &art,
                    *at,
                    Layer::NearSide,
                    Color::srgb_u8(143, 42, 47),
                    20,
                );
                effects.jolt = 4.0;
                say.write(Say::new("The door gives."));
            }
        }
        _ => {}
    }
}

/// Looking at belongings, and getting rid of them.
pub fn act_on_belongings(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut target: ResMut<Target>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    items: Query<(&Item, &Pos)>,
) {
    let Some((item, pos)) = target.entity.and_then(|entity| items.get(entity).ok()) else {
        return;
    };
    let belonging = &BELONGINGS[item.belonging];
    if keys.just_pressed(KeyCode::KeyE) {
        say.write(Say::new(if item.fake {
            belonging.wrong_note
        } else {
            belonging.note
        }));
    }
    let burning = keys.pressed(KeyCode::KeyF) && run.flares > 0;
    target.pressed_here |= keys.any_just_pressed([KeyCode::KeyF, KeyCode::Space]);
    if !target.pressed_here || !burning && !keys.pressed(KeyCode::Space) {
        target.held = 0.0;
        return;
    }
    target.held += time.delta_secs() / DESTROY_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    target.pressed_here = false;
    effects.jolt = 3.0;
    let color = if burning {
        run.flares -= 1;
        Color::srgb_u8(255, 154, 80)
    } else {
        Color::srgb_u8(156, 106, 67)
    };
    spray(&mut commands, &art, *pos, Layer::Train, color, 26);
    let disguise = match run.intruder {
        Some(Intruder::Posing {
            disguise, stolen, ..
        }) if item.fake => Some((disguise, stolen)),
        _ => None,
    };
    let name = belonging.name;
    let line = match (disguise, burning) {
        (Some((disguise, stolen)), true) => {
            run.intruder = None;
            run.coal += stolen;
            leave_scorch(&mut commands, &art, *pos);
            let left = match disguise {
                Disguise::Double(_) if run.has(item.belonging) => {
                    format!("Now there is only one {name}.")
                }
                Disguise::Double(_) => format!("Now there is no {name} at all."),
                Disguise::Swap => format!("Your own {name} was behind the stove all along."),
            };
            format!("It screams like a kettle, and runs. {left}")
        }
        (Some((_, stolen)), false) => {
            run.intruder = Some(Intruder::Loose { stolen });
            format!("The {name} gets up.")
        }
        (None, _) => {
            run.lost_belongings.push(item.belonging);
            run.warmth = run.warmth.min(run.max_warmth());
            if burning {
                leave_scorch(&mut commands, &art, *pos);
            }
            format!("It was only your {name}. The train feels colder without it.")
        }
    };
    say.write(Say::new(line));
}

fn leave_scorch(commands: &mut Commands, art: &Art, pos: Pos) {
    let at = Pos {
        height: FLOOR + 0.5,
        ..pos
    };
    commands.spawn((
        crate::InRun,
        at,
        Layer::Train,
        Nudge(-8.0),
        art.sprite(Look::Scorch),
    ));
    commands.spawn((
        crate::InRun,
        pos,
        Visibility::default(),
        Particle {
            drift: Vec2::ZERO,
            rise: 0.0,
            gravity: 0.0,
            left: 1.2,
        },
        crate::view::Glow {
            color: Vec3::new(1.0, 0.35, 0.2),
            radius: 150.0,
            power: 1.8,
            flicker: 0.4,
            lift: 8.0,
            in_train: false,
            halo: None,
        },
    ));
}
