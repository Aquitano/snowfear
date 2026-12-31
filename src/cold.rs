//! What the weather does to the player.

use bevy::{math::ops, prelude::*};

use crate::{
    country::chill,
    effects::{Banner, Say},
    fire::Heat,
    ground::Ground,
    iso::Pos,
    journey::Motion,
    learn::{Perk, Recipe},
    loot::{Rich, RichKind},
    player::Player,
    rider::chills,
    run::{Ending, Journey, Run, Toll},
    sky::daylight,
    sound::{By, Cue, by},
    spots, station,
    stops::Land,
    train::{CARS, Compartment, car_at},
};

/// Lost each second in the open, by day. It is what ends a trip outside, after about a minute without
/// any help.
const COLD_PER_SECOND: f32 = 1.6;
const NIGHT_COLD: f32 = 1.3;
const STORM_COLD: f32 = 1.5;
const SHELTERED_COLD: f32 = 0.6;
const LINED_COLD: f32 = 0.7;
const COAT_COLD: f32 = 0.67;
/// A found conductor's coat is useful without replacing the stronger crafted padded coat.
const FOUND_COAT_COLD: f32 = 0.88;
/// How long the tin stays warm, and what the cold can do to somebody who carries it.
pub const TIN_LASTS: f32 = 25.0;
const TIN_COLD: f32 = 0.5;
const WARM_UP_PER_SECOND: f32 = 9.0;
/// Aboard while something else is in there too.
const WARM_UP_IN_DANGER: f32 = 1.2;
/// The wind between the two trains takes nearly all that the stove gives, so what a meeting costs is
/// still felt when it is over.
const WARM_UP_BESIDE: f32 = 0.1;
/// A wound does not let anybody get warm, not even aboard.
const BLEEDS_PER_SECOND: f32 = 0.7;
/// How much colder the open is with one.
const WOUND_CHILLS: f32 = 1.8;
/// How near a radiator already warms somebody while its car still thaws, in tiles.
const BY_THE_RADIATOR: f32 = 2.2;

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
    /// Among the ice of a car that no heat has reached yet.
    Frozen,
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
    /// The worst stage that has been announced.
    worst: Stage,
    /// Frozen cars somebody has set foot in.
    been_in: [bool; CARS],
}

/// Out of a hundred. Over these somebody who freezes again, or nearly dies again, is warned again.
const WELL_OVER: f32 = 45.0;
const OVER_THE_WORST: f32 = 25.0;

impl Exposure {
    /// Whether the next thing they are told is that they freeze.
    pub fn is_about_to_warn(&self, share: f32) -> bool {
        let stage = Stage::of(share);
        stage >= Stage::Freezing && stage > self.worst
    }
}

