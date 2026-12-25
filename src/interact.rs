//! What the player can do with the thing in front of them.

use bevy::prelude::*;

use crate::{
    arms::swing_reaches,
    art::{Art, models::FLOOR},
    blood::{StoveWork, stove_work},
    controls::{Button, Controls},
    effects::{Effects, Gain, Say, spray},
    feed::{Feeding, Flying, Lands, Mouth, next_piece, throw},
    fire::{Notch, steam},
    furnish::{ARM, Placing},
    goal::{Group, Wish},
    ground::Ground,
    haunt::Haunt,
    intro::Opening,
    iso::{Layer, Pos, by_place},
    learn::Perk,
    loot::Rich,
    menu::{Menu, MenuKind},
    mouse::Aim,
    player::{Player, hurt},
    rival::leap_from,
    room::Item,
    run::{Journey, Loot, Run, Socket, Toll},
    sound::{By, Cue, by},
    strangers::Stranger,
    train::{Cost, DOOR_Y, Kind, TRAIN_WIDTH},
};

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Action {
    Stove,
    RouteTable,
    /// The workbench and the gun stand.
    Bench,
    Press,
    CarDoor(usize),
    StepOut,
    Board,
    Belonging,
    /// Something that is only drawn so far.
    Plan,
    /// A hollow place in the wall.
    Hollow,
    /// What holds the last car of the other train.
    Coupling,
    /// Something outside that can be broken open.
    Rich,
    /// How far the fire is open.
    Regulator,
    /// Lets the steam out.
    Valve,
    /// It stands open and the wind blows in.
    Window,
    /// The switches of a car.
    Heating(usize),
    Lamps(usize),
}

/// What the player is about to use.
#[derive(Component, Default, Clone)]
pub struct Target {
    pub entity: Option<Entity>,
    pub action: Option<Action>,
    /// Where it is.
    pub at: Vec2,
    /// What takes pieces there.
    pub mouth: Option<Mouth>,
    /// Which of the things in the train it is.
    pub thing: Option<u32>,
    pub kind: Option<Kind>,
    /// Progress of something that takes a moment, 0 to 1, and the button that does it.
    pub held: f32,
    pub held_by: Option<Button>,
    /// What the hands do to it outside.
    pub verb: &'static str,
    /// The pointer is on something that would be used from closer by.
    pub is_too_far: bool,
}

/// From the middle of the closest tile of a thing. The pointer says which one is meant, so it can be
/// more than an arm. What lies further up in the picture looks closer than it is.
pub const REACH: f32 = 2.6;
/// The pointer means a thing within so many tiles, even if it is on nothing that is drawn.
const MEANS: f32 = 0.6;
const AT_THE_DOOR: f32 = 1.3;
const BREAK_SECONDS: f32 = 0.8;
const VENT_SECONDS: f32 = 0.7;
/// Dust gets rarer with every time, until real coal comes aboard.
const SCRAPE_SECONDS: f32 = 2.2;
const MOST_SCRAPE_SECONDS: f32 = 12.0;
/// The valve is only worth a hand once there is some pressure.
const WORTH_VENTING: f32 = 0.12;
/// Rounds stamped out of one piece of scrap.
const ROUNDS_PER_SCRAP: u32 = 6;

pub struct Prompt {
    pub button: Button,
    pub label: String,
    /// The key has to stay down for a moment.
    pub is_held: bool,
    /// Pressing it only gets a refusal for now.
    pub is_refused: bool,
}

impl Prompt {
    fn press(button: Button, label: impl Into<String>) -> Self {
        Self {
            button,
            label: label.into(),
            is_held: false,
            is_refused: false,
        }
    }

    fn hold(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_held: true,
            ..Self::press(button, label)
        }
    }

    fn refused(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_refused: true,
            ..Self::press(button, label)
        }
    }
}

