//! What the player can do with the thing in front of them.

use bevy::prelude::*;

use crate::{
    art::{Art, Look, models::FLOOR},
    effects::{Effects, Particle, Say, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    journey::{Blackout, Wake},
    menu::{Menu, MenuKind},
    mouse::Mouse,
    player::{Dropped, Player, swing_reaches},
    room::Item,
    run::{Destination, Disguise, HEATING_SCRAP, Intruder, Journey, Loot, PLOUGH_SCRAP, Run},
    sound::Cue,
    stops::{Container, ContainerKind, StuckDoor},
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
    Guest,
    Gift,
}

#[derive(Resource, Default)]
pub struct Target {
    pub entity: Option<Entity>,
    pub action: Option<Action>,
    /// What lies there, if it can be picked up.
    pub loot: Option<Loot>,
    /// Progress of something that takes a moment, 0 to 1, and the key that does it.
    pub held: f32,
    pub held_by: Option<KeyCode>,
    /// The key went down on this target. Holding on after one thing breaks does not break the next.
    pressed_here: bool,
}

impl Target {
    pub fn new(entity: Entity, action: Action, loot: Option<Loot>) -> Self {
        Self {
            entity: Some(entity),
            action: Some(action),
            loot,
            ..default()
        }
    }
}

pub const REACH: f32 = 1.55;
const SEARCH_SECONDS: f32 = 0.35;
const PRY_SECONDS: f32 = 1.4;
const DESTROY_SECONDS: f32 = 0.8;

pub struct Prompt {
    pub key: KeyCode,
    pub label: String,
    /// The key has to stay down for a moment.
    pub is_held: bool,
    /// Pressing it only gets a refusal for now.
    pub is_refused: bool,
}

impl Prompt {
    fn press(key: KeyCode, label: impl Into<String>) -> Self {
        Self {
            key,
            label: label.into(),
            is_held: false,
            is_refused: false,
        }
    }

    fn hold(key: KeyCode, label: &str) -> Self {
        Self {
            is_held: true,
            ..Self::press(key, label)
        }
    }

    fn refused(key: KeyCode, label: impl Into<String>) -> Self {
        Self {
            is_refused: true,
            ..Self::press(key, label)
        }
    }
}

/// Everything the player can do with the target right now.
pub fn prompts(target: &Target, run: &Run) -> Vec<Prompt> {
    let Some(action) = target.action else {
        return Vec::new();
    };
    let use_key = KeyCode::KeyE;
    let mend = |what: &str, cost: u32| {
        if run.scrap >= cost {
            Prompt::press(use_key, format!("Mend the {what} ({cost} scrap)"))
        } else {
            let have = run.scrap;
            Prompt::refused(use_key, format!("Mend the {what} ({have} of {cost} scrap)"))
        }
    };
    let first = match action {
        Action::Stove => Prompt::press(use_key, "Check the stove"),
        Action::RouteTable if matches!(run.journey, Journey::Leg { .. }) => {
            Prompt::refused(use_key, "Route table (course is set)")
        }
        Action::RouteTable => Prompt::press(use_key, "Route table"),
        Action::Bunk => match keeps_awake(run) {
            None => Prompt::press(use_key, "Sleep"),
            Some(refusal) => Prompt::refused(use_key, format!("Sleep ({})", refusal.short)),
        },
        Action::Workbench => Prompt::press(use_key, "Workbench"),
        Action::PloughLever if run.plough => Prompt::press(use_key, "Try the plough"),
        Action::PloughLever => mend("plough", PLOUGH_SCRAP),
        Action::CarDoor(1) => mend("heating", HEATING_SCRAP),
        Action::CarDoor(_) if run.has_key => Prompt::press(use_key, "Unlock the door"),
        Action::CarDoor(_) => Prompt::press(use_key, "Try the door"),
        Action::StepOut if matches!(run.journey, Journey::Docked(_)) => {
            Prompt::press(use_key, "Go outside")
        }
        Action::StepOut => Prompt::refused(use_key, "Side door (train is moving)"),
        Action::Board if run.bag.is_empty() => Prompt::press(use_key, "Get aboard and leave"),
        Action::Board => Prompt::press(use_key, "Bring it aboard and leave"),
        Action::Belonging => Prompt::press(use_key, "Look"),
        Action::Search if run.is_bag_full() => Prompt::press(use_key, "Search (bag is full)"),
        Action::Search => Prompt::press(use_key, "Search"),
        Action::StuckDoor if run.has_bar => Prompt::hold(use_key, "Pry it open"),
        Action::StuckDoor => Prompt::press(use_key, "Try the door"),
        Action::PickUp => {
            let name = target.loot.map_or("it", Loot::name);
            let goes_in_the_bag = target.loot.is_some_and(|loot| loot.gear().is_none());
            if goes_in_the_bag && run.is_bag_full() {
                Prompt::refused(use_key, "Bag is full (Q drops)")
            } else {
                Prompt::press(use_key, format!("Take {name}"))
            }
        }
        Action::Smash => Prompt::press(KeyCode::Space, "Smash"),
        Action::Guest => Prompt::press(use_key, "Talk"),
        Action::Gift => Prompt::press(use_key, "Take it"),
    };
    let mut prompts = vec![first];
    if action == Action::Belonging && run.may_destroy() {
        if run.flares > 0 {
            prompts.push(Prompt::hold(KeyCode::KeyF, "Burn it"));
        }
        prompts.push(Prompt::hold(KeyCode::Space, "Smash it"));
    }
    if action == Action::Guest {
        let offer = run.guest_offer();
        prompts.extend(offer.map(|offer| Prompt::hold(use_key, offer)));
    }
    prompts
}

struct Refusal {
    short: &'static str,
    line: &'static str,
}

/// Why the player cannot sleep now.
fn keeps_awake(run: &Run) -> Option<Refusal> {
    let refuse = |short, line| Some(Refusal { short, line });
    match run.journey {
        _ if matches!(run.intruder, Some(Intruder::Loose { .. })) => refuse("not now", "Not now."),
        Journey::Leg {
            to: Destination::Gap,
            ..
        } => refuse("not on this stretch", "Not on this stretch."),
        Journey::Leg { left, .. } if left > 14.0 => None,
        Journey::Leg { .. } => refuse("nearly there", "You are nearly there."),
        Journey::Rolling => refuse(
            "set a course first",
            "Set a course first. The stove will not wait.",
        ),
        Journey::Docked(_) => refuse("not at a stop", "Not while the train stands still."),
    }
}

/// Whether a thing is on the player's side of the wall and still good for something.
pub fn is_on_offer(action: Action, at: Vec2, aboard: bool, run: &Run, is_fighting: bool) -> bool {
    let is_done = matches!(action, Action::CarDoor(car) if car < run.cars_open);
    let can_wait = matches!(action, Action::Belonging | Action::Guest);
    (at.x < TRAIN_WIDTH) == aboard && !is_done && !(is_fighting && can_wait)
}

pub fn reaches(action: Action, from: Vec2, facing: Vec2, at: Vec2) -> bool {
    match action {
        Action::Smash => swing_reaches(from, facing, at),
        _ => from.distance(at) < REACH,
    }
}

pub fn pick_target(
    menu: Res<Menu>,
    mouse: Res<Mouse>,
    run: Res<Run>,
    player: Single<(&Player, &Pos)>,
    strangers: Query<&Stranger>,
    options: Query<(Entity, &Pos, &Action)>,
    dropped: Query<&Dropped>,
    mut target: ResMut<Target>,
) {
    let (player, pos) = *player;
    let fighting = strangers
        .iter()
        .any(|stranger| stranger.aboard && player.aboard);
    let best = options
        .iter()
        .filter(|(entity, at, action)| {
            !menu.is_open()
                && mouse.pick.is_none_or(|pick| pick == *entity)
                && is_on_offer(**action, at.tile, player.aboard, &run, fighting)
        })
        .filter_map(|(entity, at, action)| {
            let away = at.tile - pos.tile;
            let ahead = away.normalize_or_zero().dot(player.facing);
            // The player turns to what the mouse picks before anything happens to it.
            let facing = if mouse.pick.is_some() {
                away.normalize_or(player.facing)
            } else {
                player.facing
            };
            let in_reach = reaches(*action, pos.tile, facing, at.tile);
            // The things lying around do not take the key from the fixture or door behind them.
            let comes_first = ahead > 0.5 && *action != Action::Belonging;
            // A person beside a thing does not take the key from it.
            let steps_back = if *action == Action::Guest { 0.35 } else { 0.0 };
            let score = away.length() - ahead * 0.45 + steps_back;
            in_reach.then_some((entity, *action, (!comes_first, score)))
        })
        .min_by(|(.., a), (.., b)| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let entity = best.map(|(entity, ..)| entity);
    if entity != target.entity {
        target.held = 0.0;
        target.pressed_here = false;
    }
    target.loot = entity
        .and_then(|entity| dropped.get(entity).ok())
        .map(|dropped| dropped.0);
    target.entity = entity;
    target.action = best.map(|(_, action, _)| action);
}

/// Fixtures and doors of the train, and the doorstep.
pub fn act_on_train(
    keys: Res<ButtonInput<KeyCode>>,
    target: Res<Target>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    ground: Res<Ground>,
    mut blackout: ResMut<Blackout>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<Cue>,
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
            _ => {
                menu.open(MenuKind::Routes);
                cues.write(Cue::MenuOpen);
            }
        },
        Some(Action::Workbench) => {
            menu.open(MenuKind::Bench);
            cues.write(Cue::MenuOpen);
        }
        Some(Action::Bunk) => match keeps_awake(&run) {
            None => blackout.start(Wake::Rested),
            Some(refusal) => tell(refusal.line),
        },
        Some(Action::PloughLever) if run.plough => {
            tell("The plough answers. It is ready for the Gap.")
        }
        Some(Action::PloughLever) if run.scrap >= PLOUGH_SCRAP => {
            run.scrap -= PLOUGH_SCRAP;
            run.plough = true;
            cues.write(Cue::Repair);
            tell("The plough drops and bites. The line south is open.");
        }
        Some(Action::PloughLever) => tell("The linkage to the plough has sheared off."),
        Some(Action::CarDoor(1)) if run.scrap >= HEATING_SCRAP => {
            run.scrap -= HEATING_SCRAP;
            run.cars_open = 2;
            cues.write(Cue::CarOpens);
            tell(
                "The pipes knock. The ice lets go of the door. A workshop, and somebody's things.",
            );
        }
        Some(Action::CarDoor(1)) => tell("Frozen shut. The heating pipe behind it has burst."),
        Some(Action::CarDoor(_)) if run.has_key => {
            run.cars_open = 3;
            cues.write(Cue::CarOpens);
            tell("The brass key turns. The plough controls.");
        }
        Some(Action::CarDoor(_)) => {
            tell("Locked. A tag on the handle says KEY AT HALT 14, STOREROOM.")
        }
        Some(Action::StepOut) if matches!(run.journey, Journey::Docked(_)) => {
            player.aboard = false;
            cues.write(Cue::StepOut);
            player.facing = Vec2::X;
            pos.tile = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y);
        }
        Some(Action::StepOut) if ground.stop.is_some() => tell("Not while the train is moving."),
        Some(Action::StepOut) => tell("Nothing but snow going past."),
        Some(Action::Board) => {
            let followed = strangers
                .iter()
                .any(|(stranger, at)| stranger.is_hunting() && at.tile.distance(pos.tile) < 7.0);
            let count = |loot: Loot| run.bag.iter().filter(|other| **other == loot).count();
            let mut lines = Vec::new();
            for (loot, what) in [(Loot::Coal, "coal"), (Loot::Scrap, "scrap")] {
                if count(loot) > 0 {
                    lines.push(format!("{} {what} stored", count(loot) * 2));
                }
            }
            if count(Loot::CarKey) > 0 {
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
            cues.write(Cue::StepIn);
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
    mut cues: MessageWriter<Cue>,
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
                cues.write(Cue::DoorStuck);
                say.write(Say::new(
                    "Jammed solid. You would need something to lever it with.",
                ));
            }
            return;
        }
        Action::PickUp => 0.0,
        _ => return,
    };
    // One press is enough for a search, which goes on while the player stays close.
    let goes_on = action == Action::Search && target.held > 0.0;
    if !goes_on && !keys.pressed(KeyCode::KeyE) && !keys.just_pressed(KeyCode::KeyE) {
        target.held = 0.0;
        return;
    }
    if seconds == 0.0 && !keys.just_pressed(KeyCode::KeyE) {
        return;
    }
    let clumsy = 1.0 + 0.4 * run.stiffness();
    target.held_by = Some(KeyCode::KeyE);
    target.held += time.delta_secs() / (seconds * clumsy).max(0.001);
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    match action {
        Action::PickUp => {
            if let Ok(Dropped(loot)) = dropped.get(entity) {
                if !run.take(*loot) {
                    say.write(Say::new("Your bag is full. Q drops something."));
                    return;
                }
                cues.write(Cue::PickUp);
                commands.entity(entity).despawn();
            }
        }
        Action::Search => {
            let Ok((mut container, _)) = containers.get_mut(entity) else {
                return;
            };
            if container.kind == ContainerKind::BarLocker && !run.has_bar {
                run.has_bar = true;
                cues.write(Cue::Found);
                say.write(Say::new(
                    "A pry bar. It opens doors, and it hits harder than a shovel.",
                ));
            } else if let Some(loot) = container.loot {
                if !run.take(loot) {
                    say.write(Say::new(format!(
                        "Your bag is full. You leave {}.",
                        loot.name()
                    )));
                    return;
                }
                cues.write(Cue::Found);
                container.loot = None;
                say.write(Say::new(match loot.gear() {
                    Some(gear) => format!(
                        "You take {}. {} {}.",
                        loot.name(),
                        gear.key_name(),
                        gear.key_does()
                    ),
                    None => format!("You take {}.", loot.name()),
                }));
            } else {
                say.write(Say::new("Empty."));
                cues.write(Cue::Empty);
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
                cues.write(Cue::DoorGives);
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
    mut cues: MessageWriter<Cue>,
    items: Query<(&Item, &Pos)>,
) {
    let Some((item, pos)) = target.entity.and_then(|entity| items.get(entity).ok()) else {
        return;
    };
    let belonging = &BELONGINGS[item.belonging];
    if keys.just_pressed(KeyCode::KeyE) {
        cues.write(Cue::LookAt);
        say.write(Say::new(if item.fake {
            belonging.wrong_note
        } else {
            belonging.note
        }));
    }
    if !run.may_destroy() {
        return;
    }
    let burning = keys.pressed(KeyCode::KeyF) && run.flares > 0;
    target.pressed_here |= keys.any_just_pressed([KeyCode::KeyF, KeyCode::Space]);
    if !target.pressed_here || !burning && !keys.pressed(KeyCode::Space) {
        target.held = 0.0;
        return;
    }
    target.held_by = Some(if burning {
        KeyCode::KeyF
    } else {
        KeyCode::Space
    });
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
            cues.write(Cue::CopyBurns);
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
            cues.write(Cue::CopyRises);
            format!("The {name} gets up.")
        }
        (None, _) => {
            run.lost_belongings.push(item.belonging);
            cues.write(Cue::LostBelonging);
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
