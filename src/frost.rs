//! The ice that grows over the screen when the player is freezing.

use bevy::prelude::*;

use crate::{cold::Air, own::Own, run::Run, view::Mood};

/// Warmth at which the first crystals show.
const FIRST_ICE: f32 = 60.0;
const CREEPS_PER_SECOND: f32 = 0.16;
const MELTS_PER_SECOND: f32 = 0.45;
/// Ice left on the screen while a fire warms the player.
const LEFT_BY_A_FIRE: f32 = 0.55;
/// It grows at once on whoever stands in a frozen car, and faster than outside.
const IN_THE_ICE: f32 = 0.34;
const CREEPS_IN_THE_ICE: f32 = 0.4;

pub fn creep(time: Res<Time>, run: Res<Run>, own: Res<Own>, mut mood: ResMut<Mood>) {
    let left = match own.exposure.air {
        Air::ByAFire => LEFT_BY_A_FIRE,
        _ => 1.0,
    };
    let mut goal = ((FIRST_ICE - run.warmth_share()) / FIRST_ICE).clamp(0.0, 1.0) * left;
    let mut creeps = CREEPS_PER_SECOND;
    if own.exposure.air == Air::Frozen {
        goal = IN_THE_ICE + (1.0 - IN_THE_ICE) * goal;
        creeps = CREEPS_IN_THE_ICE;
    }
    let dt = time.delta_secs();
    mood.cold += (goal - mood.cold).clamp(-MELTS_PER_SECOND * dt, creeps * dt);
}