/// What the hand does with what takes pieces.
fn feeding_prompt(run: &Run, mouth: Mouth) -> Prompt {
    let next = next_piece(run, mouth, Cost::default());
    let Mouth::Socket(socket) = mouth else {
        return match next {
            Ok(Loot::Coal) => {
                Prompt::hold(Button::Use, format!("Throw coal in ({} left)", run.coal))
            }
            _ => Prompt::hold(Button::Use, format!("Burn wood ({} left)", run.wood)),
        };
    };
    let name = match socket {
        Socket::Thing(id) => run.belonging(id).map(|thing| thing.kind.make().name.into()),
        Socket::Job(bench) => run.job(bench).map(|job| job.recipe.name().to_lowercase()),
        Socket::Door => Some(format!("door to car {}", run.cars_open + 1)),
    };
    let name = name.unwrap_or_default();
    let missing = crate::goal::missing(run, socket).unwrap_or_default();
    match next {
        Ok(_) => Prompt::hold(Button::Use, format!("Put pieces into the {name}")),
        Err(_) => Prompt::refused(Button::Use, format!("The {name} needs {missing} more")),
    }
}

/// What the left button does right now, and the keys that do something here.
pub fn prompts(target: &Target, run: &Run, player: &Player, tile: Vec2) -> Vec<Prompt> {
    if player.dazed > 0.0 || player.leap.is_some() {
        return Vec::new();
    }
    let key = Button::Use;
    let on_off = |is_on: bool| if is_on { "off" } else { "on" };
    let first = match (target.mouth, target.action) {
        (Some(mouth), _) => Some(feeding_prompt(run, mouth)),
        (_, None) => None,
        (_, Some(action)) => match action {
            Action::Stove => match stove_work(run, target.thing) {
                Some(StoveWork::Wound) => Some(Prompt::hold(key, "Burn the wound shut")),
                Some(StoveWork::Rake) => Some(Prompt::hold(key, "Rake out the fire")),
                None if is_scraping(run) => {
                    let label = format!("Scrape coal dust together ({:.0} s)", scraping_takes(run));
                    Some(Prompt::hold(key, label))
                }
                None if !run.can_stoke() => Some(Prompt::refused(key, "The stove is full")),
                None => Some(Prompt::refused(key, "No coal left")),
            },
            Action::Regulator => Some(Prompt::press(
                key,
                match run.fire.notch.next() {
                    Notch::Low => "Turn the fire down to low: slow, saves coal",
                    Notch::Normal => "Turn the fire up to normal",
                    Notch::Full => "Turn the fire up to full: fast, eats coal, gets hot",
                },
            )),
            Action::Valve => Some(Prompt::hold(key, "Let the steam out")),
            Action::Window => Some(Prompt::hold(key, "Shut the window")),
            Action::Heating(car) => Some(Prompt::press(
                key,
                format!(
                    "Turn car {} heating {}",
                    car + 1,
                    on_off(run.fire.feeds[car].heating)
                ),
            )),
            Action::Lamps(car) => Some(Prompt::press(
                key,
                format!(
                    "Turn car {} lamps {}",
                    car + 1,
                    on_off(run.fire.feeds[car].lamps)
                ),
            )),
            Action::Rich => Some(Prompt::hold(key, target.verb)),
            Action::Hollow => Some(Prompt::hold(key, "Break the wall open")),
            Action::RouteTable if matches!(run.journey, Journey::Leg { .. }) => None,
            Action::RouteTable => Some(Prompt::press(key, "Choose the next stop")),
            Action::Bench => {
                let job = target.kind.and_then(|bench| Some((run.job(bench)?, bench)));
                let label = match (job, target.kind) {
                    // With its last piece in, it only waits for the bang.
                    (Some((job, bench)), _) => crate::goal::missing(run, Socket::Job(bench))
                        .map(|missing| format!("{} needs {missing}", job.recipe.name())),
                    (_, Some(Kind::Stand)) => Some("Make parts for a gun".into()),
                    _ => Some("Make something".into()),
                };
                label.map(|label| Prompt::press(key, label))
            }
            Action::Press if run.scrap == 0 => {
                Some(Prompt::refused(key, "Stamp rounds. No scrap left"))
            }
            Action::Press => Some(Prompt::press(
                key,
                format!(
                    "Stamp {ROUNDS_PER_SCRAP} rounds from 1 scrap ({} left)",
                    run.scrap
                ),
            )),
            Action::StepOut => Some(Prompt::press(key, "Step outside")),
            Action::CarDoor(_) | Action::Plan => None,
            Action::Board => Some(Prompt::press(key, "Climb aboard")),
            Action::Belonging => Some(Prompt::press(key, "Look at it")),
            Action::Coupling => Some(Prompt::hold(key, "Cut the car loose")),
        },
    };
    let mut prompts: Vec<Prompt> = first.into_iter().collect();
    if leap_from(run, player.aboard, tile).is_some() {
        let label = if player.aboard {
            "Jump over"
        } else {
            "Jump back"
        };
        prompts.push(Prompt::press(Button::Dash, label));
    }
    if !player.aboard || player.is_threatened {
        return prompts;
    }
    let plan = run
        .plan_to_draw()
        .filter(|kind| Wish::Build(*kind).is_affordable(run));
    let build = match plan {
        _ if !run.unpacked.is_empty() => Some("Put up what you found".into()),
        Some(plan) => Some(format!("Build the {}", plan.make().name)),
        None => None,
    };
    prompts.extend(build.map(|label| Prompt::press(Button::Craft, label)));
    prompts
}

