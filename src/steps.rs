//! The clock of the game. It moves in steps of the same length with every screen.

use std::time::Duration;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::{
    controls::{Controls, Fingers},
    effects::Effects,
    menu::Menu,
    run::Run,
};

/// Everything that happens in the game happens in this schedule.
#[derive(ScheduleLabel, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Step;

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
}

/// Takes as many steps as the time since the last frame asks for.
pub fn run_steps(world: &mut World) {
    let passed = world.resource::<Time<Real>>().delta();
    world.resource_scope(|world, mut clock: Mut<Clock>| {
        clock.owed += passed.as_secs_f64();
        let length = LENGTH.as_secs_f64();
        let mut early = EARLY;
        for taken in 0..MOST_AT_REST {
            let is_resting = world.resource::<Run>().is_resting;
            if taken >= MOST_PER_FRAME && !is_resting {
                break;
            }
            let costs = length / f64::from(if is_resting { RESTS_FAST } else { 1 });
            if clock.owed < costs - early.min(costs / 2.0) {
                return;
            }
            early = 0.0;
            clock.owed -= costs;
            let input = world.resource_mut::<Fingers>().take();
            let mut controls = world.resource_mut::<Controls>();
            *controls = controls.next(input);
            let is_paused = world.resource::<Menu>().stops_the_world();
            // A heavy blow holds everything still for a moment.
            let mut effects = world.resource_mut::<Effects>();
            let is_frozen = effects.freeze > 0;
            effects.freeze = effects.freeze.saturating_sub(1);
            clock.time.advance_by(if is_paused || is_frozen {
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
            step(world, clock.time);
        }
        clock.owed = clock.owed.min(length);
    });
}

fn step(world: &mut World, time: Time) {
    let outside = std::mem::replace(&mut *world.resource_mut::<Time>(), time);
    world.run_schedule(Step);
    world.run_schedule(StateTransition);
    *world.resource_mut::<Time>() = outside;
}
