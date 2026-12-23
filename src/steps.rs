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
/// A slow computer falls behind the clock instead of running after it for ever.
const MOST_PER_FRAME: u32 = 6;

#[derive(Resource, Default)]
pub struct Clock {
    /// Time that has passed on the wall and not in the game.
    owed: Duration,
    /// What the game takes for the time.
    time: Time,
}

/// Takes as many steps as the time since the last frame asks for, or fewer if the other player's
/// keys are not here yet.
pub fn run_steps(world: &mut World) {
    let passed = world.resource::<Time<Real>>().delta();
    world.resource_scope(|world, mut clock: Mut<Clock>| {
        let pace = world.resource::<Party>().pace();
        clock.owed += smooth(passed).mul_f32(pace);
        for _ in 0..MOST_PER_FRAME {
            if clock.owed < LENGTH {
                return;
            }
            let inputs = world.resource_scope(|world, mut party: Mut<Party>| {
                party.next(|| world.resource_mut::<Fingers>().take())
            });
            let Some(inputs) = inputs else { break };
            clock.owed -= LENGTH;
            let hands = &mut world.resource_mut::<Hands>().0;
            for (controls, input) in hands.iter_mut().zip(inputs) {
                *controls = controls.next(input);
            }
            let players = world.resource::<Run>().crew.len();
            let stands_still = world.resource::<Menus>().is_paused(players);
            clock
                .time
                .advance_by(if stands_still { Duration::ZERO } else { LENGTH });
            step(world, clock.time);
            world.resource_scope(|world, mut party: Mut<Party>| party.compare(world));
        }
        clock.owed = clock.owed.min(LENGTH);
    });
}

fn step(world: &mut World, time: Time) {
    let outside = std::mem::replace(&mut *world.resource_mut::<Time>(), time);
    world.run_schedule(Step);
    world.run_schedule(StateTransition);
    *world.resource_mut::<Time>() = outside;
}

/// On a screen with as many pictures a second as there are steps, each picture is one step. Without
/// this some would get none and the next one two.
fn smooth(passed: Duration) -> Duration {
    if passed.abs_diff(LENGTH) < LENGTH / 5 {
        LENGTH
    } else {
        passed
    }
}
