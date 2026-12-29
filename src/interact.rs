//! What the player can do with the thing in front of them.

use bevy::{ecs::query::Allow, prelude::*};

use crate::{
    art::{Art, models::FLOOR},
    blood::{StoveWork, stove_work},
    controls::{Button, Controls},
    effects::{Effects, Gain, Say, spray},
    feed::{Feeding, Mouth, next_piece},
    fire::{Notch, steam},
    furnish::{ARM, Placing, TOO_COLD},
    goal::{Page, Wish},
    ground::Ground,
    haunt::Haunt,
    intro::Opening,
    iso::{Layer, Pos, by_place},
    journey::{Motion, why_no_rest},
    learn::Perk,
    loot::Rich,
    menu::{Menu, MenuKind},
    mouse::Aim,
    player::{Crossing, Player, hurt},
    room::Item,
    run::{Journey, Loot, Run, Socket, Toll},
    salvage::PANEL_WOOD,
    sound::{By, Cue, by},
    station::{self, Works},
    strangers::{Breed, Stranger},
    train::{Compartment, Kind, TRAIN_WIDTH},
    turns::Away,
    upgrades::Upgrade,
};

#[derive(Component, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Action {
    Stove,
    RouteTable,
    /// The crate at the door, into which the bag is emptied.
    Stores,
    /// Something on which things are made: the workbench, the gun vice and the forge.
    Bench,
    Press,
    Sickbed,
    /// A station in a car that nobody has won yet.
    UnderIce,
    /// What wins this car once it is full.
    Radiator(usize),
    /// The place of something that makes the train better.
    Upgrade(Upgrade),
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
    /// Drives off at once.
    Lever,
    /// Boards on the wall that would burn.
    Panelling,
    /// It stands open and the wind blows in.
    Window,
    /// The player of this seat lies there.
    Mate(usize),
    /// Wakes the floodlights of a stop.
    Mains,
    /// Draws everybody at a stop to it.
    Winch,
    /// Burns for a while with one coal out of the bag.
    Brazier,
    Pit(crate::pit::Handle),
    /// The switch of a car on the board beside the stove.
    Switch(usize),
    /// Something in the station that is on no map.
    Works(Works),
    Device(crate::expedition::Device),
}

/// What the player is about to use.
#[derive(Component, Default, Clone)]
pub struct Target {
    pub crossing: Option<Crossing>,
    /// A wall plan can snap to a post beside the pointer, over a different
    /// drawing. Until the pointer moves, the same press should fill that plan.
    pub just_hung: Option<(u32, Option<Vec2>)>,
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
    /// The pointer is on it, and one does not only stand beside it.
    pub is_pointed_at: bool,
}

impl Target {
    /// Goes on with something that takes so many seconds, as long as the hands are at it. Says whether it
    /// is done now.
    pub fn work(&mut self, is_at_it: bool, dt: f32, seconds: f32) -> bool {
        if !is_at_it {
            self.held = 0.0;
            return false;
        }
        self.held_by = Some(Button::Use);
        self.held += dt / seconds;
        let is_done = self.held >= 1.0;
        if is_done {
            self.held = 0.0;
        }
        is_done
    }

    /// The thing of one's own under the pointer, if it can be carried somewhere else.
    pub fn movable(&self, run: &Run) -> Option<u32> {
        let thing = run.belonging(self.thing.filter(|_| self.is_pointed_at)?)?;
        thing.kind.can_be_moved().then_some(thing.id)
    }
}

/// From the middle of the closest tile of a thing. The pointer says which one is meant, so it can be
/// more than an arm. What lies further up in the picture looks closer than it is.
pub const REACH: f32 = 2.6;
/// The pointer means a thing within so many tiles, even if it is on nothing that is drawn.
const MEANS: f32 = 0.6;
/// Tiles within which somebody who attacks leaves no time for a page.
const FIGHTS_WITHIN: f32 = 6.0;
/// Whoever stands this close to something means it if the pointer is on nothing.
const AT_HAND: f32 = 1.4;
const BREAK_SECONDS: f32 = 0.8;
const VENT_SECONDS: f32 = 0.7;
const LEVER_SECONDS: f32 = 0.7;
/// The valve is only worth a hand once there is some pressure.
const WORTH_VENTING: f32 = 0.12;
/// Rounds stamped out of one piece of scrap.
const ROUNDS_PER_SCRAP: u32 = 8;