/// Nothing burns and nothing is left that could.
fn is_scraping(run: &Run) -> bool {
    run.coal == 0 && run.wood == 0 && run.fire.fuel < 4.0
}

fn scraping_takes(run: &Run) -> f32 {
    (SCRAPE_SECONDS * 2.0_f32.powi(run.scrapes.min(9) as i32)).min(MOST_SCRAPE_SECONDS)
}

/// What the buttons do while somebody holds something up.
pub fn placing_prompts(run: &Run, placing: Placing) -> Vec<Prompt> {
    let Some(kind) = placing.kind(run) else {
        return Vec::new();
    };
    let mut prompts = vec![match placing.refused {
        None => Prompt::press(Button::Use, "Put it here"),
        Some(_) => Prompt::refused(Button::Use, "Put it here"),
    }];
    if !kind.make().on_the_wall {
        prompts.push(Prompt::press(Button::Reload, "Turn"));
    }
    prompts.push(Prompt::press(Button::Hit, "Back"));
    prompts
}

/// What of it takes pieces now.
fn mouth_of(action: Action, item: Option<&Item>, run: &Run) -> Option<Mouth> {
    if item.is_some_and(|item| item.fake) {
        return None;
    }
    let socket = match action {
        Action::Stove => {
            let is_free = stove_work(run, item.map(|item| item.id)).is_none();
            let has_fuel = run.coal + run.wood > 0;
            return (is_free && has_fuel && run.can_stoke()).then_some(Mouth::Fire);
        }
        Action::Plan => Socket::Thing(item?.id),
        Action::CarDoor(car) if car == run.cars_open => Socket::Door,
        // Without a piece to put in, a click opens the page to choose something else.
        Action::Bench => {
            let socket = Socket::Job(item?.kind);
            next_piece(run, Mouth::Socket(socket), Cost::default()).ok()?;
            socket
        }
        _ => return None,
    };
    run.project(socket).map(|_| Mouth::Socket(socket))
}

