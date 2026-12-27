//! What those do who only live in one land, and why one plays differently there. As in `bosses`, each of
//! them has a file with a system of its own, and announces what is hard to see coming with an `Omen`.
//! `Stranger::perform` holds the ordinary hunt back while a move goes on.

pub mod burrower;
mod drifter;
mod listener;
mod stalker;
pub mod stoker;
mod subject;

pub use subject::{Harm, Hide};

use bevy::{ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, prelude::*};

/// All of them, one after the other.
pub fn act() -> ScheduleConfigs<ScheduleSystem> {
    (
        stalker::act,
        stoker::act,
        drifter::act,
        listener::act,
        burrower::act,
        subject::act,
    )
        .chain()
}