pub fn feel_the_cold(
    time: Res<Time>,
    ground: Res<Ground>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut banner: ResMut<Banner>,
    player: Single<(&Player, &Pos, &mut Exposure)>,
    fires: Query<(&Pos, &Warms)>,
    trees: Query<(&Rich, &Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 || run.ending.is_some() {
        return;
    }
    let (player, pos, mut exposure) = player.into_inner();
    if run.me.fallen.is_some() {
        exposure.per_second = 0.0;
        // Whoever is pulled up again is warned again.
        exposure.worst = Stage::Warm;
        return;
    }
    let chill = match run.journey {
        Journey::Docked(stop) => chill(stop, run.trips),
        _ => 1.0,
    };
    let only_if = |holds: bool, factor: f32| if holds { factor } else { 1.0 };
    let shields = ops::powf(LINED_COLD, f32::from(run.count(Perk::Coat) as u8))
        * only_if(run.has_made(Recipe::Coat), COAT_COLD)
        * only_if(run.has_built(crate::train::Kind::Coat), FOUND_COAT_COLD)
        * only_if(run.me.tin > 0.0, TIN_COLD)
        * only_if(run.me.is_wounded, WOUND_CHILLS);
    if player.aboard {
        let car = car_at(pos.tile.y);
        let place = Compartment::of(car);
        let ice = run.ice[place.car()];
        let is_by_the_radiator =
            run.is_fed(car) && place.radiator().tile.distance(pos.tile) < BY_THE_RADIATOR;
        let is_cold = run.is_cold_in(car) && !(is_by_the_radiator && ice > 0.0);
        exposure.is_drained = run.is_heated(car) && run.is_drained(car);
        let was_cold = matches!(exposure.air, Air::Unheated | Air::Frozen);
        if is_cold && !was_cold && car < run.cars_open && !run.heating[car] {
            say.write(Say::new(format!(
                "The {} is switched off beside the stove.",
                place.room().title
            )));
        }
        exposure.air = match is_cold {
            true if ice > 0.0 => Air::Frozen,
            true => Air::Unheated,
            false => Air::Aboard,
        };
        if exposure.air == Air::Frozen {
            run.me.tin = (run.me.tin - dt).max(0.0);
            let is_new = run.heat(car) == Heat::Sealed && !exposure.been_in[place.car()];
            // The name would lie on the distance of the other train.
            if is_new && run.rival.distance().is_none() {
                exposure.been_in[place.car()] = true;
                banner.name_place_for(player.who, place.room().title, place.room().about);
            }
        }
        let unheated = Compartment::Living.room().cold;
        exposure.per_second = match (is_cold, run.me.is_wounded) {
            (true, _) if ice > 0.0 => -unheated.lerp(place.room().cold, ice) * shields,
            (true, _) => -unheated,
            (_, true) => -BLEEDS_PER_SECOND,
            _ if run.rival.phase.is_some() => WARM_UP_BESIDE,
            _ if player.is_threatened => WARM_UP_IN_DANGER,
            _ => WARM_UP_PER_SECOND / chill,
        };
        if exposure.per_second > 0. && run.working_car(Land::Woods) == Some(car) {
            exposure.per_second *= 1.5;
        }
        if !is_cold && run.has_made(Recipe::Tin) {
            run.me.tin = TIN_LASTS;
        }
    } else {
        exposure.is_drained = false;
        let is_sheltered = ground.deck.is_none()
            && (ground.indoors.contains(&pos.tile.floor().as_ivec2())
                || ground.stop.is_some_and(|stop| {
                    stop.land() == Land::Woods
                        && trees.iter().any(|(tree, at)| {
                            tree.kind == RichKind::Tree
                                && tree.taken == 0.0
                                && at.tile.distance(pos.tile) <= 2.5
                        })
                }));
        let is_stormy = motion.storm > 0.5 || run.observatory_gust;
        let by_a_fire = fires
            .iter()
            .filter(|(fire, warms)| fire.tile.distance(pos.tile) < warms.reach)
            .map(|(_, warms)| warms.per_second)
            .max_by(f32::total_cmp)
            .or_else(|| station::warmth(&run, &ground, pos.tile))
            .or_else(|| spots::warmth_behind_glass(&run, &ground, pos.tile));
        exposure.air = match by_a_fire {
            Some(_) => Air::ByAFire,
            None if is_sheltered => Air::Sheltered,
            None if is_stormy => Air::Storm,
            None => Air::Open,
        };
        run.me.tin = (run.me.tin - dt).max(0.0);
        exposure.per_second = by_a_fire.unwrap_or(
            -COLD_PER_SECOND
                * by_night(run.hour)
                * chill
                * only_if(is_stormy, STORM_COLD)
                * only_if(is_sheltered, SHELTERED_COLD)
                * shields,
        );
    }
    let is_ridden = run.me.rider.is_some();
    let is_warm_here = exposure.per_second >= 0.0;
    if is_ridden {
        exposure.per_second = chills(exposure.per_second, run.warmth_share());
    }
    let change = exposure.per_second * dt;
    if change < 0.0 {
        let by_the_wound = match (run.me.is_wounded, exposure.air) {
            (false, _) | (_, Air::Unheated) => 0.0,
            (_, Air::Aboard) => 1.0,
            _ => 1.0 - 1.0 / WOUND_CHILLS,
        };
        run.lose(-change * by_the_wound, Toll::Wound);
        let rest = if exposure.is_drained || is_ridden && player.aboard {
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
        // The sickbed may catch them, and then there is no time on the ground.
        exposure.worst = Stage::Warm;
        run.fall(Ending::Frozen);
        return;
    }
    let stage = Stage::of(run.warmth_share());
    // Whoever has got well over a mark can fall below it again. At its edge it is said only once.
    exposure.worst = match stage {
        Stage::Warm => Stage::Warm,
        Stage::Chilled if run.warmth_share() > WELL_OVER => exposure.worst.min(Stage::Chilled),
        Stage::Chilled => exposure.worst.min(Stage::Freezing),
        Stage::Freezing if run.warmth_share() > OVER_THE_WORST => {
            exposure.worst.min(Stage::Freezing)
        }
        Stage::Freezing | Stage::Numb => exposure.worst,
    };
    // Who believes in a fire that is none hears of it as soon as the needle falls.
    if stage <= exposure.worst || run.me.lie > 0.0 {
        return;
    }
    // What sits on their back leaves them just enough, so beside a good stove nobody is dying of it.
    if stage == Stage::Numb && is_ridden && is_warm_here {
        return;
    }
    exposure.worst = stage;
    let (title, line) = match (stage, exposure.air) {
        (Stage::Chilled, Air::Frozen) => {
            say.write(Say::new("This cold bites. Not much longer."));
            return;
        }
        (Stage::Warm | Stage::Chilled, _) => return,
        (Stage::Freezing, Air::Aboard) => ("You can barely stand", "Get warm before you go out."),
        (Stage::Freezing, Air::Unheated | Air::Frozen) => ("You are freezing", "Get to the stove."),
        (Stage::Freezing, _) => ("You are freezing", "Go in and get warm."),
        (Stage::Numb, Air::Aboard | Air::Unheated | Air::Frozen) => {
            ("You are nearly dead", "Get to the stove now.")
        }
        (Stage::Numb, _) => ("You are nearly dead", "Get to a fire now."),
    };
    banner.warn_one(player.who, title, line);
    cues.write(by(Cue::NeedleFalls));
}