pub struct Prompt {
    pub button: Button,
    pub label: String,
    /// The key has to stay down for a moment.
    pub is_held: bool,
    /// Pressing it only gets a refusal for now.
    pub is_refused: bool,
}

const NO_WAY_BACK: &str = "The line ends here. There is no way back";

impl Prompt {
    pub fn press(button: Button, label: impl Into<String>) -> Self {
        Self {
            button,
            label: label.into(),
            is_held: false,
            is_refused: false,
        }
    }

    pub fn hold(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_held: true,
            ..Self::press(button, label)
        }
    }

    pub fn refused(button: Button, label: impl Into<String>) -> Self {
        Self {
            is_refused: true,
            ..Self::press(button, label)
        }
    }
}

/// What the hand does with what takes pieces.
fn feeding_prompt(run: &Run, mouth: Mouth) -> Prompt {
    let next = next_piece(run, mouth, default());
    let Mouth::Socket(socket) = mouth else {
        return match next {
            Ok(Loot::Coal) => {
                let coal = run.holds(Loot::Coal);
                Prompt::hold(Button::Use, format!("Throw coal in ({coal} left)"))
            }
            _ => {
                let wood = run.holds(Loot::Wood);
                Prompt::hold(Button::Use, format!("Burn wood ({wood} left)"))
            }
        };
    };
    let name = match socket {
        Socket::Thing(id) => run.belonging(id).map(|thing| thing.kind.make().name.into()),
        Socket::Job(who, recipe) => Some(if who == run.turn() {
            recipe.name().to_lowercase()
        } else {
            format!("{}'s {}", run.name(who), recipe.name().to_lowercase())
        }),
        Socket::Radiator => Some("radiator".into()),
        Socket::Upgrade(upgrade, level) => Some(upgrade.name(level).into()),
    };
    let name = name.unwrap_or_default();
    let missing = crate::goal::missing(run, socket).unwrap_or_default();
    match next {
        Ok(_) => Prompt::hold(Button::Use, format!("Put pieces into the {name}")),
        Err(_) => {
            let needs = match socket {
                Socket::Upgrade(..) => "need",
                _ => "needs",
            };
            let label = format!("The {name} {needs} {missing} more");
            Prompt::refused(Button::Use, label)
        }
    }
}

