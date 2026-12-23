//! The clock of the game. It moves in steps of the same length on every computer and with every
//! screen, because two computers only stay in the same world if they count alike.

use std::time::Duration;

use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

use crate::{
    controls::{Fingers, Hands},
    menu::Menus,
    party::Party,
    run::Run,
};

/// Everything that happens in the game happens in this schedule.
#[derive(ScheduleLabel, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Step;

pub const PER_SECOND: u32 = 60;
const LENGTH: Duration = Duration::from_nanos(1_000_000_000 / PER_SECOND as u64);
/// A step may come this much too early, in seconds. On a screen with as many pictures a second as
/// there are steps, a picture that is a little late would get none otherwise, and the next one two.
const EARLY: f64 = 0.0025;
/// A slow computer falls behind the clock instead of running after it for ever.
const MOST_PER_FRAME: u32 = 6;

#[derive(Resource, Default)]
pub struct Clock {
    /// Seconds that have passed on the wall and not in the game.
    owed: f64,
    /// What the game takes for the time.
    time: Time,
}

/// Takes as many steps as the time since the last frame asks for, or fewer if the other player's
/// keys are not here yet.
pub fn run_steps(world: &mut World) {
    let passed = world.resource::<Time<Real>>().delta();
    world.resource_scope(|world, mut clock: Mut<Clock>| {
        let pace = world.resource::<Party>().pace();
        clock.owed += passed.as_secs_f64() * pace;
        let length = LENGTH.as_secs_f64();
        let mut enough = length - EARLY;
        for _ in 0..MOST_PER_FRAME {
            if clock.owed < enough {
                return;
            }
            enough = length;
            let inputs = world.resource_scope(|world, mut party: Mut<Party>| {
                party.next(|| world.resource_mut::<Fingers>().take())
            });
            let Some(inputs) = inputs else { break };
            clock.owed -= length;
            let hands = &mut world.resource_mut::<Hands>().0;
            for (controls, input) in hands.iter_mut().zip(inputs) {
                *controls = controls.next(input);
            }
            let players = world.resource::<Run>().crew.len();
            let stands_still = world.resource::<Menus>().is_paused(players);
            clock
                .time
                .advance_by(if stands_still { Duration::ZERO } else { LENGTH });
            // The picture does not flicker or shake either.
            let mut pictures = world.resource_mut::<Time<Virtual>>();
            match stands_still {
                true => pictures.pause(),
                false => pictures.unpause(),
            }
            step(world, clock.time);
            world.resource_scope(|world, mut party: Mut<Party>| party.compare(world));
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
