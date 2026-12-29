//! The clock of the game. It moves in steps of the same length on every computer and with every
//! screen, because two computers only stay in the same world if they count alike.

use std::time::Duration;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::{
    controls::{Controls, Deeds, Fingers},
    effects::Effects,
    menu::Menu,
    party::{self, Next, Party},
    run::{Run, SEATS, Screen},
    tryout::{self, Extras},
    turns::{Others, sit_down},
};

/// Everything that happens in the game happens in this schedule.
#[derive(ScheduleLabel, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Step;

/// What goes along with every step without being part of the game. It follows the player at this
/// computer, and no rule may depend on it.
#[derive(ScheduleLabel, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Picture;

pub const PER_SECOND: u32 = 60;
/// What a step takes, also while the world stands still.
pub const SECONDS: f32 = 1.0 / PER_SECOND as f32;
const LENGTH: Duration = Duration::from_nanos(1_000_000_000 / PER_SECOND as u64);
/// A step may come this much too early, in seconds. On a screen with as many pictures a second as
/// there are steps, a picture that is a little late would get none otherwise, and the next one two.
const EARLY: f64 = 0.0025;
/// How much faster time runs while everybody rests, and the most steps of that in one frame.
const RESTS_FAST: u32 = 8;
const MOST_AT_REST: u32 = 10;
/// A slow computer falls behind the clock instead of running after it for ever.
const MOST_PER_FRAME: u32 = 6;

#[derive(Resource, Default)]
pub struct Clock {
    /// Seconds that have passed on the wall and not in the game.
    owed: f64,
    /// What the game takes for the time.
    time: Time,
    /// Steps since the game began, for whoever draws between two of them.
    pub taken: u64,
}

impl Clock {
    /// How far it is from the last step to the next one, 0 to 1.
    pub fn share(&self) -> f32 {
        (self.owed / LENGTH.as_secs_f64()).clamp(0.0, 1.0) as f32
    }
}

/// Takes as many steps as the time since the last frame asks for, or fewer if it is not known yet what
/// the others do.
pub fn run_steps(world: &mut World) {
    let passed = world.resource::<Time<Real>>().delta();
    world.resource_scope(|world, mut clock: Mut<Clock>| {
        let pace = world.resource::<Party>().pace();
        clock.owed += passed.as_secs_f64() * pace;
        let length = LENGTH.as_secs_f64();
        let mut early = EARLY;
        let mut taken = 0;
        while taken < MOST_AT_REST {
            let is_resting = world.resource::<Run>().is_resting;
            if taken >= MOST_PER_FRAME && !is_resting {
                break;
            }
            // No line brings the keys for so many steps in time, so while all rest each key counts for
            // all the steps that would be one otherwise.
            let at_once = match is_resting && world.resource::<Party>().is_together() {
                true => RESTS_FAST,
                false => 1,
            };
            let speed = if is_resting { RESTS_FAST } else { 1 };
            let costs = length * f64::from(at_once) / f64::from(speed);
            if clock.owed < costs - early.min(costs / 2.0) {
                return;
            }
            let is_title = *world.resource::<State<Screen>>().get() == Screen::Title;
            let next = world.resource_scope(|world, mut party: Mut<Party>| {
                party.next(is_title, || world.resource_mut::<Fingers>().take())
            });
            let mut deeds = match next {
                Next::Step(deeds) => deeds,
                Next::Wait => break,
                Next::Left(who, why) => {
                    party::say_goodbye(world, who, why);
                    continue;
                }
                Next::Begin(start) => {
                    *clock = Clock {
                        taken: clock.taken + 1,
                        ..default()
                    };
                    party::begin(world, start);
                    return;
                }
            };
            if tryout::IS_IN {
                world.resource::<Extras>().press(&mut deeds);
            }
            early = 0.0;
            clock.owed -= costs;
            clock.taken += 1;
            taken += at_once;
            take_step(world, &mut clock.time, deeds);
            for _ in 1..at_once {
                // Whoever gets up is awake at once.
                if !world.resource::<Run>().is_resting {
                    break;
                }
                take_step(world, &mut clock.time, deeds);
            }
            world.resource_scope(|world, mut party: Mut<Party>| party.compare(world));
        }
        clock.owed = clock.owed.min(length);
    });
}

fn take_step(world: &mut World, time: &mut Time, deeds: [Deeds; SEATS]) {
    sit_down(world, 0);
    let mut controls = world.resource_mut::<Controls>();
    *controls = controls.next(deeds[0]);
    let mut others = world.resource_mut::<Others>();
    for (place, deeds) in others.all().zip(deeds).skip(1) {
        place.controls = place.controls.next(deeds);
    }
    // One of them reads while the others go on.
    let is_paused = {
        let mut others = world.resource::<Others>().of(world.resource::<Run>());
        world.resource::<Menu>().stops_the_world()
            && others.all(|place| place.menu.stops_the_world())
    };
    // A heavy blow holds everything still for a moment.
    let here = world.resource::<Party>().me;
    let players = world.resource::<Run>().players() as u32;
    let mut effects = world.resource_mut::<Effects>();
    effects.here = here;
    let is_frozen = effects.freeze > 0;
    // The more play, the shorter, or the blows of the others would stop everybody all the time.
    effects.freeze = effects.freeze.saturating_sub(players);
    time.advance_by(if is_paused || is_frozen {
        Duration::ZERO
    } else {
        LENGTH
    });
    // The picture does not flicker or shake either.
    let mut pictures = world.resource_mut::<Time<Virtual>>();
    match is_paused {
        true => pictures.pause(),
        false => pictures.unpause(),
    }
    step(world, *time);
}

fn step(world: &mut World, time: Time) {
    let outside = std::mem::replace(&mut *world.resource_mut::<Time>(), time);
    world.run_schedule(Step);
    world.run_schedule(StateTransition);
    let here = world.resource::<Party>().me;
    sit_down(world, here);
    world.run_schedule(Picture);
    *world.resource_mut::<Time>() = outside;
}