/// Whether a thing is on the player's side of the wall and good for something.
fn is_on_offer(action: Action, at: Vec2, aboard: bool, run: &Run) -> bool {
    let is_done = matches!(action, Action::CarDoor(car) if car != run.cars_open);
    let is_there = match action {
        Action::Coupling => run.rival.is_beside(),
        Action::Valve => run.fire.pressure > WORTH_VENTING,
        Action::Heating(car) | Action::Lamps(car) => car < run.cars_open,
        Action::RouteTable => matches!(run.journey, Journey::Docked(_)),
        Action::Board | Action::StepOut => run.is_docked() && run.rival.phase.is_none(),
        // Before the first coal there is one thing to do, wherever the pointer lies.
        _ if run.awaits_first_coal() => action == Action::Stove,
        _ => true,
    };
    (at.x < TRAIN_WIDTH) == aboard && is_there && !is_done
}

/// What the pointer is on decides. With a creature under it, or one close enough to strike, the hands
/// belong to the weapon.
pub fn pick_target(
    menu: Res<Menu>,
    aim: Res<Aim>,
    run: Res<Run>,
    controls: Res<Controls>,
    opening: Res<Opening>,
    ground: Res<Ground>,
    player: Single<(&Player, &Pos, &mut Target)>,
    options: Query<(Entity, &Pos, &Action)>,
    rich: Query<(Entity, &Pos, &Rich)>,
    items: Query<&Item>,
    strangers: Query<(&Stranger, &Pos)>,
) {
    let (player, pos, mut target) = player.into_inner();
    let key = controls.of(Button::Use);
    // Work that has begun goes on, wherever the pointer slips and whoever comes.
    let is_at_work = key.held && !key.just && !controls.is_left_undecided();
    let is_met = strangers.iter().any(|(other, at)| {
        let is_meant = aim.at.is_some_and(|aim| aim.distance(at.tile) < 0.1);
        let nearest = other.nearest(at.tile, pos.tile);
        let is_near = other.is_awake()
            && other.aboard == player.aboard
            && swing_reaches(pos.tile, player.facing, nearest)
            && ground.is_clear(pos.tile, nearest);
        other.can_be_hurt() && (is_meant || is_near)
    });
    let is_able = !menu.is_open()
        && !opening.is_on()
        && player.placing.is_none()
        && player.leap.is_none()
        && !controls.is_firing()
        && (is_at_work || !is_met);
    let is_waking = run.is_waking();
    let item_of = |entity: Entity| items.get(entity).ok();
    let is_same = |entity: Entity, action: Action, target: &Target| {
        action == target.action.unwrap_or(action)
            && match item_of(entity) {
                Some(item) => target.thing == Some(item.id),
                None => target.entity == Some(entity),
            }
    };
    let heaps = rich
        .iter()
        .filter(|_| !player.aboard)
        .map(|(entity, at, _)| (entity, at, &Action::Rich));
    let offers: Vec<_> = options
        .iter()
        .chain(heaps)
        .filter(|(_, at, action)| is_able && is_on_offer(**action, at.tile, player.aboard, &run))
        .map(|(entity, at, action)| {
            let reach = match action {
                // A window can be behind whatever has been put up since.
                Action::Plan | Action::Window => ARM,
                Action::Rich if ground.is_walled_off(pos.tile, at.tile) => 0.0,
                _ => REACH,
            };
            let thing = item_of(entity).and_then(|item| run.belonging(item.id));
            let cells = thing.map_or(Vec::new(), |thing| thing.place.cells(thing.kind));
            let away = cells
                .iter()
                .map(|cell| (cell.as_vec2() + 0.5).distance(pos.tile))
                .fold(at.tile.distance(pos.tile), f32::min);
            (entity, at, *action, away < reach)
        })
        .collect();
    let is_calm = !strangers.iter().any(|(other, _)| other.is_hunting());
    let foremost = aim.on.first().and_then(|entity| options.get(*entity).ok());
    let is_on_the_stove = foremost.is_some_and(|(.., action)| *action == Action::Stove);
    let best = offers
        .iter()
        .filter(|(.., is_in_reach)| *is_in_reach)
        .filter_map(|&(entity, at, action, _)| {
            if is_at_work && is_same(entity, action, &target) {
                return Some((entity, action, -1.0, at));
            }
            let rank = aim.on.iter().position(|other| *other == entity);
            let away = aim.at.map(|aim| aim.distance(at.tile));
            let score = match rank {
                // Furniture stands in front of the windows, and an open one cannot wait.
                Some(_) if action == Action::Window && !is_on_the_stove => -0.5,
                Some(rank) => rank as f32,
                // The first thing that anybody does needs no aim.
                None if is_waking && action == Action::Stove => 200.0,
                // Whoever walks up to the door means it, unless they aim at somebody.
                None if is_calm
                    && matches!(action, Action::StepOut | Action::Board)
                    && at.tile.distance(pos.tile) < AT_THE_DOOR =>
                {
                    300.0
                }
                None => 100.0 + away.filter(|away| *away < MEANS)?,
            };
            Some((entity, action, score, at))
        })
        .min_by(|(.., a, at_a), (.., b, at_b)| a.total_cmp(b).then(by_place(at_a, at_b)));
    target.is_too_far = best.is_none()
        && offers.iter().any(|(entity, _, action, _)| {
            aim.on.contains(entity) && (is_calm || *action == Action::Stove)
        });
    let entity = best.map(|(entity, ..)| entity);
    let action = best.map(|(_, action, ..)| action);
    // Things in the train are put there anew with every piece that lands in one of them.
    let goes_on = best.is_some_and(|(entity, action, ..)| is_same(entity, action, &target));
    if !goes_on {
        target.held = 0.0;
    }
    let item = entity.and_then(item_of);
    target.thing = item.map(|item| item.id);
    target.kind = item.map(|item| item.kind);
    target.entity = entity;
    target.action = action;
    target.at = best.map_or(pos.tile, |(.., at)| at.tile);
    target.mouth = action.and_then(|action| mouth_of(action, item, &run));
    target.verb = entity
        .and_then(|entity| rich.get(entity).ok())
        .map_or("", |(.., thing)| thing.kind.verb());
}

