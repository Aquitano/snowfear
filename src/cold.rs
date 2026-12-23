//! What the weather does to the player.

use bevy::prelude::*;

use crate::{
    effects::Say,
    ground::Ground,
    iso::Pos,
    journey::{Blackout, Motion, Wake},
    player::Player,
    run::{Ending, Run},
    sky::daylight,
    sound::Cue,
    strangers::Stranger,
};

pub const STORM_AFTER: f32 = 100.0;
/// Seconds outside after which gusts announce the storm.
pub const GUSTS_AFTER: f32 = 80.0;
/// Lost each second in the open, by day.
const COLD_PER_SECOND: f32 = 0.8;
const NIGHT_COLD: f32 = 1.25;
const STORM_COLD: f32 = 1.8;
const SHELTERED_COLD: f32 = 0.5;
const LINED_COLD: f32 = 0.65;
const WARM_UP_PER_SECOND: f32 = 14.0;
/// Frostbite sets in each time this many seconds have been spent numb.
const BITE_SECONDS: f32 = 3.0;
const BITE: f32 = 4.0;
const MOST_FROSTBITE: f32 = 24.0;

/// Gives off heat to whoever stands close.
#[derive(Component, Clone, Copy)]
pub struct Warms {
    /// In tiles.
    pub reach: f32,
    pub per_second: f32,
}

/// The air around the player.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Air {
    #[default]
    Aboard,
    ByAFire,
    /// Inside a ruin, out of the wind.
    Sheltered,
    Open,
    Storm,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Stage {
    #[default]
    Warm,
    Chilled,
    Freezing,
    Numb,
}

impl Stage {
    pub fn of(warmth: f32) -> Self {
        match warmth {
            60.0.. => Stage::Warm,
            35.0.. => Stage::Chilled,
            15.0.. => Stage::Freezing,
            _ => Stage::Numb,
        }
    }
}

impl Run {
    /// 1 when the cold has got into the hands and legs, 0 while they still work.
    pub fn stiffness(&self) -> f32 {
        if Stage::of(self.warmth) >= Stage::Freezing {
            1.0
        } else {
            0.0
        }
    }
}

#[derive(Resource, Default)]
pub struct Exposure {
    pub air: Air,
    pub stage: Stage,
    /// Warmth won or lost each second.
    pub per_second: f32,
    /// The worst stage of this trip, so that each one is announced once.
    worst: Stage,
    numb_for: f32,
}

pub fn feel_the_cold(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut blackout: ResMut<Blackout>,
    mut say: MessageWriter<Say>,
    player: Single<(&Player, &Pos)>,
    ground: Res<Ground>,
    mut exposure: ResMut<Exposure>,
    mut cues: MessageWriter<Cue>,
    fires: Query<(&Pos, &Warms)>,
    strangers: Query<&Stranger>,
) {
    let dt = time.delta_secs().min(0.05);
    let (player, pos) = *player;
    exposure.stage = Stage::of(run.warmth);
    if blackout.is_running() {
        return;
    }
    if player.aboard {
        motion.outside_for = 0.0;
        exposure.air = Air::Aboard;
        exposure.per_second = 0.0;
        exposure.worst = Stage::Warm;
        exposure.numb_for = 0.0;
        if run.warmth <= 0.0 {
            run.ending = Some(Ending::Taken);
        } else if !strangers.iter().any(|stranger| stranger.aboard) {
            exposure.per_second = WARM_UP_PER_SECOND;
            run.warmth = (run.warmth + WARM_UP_PER_SECOND * dt).min(run.max_warmth());
        }
        return;
    }
    let before = motion.outside_for;
    motion.outside_for += dt;
    let passes = |mark: f32| before < mark && motion.outside_for >= mark;
    if passes(GUSTS_AFTER) {
        say.write(Say::new("The gusts are coming closer together. A storm."));
    } else if passes(STORM_AFTER) {
        say.write(Say::new("The storm is here. Get back."));
    }
    let storm = motion.outside_for > STORM_AFTER;
    let sheltered = ground.indoors.contains(&pos.tile.floor().as_ivec2());
    let by_a_fire = fires
        .iter()
        .find(|(fire, warms)| fire.tile.distance(pos.tile) < warms.reach);
    exposure.air = match by_a_fire {
        Some(_) => Air::ByAFire,
        None if sheltered => Air::Sheltered,
        None if storm => Air::Storm,
        None => Air::Open,
    };
    let only_if = |holds: bool, factor: f32| if holds { factor } else { 1.0 };
    exposure.per_second = match by_a_fire {
        Some((_, warms)) => warms.per_second,
        None => {
            -COLD_PER_SECOND
                * NIGHT_COLD.lerp(1.0, daylight(run.hour))
                * only_if(storm, STORM_COLD)
                * only_if(sheltered, SHELTERED_COLD)
                * only_if(run.lined_coat, LINED_COLD)
        }
    };
    run.warmth += exposure.per_second * dt;
    run.warmth = run.warmth.min(run.max_warmth());
    if run.warmth <= 0.0 {
        run.warmth = 1.0;
        blackout.start(Wake::FoundInTheSnow);
        cues.write(Cue::Collapse);
        return;
    }
    let stage = Stage::of(run.warmth);
    if stage > exposure.worst {
        exposure.worst = stage;
        match stage {
            Stage::Warm => {}
            Stage::Chilled => {
                say.write(Say::new("The cold is through your coat."));
            }
            Stage::Freezing => {
                say.write(Say::new("Your hands are stiff. Everything takes longer."));
            }
            Stage::Numb => {
                say.write(Say::new("You cannot feel your feet. Get warm."));
            }
        }
    }
    if stage < Stage::Numb || by_a_fire.is_some() {
        exposure.numb_for = 0.0;
        return;
    }
    exposure.numb_for += dt;
    if exposure.numb_for >= BITE_SECONDS && run.frostbite < MOST_FROSTBITE {
        exposure.numb_for = 0.0;
        if run.frostbite == 0.0 {
            say.write(Say::new(
                "Two fingers have gone white. Only sleep brings them back.",
            ));
        }
        run.frostbite = (run.frostbite + BITE).min(MOST_FROSTBITE);
    }
}