/// What the key for using things does right now, and the others that do something here.
pub fn prompts(target: &Target, run: &Run, motion: &Motion, player: &Player) -> Vec<Prompt> {
    if player.dazed > 0.0 || player.leap.is_some() {
        return Vec::new();
    }
    let key = Button::Use;
    let first = match (target.mouth, target.action) {
        (Some(mouth), _) => Some(feeding_prompt(run, mouth)),
        (_, None) => None,
        (_, Some(action)) => match action {
            Action::Stove => match stove_work(run, target.thing) {
                Some(StoveWork::Wound) => Some(Prompt::hold(key, "Burn the wound shut")),
                Some(StoveWork::Rake) => Some(Prompt::hold(key, "Rake out the fire")),
                None if !run.can_stoke() => Some(Prompt::refused(key, "The stove is full")),
                None => Some(Prompt::refused(key, "No coal and no wood left")),
            },
            Action::Regulator => Some(Prompt::press(
                key,
                match run.fire.notch.next() {
                    Notch::Low => "Turn the fire to low. Slow, saves coal.",
                    Notch::Normal => "Turn the fire up to normal",
                    Notch::Full => "Turn the fire to full. Fast, uses coal, gets hot.",
                },
            )),
            Action::Valve => Some(Prompt::hold(key, "Let the steam out")),
            Action::Lever | Action::RouteTable if run.waits_for_cart() => {
                Some(Prompt::refused(key, "Wait for the mine cart to stop"))
            }
            Action::Lever => {
                let drives = match run.waits_for_mate() {
                    true => format!("Leave without the {}", run.who_is_outside().0),
                    false => "Drive off now".into(),
                };
                Some(match (run.lever_price(), run.holds(Loot::Coal)) {
                    _ if run.is_shut_in() => Prompt::refused(key, NO_WAY_BACK),
                    _ if !run.can_drive_off() => {
                        Prompt::refused(key, format!("{drives}. Nothing burns"))
                    }
                    (0, _) => Prompt::hold(key, drives),
                    (price, coal) if price == coal => {
                        Prompt::hold(key, format!("{drives}: all your coal ({coal})"))
                    }
                    (price, coal) => Prompt::hold(key, format!("{drives}: {price} of {coal} coal")),
                })
            }
            Action::Window => Some(Prompt::hold(key, "Shut the window")),
            Action::Switch(car) if car >= run.cars_open => {
                let name = Compartment::of(car).room().title;
                Some(Prompt::refused(key, format!("{name}: still under the ice")))
            }
            Action::Switch(car) => {
                let name = Compartment::of(car).room().title;
                let coal = run.coal_for_a_car();
                Some(match run.heating[car] {
                    true => Prompt::hold(
                        key,
                        format!("{name} off: saves {coal:.1} coal a ride, but it freezes"),
                    ),
                    false => Prompt::press(key, format!("{name} on: takes {coal:.1} coal a ride")),
                })
            }
            Action::Radiator(_) => {
                let first = run.next_car().map_or("", |car| car.room().title);
                let label = format!("Heat must pass through the {first} first.");
                Some(Prompt::refused(key, label))
            }
            // It only waits for the bang.
            Action::Upgrade(_) => None,
            Action::UnderIce => {
                let label = "Under the ice. The radiator on the wall breaks it.";
                Some(Prompt::refused(key, label))
            }
            Action::Bench | Action::Press | Action::Sickbed
                if stands_still(run, target.thing).is_some() =>
            {
                stands_still(run, target.thing).map(|why| Prompt::refused(key, why))
            }
            Action::Sickbed if run.me.is_wounded => Some(Prompt::hold(key, "Close the wound")),
            Action::Sickbed => Some(Prompt::hold(key, "Lie down and get warm")),
            Action::Rich => Some(Prompt::hold(key, target.verb)),
            Action::Hollow => Some(Prompt::hold(key, "Break the wall open")),
            Action::RouteTable if matches!(run.journey, Journey::Leg { .. }) => {
                let count = run
                    .who_rests()
                    .map_or(String::new(), |it| format!(". {it}"));
                Some(match why_no_rest(run, motion, player) {
                    _ if player.is_resting => Prompt::press(key, format!("Get up{count}")),
                    None => Prompt::press(key, format!("Rest until the stop{count}")),
                    Some(why) => Prompt::refused(key, why),
                })
            }
            Action::RouteTable if run.is_shut_in() => Some(Prompt::refused(key, NO_WAY_BACK)),
            Action::RouteTable if run.is_too_late_to_choose() => {
                Some(Prompt::refused(key, "Too late. Pull the lever."))
            }
            Action::RouteTable if run.waits_for_mate() => {
                Some(Prompt::refused(key, run.still_outside()))
            }
            Action::RouteTable => Some(Prompt::press(key, "Choose the next stop")),
            Action::Mate(who) => Some(Prompt::hold(key, format!("Pull the {} up", run.name(who)))),
            Action::Mains => {
                let label = if run.journey == Journey::Docked(crate::stops::Stop::Flooded) {
                    if run.flooded.powered {
                        "Cut pumps, raise water"
                    } else {
                        "Start pumps, lower water"
                    }
                } else {
                    "Light the yard, wake the hunters"
                };
                Some(Prompt::hold(key, label))
            }
            Action::Winch => Some(Prompt::hold(key, "Start the log winch")),
            Action::Brazier if !run.me.bag.contains(&Loot::Coal) => {
                Some(Prompt::refused(key, "It needs a coal out of your bag"))
            }
            Action::Brazier => Some(Prompt::hold(key, "Light it with one coal")),
            Action::Pit(handle) => Some(handle.prompt(run)),
            Action::Bench => {
                let job = target.kind.and_then(|bench| run.job(bench));
                let label = match (job, target.kind) {
                    // With its last piece in, it only waits for the bang.
                    (Some(job), _) => {
                        crate::goal::missing(run, Socket::Job(run.turn(), job.recipe))
                            .map(|missing| format!("{} needs {missing}", job.recipe.name()))
                    }
                    (_, kind) => kind.map(|kind| format!("Work at the {}", kind.make().name)),
                };
                label.map(|label| Prompt::press(key, label))
            }
            Action::Press if run.holds(Loot::Scrap) == 0 => {
                Some(Prompt::refused(key, "Stamp rounds. No scrap left"))
            }
            Action::Press => Some(Prompt::press(
                key,
                format!(
                    "Make {ROUNDS_PER_SCRAP} rounds from 1 scrap ({} left)",
                    run.holds(Loot::Scrap)
                ),
            )),
            Action::Stores => {
                let carried = run.me.bag.len();
                Some(Prompt::hold(key, format!("Empty your bag ({carried})")))
            }
            Action::Panelling => None,
            Action::Plan => Some(Prompt::refused(key, TOO_COLD)),
            // The key for jumping goes through the door.
            Action::StepOut | Action::Board => None,
            Action::Belonging => Some(Prompt::press(key, "Look at it")),
            Action::Coupling => Some(Prompt::hold(key, "Cut the car loose")),
            Action::Works(works) => Some(station::prompt(works, run)),
            Action::Device(device) => Some(device.prompt(run)),
        },
    };
    let mut prompts: Vec<Prompt> = first.into_iter().collect();
    if target.mouth.is_some_and(|mouth| mouth.is_a_crewmates(run)) {
        prompts.push(Prompt::press(key, "Make something of your own"));
    }
    if let Some(crossing) = target.crossing {
        let label = match (crossing, player.aboard) {
            (Crossing::Leap(_), true) => "Jump over",
            (Crossing::Leap(_), false) => "Jump back",
            (Crossing::Door(_), true) => "Step out or walk through",
            (Crossing::Door(_), false) => "Board or walk through",
        };
        prompts.push(Prompt::press(Button::Dash, label));
    }
    if player.aboard && run.is_docked() && run.whistle == 0.0 && run.waits_for_mate() {
        prompts.push(Prompt::press(Button::Whistle, "Whistle for the others"));
    }
    let wood = match target.action {
        Some(Action::Panelling) => Some(("boards", PANEL_WOOD)),
        _ => target
            .thing
            .and_then(|id| run.belonging(id))
            .filter(|thing| thing.is_built() && thing.kind != Kind::Core)
            .map(|thing| (thing.kind.make().name, thing.kind.wood())),
    };
    if let Some((name, wood)) = wood.filter(|(_, wood)| run.is_out_of_coal && *wood > 0) {
        let label = format!("Break up the {name} ({wood} wood)");
        prompts.push(Prompt::press(Button::Hit, label));
    }
    if run.carries_the_core() {
        prompts.push(Prompt::press(Button::Hit, "Put down the core"));
    }
    if !player.aboard || player.is_threatened {
        return prompts;
    }
    if target.movable(run).is_some() {
        prompts.push(Prompt::press(Button::Craft, "Move it"));
        let can_break = run.may_destroy() && !run.is_out_of_coal;
        if let Some((name, _)) = wood.filter(|_| can_break) {
            prompts.push(Prompt::press(Button::Hit, format!("Break up the {name}")));
        }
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

/// What the buttons do while somebody holds something up.
pub fn placing_prompts(run: &Run, placing: Placing) -> Vec<Prompt> {
    let Some(kind) = placing.kind(run) else {
        return Vec::new();
    };
    let mut prompts = vec![match placing.refused {
        None => Prompt::press(Button::Fire, "Put it here"),
        Some(_) => Prompt::refused(Button::Fire, "Put it here"),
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
            let has_fuel = run.holds(Loot::Coal) + run.holds(Loot::Wood) > 0;
            return (is_free && has_fuel && run.can_stoke()).then_some(Mouth::Fire);
        }
        // What stands there already can be mended in the cold, or a car that has lost its heat would
        // stay broken too.
        Action::Plan => Socket::Thing(item?.id),
        Action::Radiator(car) if car == run.cars_open => Socket::Radiator,
        Action::Upgrade(upgrade) => run.next_level(upgrade)?,
        Action::Bench if !run.can_build_in(run.belonging(item?.id)?.car()) => return None,
        // Without a piece to put in, the key opens the page to choose something else. If this player
        // has not begun a piece here, they can help the first crewmate's piece in seat order.
        Action::Bench => {
            let (who, job) = run.job_at(item?.kind)?;
            let socket = Socket::Job(who, job.recipe);
            next_piece(run, Mouth::Socket(socket), default()).ok()?;
            socket
        }
        _ => return None,
    };
    run.project(socket).map(|_| Mouth::Socket(socket))
}

impl Action {
    /// Whom it helps up. Two can lie on the very same spot, and every computer has to mean the same one.
    pub fn seat(self) -> Option<usize> {
        match self {
            Action::Mate(who) => Some(who),
            _ => None,
        }
    }
}

/// Whether a thing is on the player's side of the wall and good for something.
fn is_on_offer(action: Action, at: Vec2, aboard: bool, run: &Run) -> bool {
    let is_there = match action {
        Action::Coupling => run.rival.is_beside(),
        Action::Valve => run.fire.pressure > WORTH_VENTING,
        Action::Radiator(car) => car >= run.cars_open,
        Action::Upgrade(Upgrade::Wheels) => run.can_reach_the_wheels(),
        // Their drawings hang in the windows, and an open one cannot wait.
        Action::Upgrade(_) => !run.is_draughty,
        Action::Stores => !run.me.bag.is_empty(),
        Action::Lever => run.is_docked() && run.rival.phase.is_none(),
        Action::Panelling => run.is_out_of_coal,
        Action::Works(works) => run.is_docked() && run.offers(works),
        Action::Pit(handle) => handle.available(run),
        Action::Device(device) => device.offered(run),
        Action::Board | Action::StepOut => false,
        // Before the first coal there is one thing to do, wherever the pointer lies.
        _ if run.awaits_first_coal() => action == Action::Stove,
        // A previous seat can finish the rescue before the action is removed.
        Action::Mate(who) => run
            .person(who)
            .is_some_and(|person| person.fallen.is_some()),
        _ => true,
    };
    let is_outside = match action {
        Action::Upgrade(upgrade) => upgrade.is_outside(),
        _ => at.x >= TRAIN_WIDTH,
    };
    is_outside != aboard && is_there
}

/// What the pointer is on decides, and with nothing under it what is closest at hand. The left button
/// belongs to the weapon, so nobody uses something by a shot, and nobody shoots at what they use.
pub fn pick_target(
    menu: Res<Menu>,
    aim: Res<Aim>,
    run: Res<Run>,
    controls: Res<Controls>,
    opening: Res<Opening>,
    ground: Res<Ground>,
    player: Single<(&Player, &Pos, &mut Target)>,
    options: Query<(Entity, &Pos, &Action), Allow<Away>>,
    rich: Query<(Entity, &Pos, &Rich)>,
    items: Query<&Item>,
    strangers: Query<(&Stranger, &Pos)>,
) {
    let (player, pos, mut target) = player.into_inner();
    let key = controls.of(Button::Use);
    // Work that has begun goes on, wherever the pointer slips and whoever comes.
    let is_at_work = key.held && !key.just;
    let is_able = !menu.is_open()
        && !opening.is_on()
        && player.placing.is_none()
        && player.leap.is_none()
        && player.tram.is_none()
        && !run.expedition.field.hauling(player.who);
    target.just_hung = target.just_hung.filter(|&(id, pointer)| {
        let steady = match (pointer, aim.at) {
            (Some(from), Some(to)) => from.distance_squared(to) < 0.3 * 0.3,
            _ => pointer == aim.at,
        };
        steady
            && is_able
            && player.aboard
            && run.belonging(id).is_some_and(|thing| {
                !thing.is_lifted && !thing.is_built() && thing.tile().distance(pos.tile) < ARM
            })
    });
    let is_chased = strangers.iter().any(|(other, _)| other.is_hunting());
    target.crossing = if !menu.is_open() && !opening.is_on() {
        player.crossing(&run, &ground, &controls, pos.tile, is_chased)
    } else {
        None
    };
    // No page while somebody is after one.
    let is_hunted = strangers.iter().any(|(other, at)| {
        other.is_hunting()
            && other.aboard == player.aboard
            // A bench that stays shut would give this one away.
            && other.breed != Breed::Double
            && at.tile.distance(pos.tile) < FIGHTS_WITHIN
    });
    let is_page =
        |action: Action| matches!(action, Action::Bench | Action::Press | Action::RouteTable);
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
        .map(|(entity, at, _)| (entity, at, &Action::Rich));
    let offers: Vec<_> = options
        .iter()
        .chain(heaps)
        .filter(|(_, at, action)| is_able && is_on_offer(**action, at.tile, player.aboard, &run))
        .filter(|(.., action)| !(is_hunted && is_page(**action)))
        .filter_map(|(entity, at, action)| {
            let reach = match action {
                // A window can be behind whatever has been put up since.
                Action::Plan | Action::Window | Action::Radiator(_) | Action::Upgrade(_) => ARM,
                _ => REACH,
            };
            let thing = item_of(entity).and_then(|item| run.belonging(item.id));
            let cells = thing.map_or(Vec::new(), |thing| thing.place.cells(thing.kind));
            let near = match action {
                Action::Works(Works::Door(door)) => door.nearest(pos.tile),
                // Reach the face of the machinery beside you. A two-by-two
                // cradle's centre is out of arm's reach even at its rim.
                Action::Works(Works::Core) => {
                    at.tile + (pos.tile - at.tile).clamp(Vec2::splat(-0.5), Vec2::splat(0.5))
                }
                Action::Works(Works::Engine) => {
                    at.tile + Vec2::X * (pos.tile.x - at.tile.x).clamp(-0.5, 0.5)
                }
                _ => rich
                    .get(entity)
                    .map_or(at.tile, |(_, _, thing)| thing.nearest(at.tile, pos.tile)),
            };
            let away = cells
                .iter()
                .map(|cell| (cell.as_vec2() + 0.5).distance(pos.tile))
                .fold(near.distance(pos.tile), f32::min);
            // Most things are far away, and looking for walls on the way to them takes long.
            if away >= reach && !aim.on.contains(&entity) {
                return None;
            }
            let is_behind_a_wall = match action {
                // A fallen friend or a dropped case can be right against the far side of a wall.
                Action::Mate(_) | Action::Works(Works::Case) => !ground.is_clear(pos.tile, at.tile),
                Action::Works(Works::Door(_)) => ground.is_covered(pos.tile, near),
                Action::Rich
                | Action::Mains
                | Action::Brazier
                | Action::Pit(_)
                | Action::Works(_)
                | Action::Device(_) => ground.is_walled_off(pos.tile, near),
                _ => false,
            };
            if is_behind_a_wall {
                return None;
            }
            Some((entity, at, *action, away, away < reach))
        })
        .collect();
    let is_calm = !strangers.iter().any(|(other, _)| other.is_hunting());
    let foremost = aim.on.first().and_then(|entity| options.get(*entity).ok());
    let is_on_the_stove = foremost.is_some_and(|(.., action)| *action == Action::Stove);
    let best = offers
        .iter()
        .filter(|(.., is_in_reach)| *is_in_reach)
        .filter_map(|&(entity, at, action, near, _)| {
            if is_at_work && is_same(entity, action, &target) {
                return Some((entity, action, -1.0, at));
            }
            if action == Action::Plan
                && let Some((id, _)) = target.just_hung
                && item_of(entity).is_some_and(|it| it.id == id)
            {
                // A window that needs closing keeps its higher priority.
                return Some((entity, action, -0.25, at));
            }
            let rank = aim.on.iter().position(|other| *other == entity);
            let away = aim.at.map(|aim| aim.distance(at.tile));
            // People stop just outside the gate or across the lip of
            // the turbine. Their controls should work from there, too.
            let by_hand = match action {
                Action::Works(Works::Door(_)) => REACH,
                Action::Works(Works::Engine | Works::Pump(_) | Works::Wheel)
                | Action::Device(crate::expedition::Device::Cache) => 1.85,
                _ => AT_HAND,
            };
            let is_at_hand = near < by_hand && is_meant_from_beside(action);
            let score = match rank {
                // Furniture stands in front of the windows, and an open one cannot wait.
                Some(_) if action == Action::Window && !is_on_the_stove => -0.5,
                Some(rank) => rank as f32,
                // The first thing that anybody does needs no aim.
                None if is_waking && action == Action::Stove => 200.0,
                None => match away.filter(|away| *away < MEANS) {
                    Some(away) => 100.0 + away,
                    // A friend who lies there comes before everything else.
                    None if is_at_hand && matches!(action, Action::Mate(_)) => 200.0 + near,
                    None if is_at_hand => 210.0 + near,
                    None => return None,
                },
            };
            Some((entity, action, score, at))
        })
        .min_by(|(_, one, a, at_a), (_, other, b, at_b)| {
            let by_place = a.total_cmp(b).then(by_place(at_a, at_b));
            by_place.then(one.seat().cmp(&other.seat()))
        });
    target.is_too_far = best.is_none()
        && offers.iter().any(|(entity, _, action, ..)| {
            aim.on.contains(entity) && (is_calm || *action == Action::Stove)
        });
    let entity = best.map(|(entity, ..)| entity);
    let action = best.map(|(_, action, ..)| action);
    target.is_pointed_at = best.is_some_and(|(_, _, score, _)| score < 200.0);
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

/// What one can mean only by standing beside it. Furniture would light up all the time, and nobody
/// should drive off, rest or turn off the heat of a car because they stand beside the stove.
fn is_meant_from_beside(action: Action) -> bool {
    !matches!(
        action,
        Action::Belonging
            | Action::Panelling
            | Action::Switch(_)
            | Action::Regulator
            | Action::Lever
            | Action::RouteTable
            | Action::Upgrade(Upgrade::Armour | Upgrade::Shelves)
    )
}

/// Everything a single press does.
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
    player: Single<(&mut Player, &Pos, &Target)>,
    items: Query<&Item>,
) {
    let (mut player, pos, target) = player.into_inner();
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
        Action::RouteTable if run.is_too_late_to_choose() || run.is_shut_in() => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::Bench | Action::Press | Action::Sickbed
            if stands_still(&run, target.thing).is_some() =>
        {
            cues.write(by(Cue::MenuRefuse));
            say.write(Say::new(
                stands_still(&run, target.thing).unwrap_or_default(),
            ));
        }
        Action::Radiator(_) | Action::UnderIce | Action::Plan => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::Switch(car) if car >= run.cars_open => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::RouteTable if run.waits_for_mate() || run.waits_for_cart() => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::RouteTable if run.is_docked() => {
            menu.open(MenuKind::Routes);
            cues.write(by(Cue::MenuOpen));
        }
        Action::Bench => {
            let Some(bench) = target.kind else { return };
            player.reach = 0.3;
            menu.open(MenuKind::Station(bench));
            menu.cursor = run.first_entry(Page::Station(bench));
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
        Action::Switch(car) if !run.heating[car] => {
            player.reach = 0.3;
            run.heating[car] = true;
            cues.write(by(Cue::ValveOpens));
            effects.jolt(1.5);
            let name = Compartment::of(car).room().title;
            say.write(Say::new(format!("{name}: the heat goes into it again.")));
        }
        Action::Press if run.use_up(Loot::Scrap) => {
            let more = if run.has(Perk::Fingers) { 2 } else { 0 };
            let made = ROUNDS_PER_SCRAP + more;
            run.me.rounds += made;
            cues.write(by(Cue::Stamps));
            effects.jolt(3.5);
            let brass = Color::srgb(1.0, 0.8, 0.35);
            let at = Pos::at(
                run_tile(&run, target.thing.unwrap_or_default()),
                FLOOR + 6.0,
            );
            spray(&mut commands, &art, at, Layer::Train, brass, 12);
            gains.write(Gain {
                line: format!("+{made} rounds"),
                at,
            });
        }
        Action::Press => {
            cues.write(by(Cue::MenuRefuse));
        }
        Action::Belonging => {
            let Some((item, thing)) = item.and_then(|item| Some((item, run.belonging(item.id)?)))
            else {
                return;
            };
            let make = item.kind.make();
            let line = match make.marks.get(thing.mark) {
                _ if run.is_frozen(thing.id) => {
                    "Colder than the window. Press Q to move it to the stove.".into()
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

/// Why a thing that works does not do so where it stands.
fn stands_still(run: &Run, thing: Option<u32>) -> Option<String> {
    run.why_it_stands_still(run.belonging(thing?)?.car())
}

fn run_tile(run: &Run, id: u32) -> Vec2 {
    run.belonging(id)
        .map_or(Vec2::splat(2.0), |thing| thing.tile())
}

/// The valve of the boiler, and the lever that drives off at once.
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
    player: Single<(&mut Player, &mut Target)>,
) {
    let (mut player, mut target) = player.into_inner();
    let seconds = match target.action {
        Some(Action::Valve) => VENT_SECONDS,
        Some(Action::Lever) if run.can_drive_off() => LEVER_SECONDS,
        Some(Action::Lever) => {
            target.held = 0.0;
            return;
        }
        _ => return,
    };
    if menu.is_open() {
        return;
    }
    let key = controls.of(Button::Use);
    // A key that is still down from throwing coal in does not open the valve as well.
    let is_at_it = key.held && (key.just || target.held > 0.0);
    if !player.work(&mut target, is_at_it, time.delta_secs(), seconds) {
        return;
    }
    if target.action == Some(Action::Lever) {
        let to = run.pull_the_lever();
        effects.jolt(9.0);
        cues.write(by(Cue::WheelTurns));
        cues.write(by(Cue::FireFlares));
        cues.write(by(Cue::Whistle));
        say.write(Say::new(format!("Off. The points lead to {}.", to.name())));
        return;
    }
    run.vent();
    effects.jolt(4.0);
    cues.write(by(Cue::BoilerVents));
    say.write(Say::new("The steam is out. The boiler holds."));
    let valve = Pos::at(target.at, FLOOR + 14.0);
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
    if !target.work(key.held, time.delta_secs(), BREAK_SECONDS) {
        return;
    }
    run.flush_out();
    effects.jolt(7.0);
    cues.write(by(Cue::DoorGives));
    say.write(Say::new("Your wood is in there. So is something else."));
    let at = Pos::new(cell.x as f32 + 0.5, cell.y as f32 + 0.5, FLOOR);
    let splinters = Color::srgb_u8(156, 126, 97);
    spray(&mut commands, &art, at, Layer::Train, splinters, 34);
}