/// Whoever presses the left button on something works on it until it comes up again. Anywhere else it
/// belongs to the weapon.
pub fn take_hold(mut controls: ResMut<Controls>, player: Single<(&Player, &Target)>) {
    if !controls.is_left_undecided() {
        return;
    }
    let (player, target) = *player;
    let works = player.placing.is_some() || target.action.is_some() || target.is_too_far;
    controls.take_left_for(if works { Button::Use } else { Button::Fire });
}

/// Everything a single click does.
pub fn use_target(
    mut commands: Commands,
    art: Res<Art>,
    controls: Res<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    feeding: Res<Feeding>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut gains: MessageWriter<Gain>,
    player: Single<(&mut Player, &mut Pos, &Target)>,
    items: Query<&Item>,
) {
    let (mut player, mut pos, target) = player.into_inner();
    let is_able = !menu.is_open()
        && player.placing.is_none()
        && player.leap.is_none()
        && player.dazed == 0.0
        && run.ending.is_none();
    if !is_able {
        return;
    }
    let key = controls.of(Button::Use);
    // Whoever walks up with the key down goes on working.
    if key.held && target.action == Some(Action::Rich) {
        player.is_breaking = true;
    }
    if !key.just {
        return;
    }
    if target.is_too_far {
        say.write(Say::new("Too far away."));
    }
    // A page or a jump is no work for hands that have something to put in.
    let Some(action) = target.action.filter(|_| target.mouth.is_none()) else {
        return;
    };
    let item = target
        .entity
        .and_then(|entity| items.get(entity).ok())
        .copied();
    if let Some(item) = item.filter(|item| item.fake && item.kind.action() != Action::Belonging) {
        // It only looked like something one can use.
        run.flush_out();
        let push = (pos.tile - run_tile(&run, item.id)).normalize_or(Vec2::X) * 7.0;
        cues.write(by(Cue::CopyRises));
        hurt(
            &mut commands,
            &art,
            &mut run,
            &mut player,
            &mut effects,
            &mut say,
            &mut cues,
            *pos,
            (18.0, Toll::Strangers),
            push,
        );
        say.write(Say::new(format!("The {} bites.", item.kind.make().name)));
        return;
    }
    match action {
        Action::Bench | Action::Press if feeding.is_resting() => {}
        Action::RouteTable => {
            menu.open(MenuKind::Routes);
            cues.write(by(Cue::MenuOpen));
        }
        Action::Bench => {
            player.reach = 0.3;
            menu.open(MenuKind::Craft);
            let group = match target.kind {
                Some(Kind::Stand) => Group::Gear,
                _ => Group::Weapons,
            };
            menu.cursor = run.first_of(group);
            cues.write(by(Cue::MenuOpen));
        }
        Action::Regulator => {
            player.reach = 0.3;
            run.fire.notch = run.fire.notch.next();
            cues.write(By(
                Cue::WheelTurns,
                match run.fire.notch {
                    Notch::Low => 0.8,
                    Notch::Normal => 1.0,
                    Notch::Full => 1.25,
                },
            ));
            if run.is_burning() {
                say.write(Say::new(match run.fire.notch {
                    Notch::Low => "Fire low. Slow, and it saves coal.",
                    Notch::Normal => "Fire normal.",
                    Notch::Full => "Fire at full. Fast, and it eats coal.",
                }));
            }
        }
        Action::Heating(car) | Action::Lamps(car) => {
            player.reach = 0.3;
            let before = run.fire_lasts();
            let feed = &mut run.fire.feeds[car];
            let (is_on, what) = match action {
                Action::Heating(_) => {
                    feed.heating = !feed.heating;
                    (feed.heating, "Heating")
                }
                _ => {
                    feed.lamps = !feed.lamps;
                    (feed.lamps, "Lamps")
                }
            };
            cues.write(by(match (is_on, action) {
                (true, Action::Heating(_)) => Cue::ValveOpens,
                (true, _) => Cue::LampsCatch,
                (false, _) => Cue::WheelTurns,
            }));
            let state = if is_on { "on" } else { "off" };
            let change = run.fire_lasts() - before;
            say.write(Say::new(format!(
                "{what} {state} in car {}. The fire lasts {:.0} seconds {}.",
                car + 1,
                change.abs(),
                if change > 0.0 { "longer" } else { "less" }
            )));
        }
        Action::Press if run.scrap > 0 => {
            run.scrap -= 1;
            let more = if run.has(Perk::Fingers) { 2 } else { 0 };
            let made = ROUNDS_PER_SCRAP + more;
            run.rounds += made;
            cues.write(by(Cue::Stamps));
            effects.jolt(3.5);
            let brass = Color::srgb(1.0, 0.8, 0.35);
            let at = Pos {
                tile: run_tile(&run, target.thing.unwrap_or_default()),
                height: FLOOR + 6.0,
            };
            spray(&mut commands, &art, at, Layer::Train, brass, 12);
            gains.write(Gain {
                line: format!("+{made} rounds"),
                at,
            });
        }
        Action::Press => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::StepOut => {
            player.aboard = false;
            player.facing = Vec2::X;
            pos.tile = Vec2::new(TRAIN_WIDTH + 0.7, DOOR_Y);
            cues.write(by(Cue::StepOut));
        }
        Action::Board => {
            player.aboard = true;
            player.facing = Vec2::NEG_X;
            pos.tile = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y);
            cues.write(by(Cue::StepIn));
        }
        Action::Belonging => {
            let Some((item, thing)) = item.and_then(|item| Some((item, run.belonging(item.id)?)))
            else {
                return;
            };
            let make = item.kind.make();
            let line = match make.marks.get(thing.mark) {
                _ if run.is_frozen(thing.id) => {
                    "It is colder than the window. Press E to move it to the stove.".into()
                }
                Some((_, wrong)) if item.fake => (*wrong).into(),
                Some((note, _)) => (*note).into(),
                None => format!("Your {}.", make.name),
            };
            cues.write(by(Cue::LookAt));
            say.write(Say::new(line));
        }
        _ => {}
    }
}

