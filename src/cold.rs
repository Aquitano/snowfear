//! What the weather does to the player.

use bevy::prelude::*;

use crate::{
    country::chill,
    effects::Say,
    ground::Ground,
    iso::Pos,
    journey::Motion,
    learn::{Perk, Recipe},
    player::Player,
    run::{Ending, Journey, Run, Toll},
    sky::daylight,
    sound::{By, Cue, by},
    train::car_at,
};

/// Lost each second in the open, by day. It is what ends a trip outside, after a bit less than a
/// minute without any help.
const COLD_PER_SECOND: f32 = 1.3;
const NIGHT_COLD: f32 = 1.3;
const STORM_COLD: f32 = 1.5;
const SHELTERED_COLD: f32 = 0.6;
const LINED_COLD: f32 = 0.7;
const COAT_COLD: f32 = 0.75;
/// How long the tin stays warm, and what the cold can do to somebody who carries it.
pub const TIN_LASTS: f32 = 25.0;
const TIN_COLD: f32 = 0.5;
const WARM_UP_PER_SECOND: f32 = 9.0;
/// Aboard while something else is in there too.
const WARM_UP_IN_DANGER: f32 = 1.2;
/// The wind between the two trains takes nearly all that the stove gives, so what a meeting costs is
/// still felt when it is over.
const WARM_UP_BESIDE: f32 = 0.1;
/// In the train without a fire.
const UNHEATED_PER_SECOND: f32 = 0.8;
/// A wound does not let anybody get warm, not even aboard.
const BLEEDS_PER_SECOND: f32 = 0.7;
/// How much colder the open is with one.
const WOUND_CHILLS: f32 = 1.8;

/// How much more the cold takes in the dark.
pub fn by_night(hour: f32) -> f32 {
    NIGHT_COLD.lerp(1.0, daylight(hour))
}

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
    /// In the train, but the fire is out or something draws the warmth away.
    Unheated,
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
    /// Takes how much of the warmth is left, out of 100.
    pub fn of(share: f32) -> Self {
        match share {
            60.0.. => Stage::Warm,
            35.0.. => Stage::Chilled,
            15.0.. => Stage::Freezing,
            _ => Stage::Numb,
        }
    }
}

/// What the weather is doing to the player.
#[derive(Component, Default, Clone)]
pub struct Exposure {
    pub air: Air,
    /// Warmth won or lost each second.
    pub per_second: f32,
    /// Something in this car takes the warmth, although the stove burns.
    pub is_drained: bool,
    /// How many times the gauge has ticked because of that.
    pub ticks: u32,
    /// The worst stage so far, so that each one is announced once.
    worst: Stage,
}

pub fn feel_the_cold(
    time: Res<Time>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    player: Single<(&Player, &Pos, &mut Exposure)>,
    fires: Query<(&Pos, &Warms)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || run.ending.is_some() {
        return;
    }
    let (player, pos, mut exposure) = player.into_inner();
    let chill = match run.journey {
        Journey::Docked(stop) => chill(stop, run.trips),
        _ => 1.0,
    };
    let only_if = |holds: bool, factor: f32| if holds { factor } else { 1.0 };
    if player.aboard {
        let car = car_at(pos.tile.y);
        let is_cold = run.is_cold_in(car);
        exposure.is_drained = run.is_heated(car) && run.is_drained(car);
        exposure.air = if is_cold { Air::Unheated } else { Air::Aboard };
        exposure.per_second = match (is_cold, run.me.is_wounded) {
            (true, _) => -UNHEATED_PER_SECOND,
            (_, true) => -BLEEDS_PER_SECOND,
            _ if run.rival.phase.is_some() => WARM_UP_BESIDE,
            _ if player.is_threatened => WARM_UP_IN_DANGER,
            _ if run.has_made(Recipe::Stove) => 2.0 * WARM_UP_PER_SECOND / chill,
            _ => WARM_UP_PER_SECOND / chill,
        };
        if !is_cold && run.has_made(Recipe::Tin) {
            run.me.tin = TIN_LASTS;
        }
    } else {
        exposure.is_drained = false;
        let is_sheltered =
            ground.deck.is_none() && ground.indoors.contains(&pos.tile.floor().as_ivec2());
        let is_stormy = motion.storm > 0.5;
        let by_a_fire = fires
            .iter()
            .filter(|(fire, warms)| fire.tile.distance(pos.tile) < warms.reach)
            .map(|(_, warms)| warms.per_second)
            .max_by(f32::total_cmp);
        exposure.air = match by_a_fire {
            Some(_) => Air::ByAFire,
            None if is_sheltered => Air::Sheltered,
            None if is_stormy => Air::Storm,
            None => Air::Open,
        };
        let coats = run.count(Perk::Coat) as i32;
        let is_tin_warm = run.me.tin > 0.0;
        run.me.tin = (run.me.tin - dt).max(0.0);
        exposure.per_second = by_a_fire.unwrap_or(
            -COLD_PER_SECOND
                * by_night(run.hour)
                * chill
                * only_if(is_stormy, STORM_COLD)
                * only_if(is_sheltered, SHELTERED_COLD)
                * LINED_COLD.powi(coats)
                * only_if(run.has_made(Recipe::Coat), COAT_COLD)
                * only_if(is_tin_warm, TIN_COLD)
                * only_if(run.me.is_wounded, WOUND_CHILLS),
        );
    }
    let change = exposure.per_second * dt;
    if change < 0.0 {
        let by_the_wound = match (run.me.is_wounded, exposure.air) {
            (false, _) | (_, Air::Unheated) => 0.0,
            (_, Air::Aboard) => 1.0,
            _ => 1.0 - 1.0 / WOUND_CHILLS,
        };
        run.lose(-change * by_the_wound, Toll::Wound);
        let rest = if exposure.is_drained {
            Toll::Drain
        } else {
            Toll::Cold
        };
        run.lose(-change * (1.0 - by_the_wound), rest);
    } else {
        run.warm(change);
    }
    if run.me.warmth <= 0.0 {
        cues.write(by(Cue::Collapse));
        run.ending = Some(Ending::Frozen);
        return;
    }
    let stage = Stage::of(run.warmth_share());
    if stage == Stage::Warm && matches!(run.journey, Journey::Leg { .. }) {
        exposure.worst = Stage::Warm;
    }
    if stage > exposure.worst {
        exposure.worst = stage;
        let line = match stage {
            Stage::Warm | Stage::Chilled => return,
            Stage::Freezing if player.aboard => "You can barely stand.",
            Stage::Freezing => "Your hands are stiff. Go in and get warm.",
            Stage::Numb => "You can't feel your feet.",
        };
        say.write(Say::new(line));
    }
}