fn run_tile(run: &Run, id: u32) -> Vec2 {
    run.belonging(id)
        .map_or(Vec2::splat(2.0), |thing| thing.tile())
}

/// The valve of the boiler, and the dust in the corners of the bunker.
pub fn work_at_the_boiler(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut gains: MessageWriter<Gain>,
    player: Single<(&mut Player, &Pos, &mut Target)>,
) {
    let (mut player, pos, mut target) = player.into_inner();
    if run.coal > 0 {
        run.scrapes = 0;
    }
    let scrapes = target.action == Some(Action::Stove)
        && target.mouth.is_none()
        && stove_work(&run, target.thing).is_none()
        && is_scraping(&run);
    let vents = target.action == Some(Action::Valve);
    if !scrapes && !vents || menu.is_open() {
        return;
    }
    let key = controls.of(Button::Use);
    // A key that is still down from throwing coal in does not open the valve as well.
    let goes_on = key.just || target.held > 0.0 || scrapes;
    if !key.held || !goes_on {
        target.held = 0.0;
        return;
    }
    player.reach = 0.2;
    let seconds = if vents {
        VENT_SECONDS
    } else {
        scraping_takes(&run)
    };
    let ticks = |held: f32| (held * 5.0) as u32;
    let before = ticks(target.held);
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / seconds;
    if scrapes && ticks(target.held) != before {
        cues.write(by(Cue::Chalk));
    }
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    if scrapes {
        run.scrapes += 1;
        cues.write(by(Cue::Taken));
        gains.write(Gain {
            line: "+1 coal".into(),
            at: Pos {
                tile: target.at,
                height: FLOOR + 6.0,
            },
        });
        // Straight into the fire, or the key would have to come up in between.
        throw(
            &mut commands,
            &art,
            Flying {
                loot: Loot::Coal,
                from: Pos {
                    height: pos.height + 18.0,
                    ..*pos
                },
                to: Pos {
                    tile: target.at + Vec2::new(0.0, 0.5),
                    height: FLOOR + 10.0,
                },
                at: 0.0,
                seconds: 0.2,
                lands: Lands::In(Mouth::Fire),
                pitch: 0.75,
                heat: 0.0,
            },
        );
        return;
    }
    run.vent();
    effects.jolt(4.0);
    cues.write(by(Cue::BoilerVents));
    say.write(Say::new("The steam is out. The boiler holds."));
    let valve = Pos {
        tile: target.at,
        height: FLOOR + 14.0,
    };
    steam(
        &mut commands,
        &art,
        valve,
        Layer::Train,
        Vec2::X,
        22,
        1.2,
        1.8,
    );
}

/// Breaking open the place where the wet prints end.
pub fn break_the_wall(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut target: Single<&mut Target>,
) {
    let Some(Haunt::Wall { cell }) = run.haunt() else {
        return;
    };
    if target.action != Some(Action::Hollow) || menu.is_open() {
        return;
    }
    let key = controls.of(Button::Use);
    if key.just {
        cues.write(by(Cue::LookAt));
        say.write(Say::new("Wet prints. They stop at the wall."));
    }
    if !key.held {
        target.held = 0.0;
        return;
    }
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / BREAK_SECONDS;
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    run.flush_out();
    effects.jolt(7.0);
    cues.write(by(Cue::DoorGives));
    say.write(Say::new("Your wood is in there. So is something else."));
    let at = Pos::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5, FLOOR);
    let splinters = Color::srgb_u8(156, 126, 97);
    spray(&mut commands, &art, at, Layer::Train, splinters, 34);
}
