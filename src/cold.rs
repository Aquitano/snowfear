//! What the weather does to the players.

use bevy::prelude::*;

use crate::{
    art::Art,
    blood::close_wound,
    effects::{Effects, Say},
    ground::Ground,
    iso::Pos,
    journey::{Blackout, Motion},
    menu::Menus,
    player::{Mate, Player, Stance, fall, other_than, stand_up},
    run::{Ending, Journey, NAMES, Person, Run},
    sky::daylight,
    sound::{By, Cue},
    strangers::Stranger,
    train::car_at,
};

pub const STORM_AFTER: f32 = 100.0;
/// Seconds outside after which gusts announce the storm.
pub const GUSTS_AFTER: f32 = 80.0;
/// Lost each second in the open, by day.
const COLD_PER_SECOND: f32 = 0.9;
const NIGHT_COLD: f32 = 1.25;
const STORM_COLD: f32 = 1.8;
const SHELTERED_COLD: f32 = 0.5;
const LINED_COLD: f32 = 0.65;
const WARM_UP_PER_SECOND: f32 = 14.0;
/// In a car without a stove.
const UNHEATED_PER_SECOND: f32 = 1.4;
const WOUNDED_COLD: f32 = 2.0;
/// A wound does not let anybody get warm, not even aboard.
const BLEEDS_PER_SECOND: f32 = 0.8;
/// Seconds beside a fire outside until it has closed a wound.
const CLOSES_AFTER: f32 = 1.5;
/// Frostbite sets in each time this many seconds have been spent numb.
const BITE_SECONDS: f32 = 3.0;
const BITE: f32 = 4.0;
const MOST_FROSTBITE: f32 = 24.0;
/// Two people this close, in tiles, share some of their warmth.
const HUDDLE_REACH: f32 = 1.8;
const HUDDLED_COLD: f32 = 0.65;
/// Someone who fell and got back into the warm train stands up at this warmth.
const STANDS_UP_AT: f32 = 30.0;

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
    /// In a car nobody heats.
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
    pub fn of(warmth: f32) -> Self {
        match warmth {
            60.0.. => Stage::Warm,
            35.0.. => Stage::Chilled,
            15.0.. => Stage::Freezing,
            _ => Stage::Numb,
        }
    }
}

impl Person {
    /// 1 when the cold has got into the hands and legs, 0 while they still work.
    pub fn stiffness(&self) -> f32 {
        if Stage::of(self.warmth) >= Stage::Freezing {
            1.0
        } else {
            0.0
        }
    }
}

/// What the weather is doing to one player.
#[derive(Component, Default, Clone)]
pub struct Exposure {
    pub air: Air,
    /// The other one is close enough to keep some of the cold off.
    pub huddled: bool,
    /// Warmth won or lost each second.
    pub per_second: f32,
    /// The worst stage of this trip, so that each one is announced once.
    worst: Stage,
    numb_for: f32,
    at_the_fire_for: f32,
}

/// The storm comes so many seconds after the first step outside, and going back in does not stop it.
pub fn pass_time_outside(
    time: Res<Time>,
    run: Res<Run>,
    blackout: Res<Blackout>,
    mut motion: ResMut<Motion>,
    mut say: MessageWriter<Say>,
    players: Query<&Player>,
) {
    if blackout.is_running() {
        return;
    }
    let before = motion.outside_for;
    if !matches!(run.journey, Journey::Docked(_)) {
        motion.outside_for = 0.0;
        motion.followed = false;
    } else if before > 0.0 || players.iter().any(|player| !player.aboard) {
        motion.outside_for += time.delta_secs().min(0.05);
    }
    let passes = |mark: f32| before < mark && motion.outside_for >= mark;
    if passes(GUSTS_AFTER) {
        say.write(Say::new("The wind is picking up. A storm is coming."));
    } else if passes(STORM_AFTER) {
        say.write(Say::new("The storm is here. Get back."));
    }
}

pub fn feel_the_cold(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    motion: Res<Motion>,
    blackout: Res<Blackout>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut menus: ResMut<Menus>,
    mut players: Query<(Entity, &mut Player, &Pos, &mut Exposure)>,
    ground: Res<Ground>,
    fires: Query<(&Pos, &Warms)>,
    strangers: Query<&Stranger>,
) {
    if blackout.is_running() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    let together = run.is_together();
    // The second player has to know about it when the first one falls in the same moment.
    let mut crew: Vec<Mate> = players
        .iter()
        .map(|(_, player, pos, _)| Mate::of(player, pos))
        .collect();
    let danger_aboard = strangers.iter().any(|stranger| stranger.aboard);
    let storm = motion.outside_for > STORM_AFTER;

    for (entity, mut player, pos, mut exposure) in &mut players {
        let who = player.who;
        if player.aboard {
            if player.stance == Stance::Lost {
                continue;
            }
            let is_cold = run.is_cold_in(car_at(pos.tile.y));
            *exposure = Exposure {
                air: if is_cold { Air::Unheated } else { Air::Aboard },
                ..default()
            };
            if run.crew[who].warmth <= 0.0 && player.is_up() {
                cues.write(By(who, Cue::Collapse));
                if together {
                    fall(&mut commands, &art, &mut run, entity, &mut player, pos);
                    tell_of_fall(&mut say, &mut menus, who, other_than(&crew, who));
                    note_fall(&mut crew, who, player.stance);
                } else {
                    run.ending = Some(if danger_aboard {
                        Ending::Taken
                    } else {
                        Ending::Frozen
                    });
                }
                continue;
            }
            exposure.per_second = match (is_cold, run.crew[who].is_wounded) {
                (true, _) if player.is_up() => -UNHEATED_PER_SECOND,
                (_, true) if player.is_up() => -BLEEDS_PER_SECOND,
                (true, _) => 0.0,
                _ if danger_aboard => 0.0,
                _ => WARM_UP_PER_SECOND,
            };
            run.warm(who, exposure.per_second * dt);
            let enough = STANDS_UP_AT.min(run.max_warmth(who));
            if !player.is_up() && run.crew[who].warmth >= enough {
                stand_up(&mut commands, entity, &mut player);
            }
            continue;
        }
        let sheltered = ground.indoors.contains(&pos.tile.floor().as_ivec2());
        let by_a_fire = fires
            .iter()
            .filter(|(fire, warms)| fire.tile.distance(pos.tile) < warms.reach)
            .max_by(|(_, a), (_, b)| a.per_second.total_cmp(&b.per_second));
        exposure.air = match by_a_fire {
            Some(_) => Air::ByAFire,
            None if sheltered => Air::Sheltered,
            None if storm => Air::Storm,
            None => Air::Open,
        };
        exposure.huddled = other_than(&crew, who).is_some_and(|other| keeps_warm(pos.tile, &other));
        match &mut player.stance {
            Stance::Up => {}
            Stance::Down { left } => {
                exposure.per_second = 0.0;
                // A fire next to them does not bring them back, but it buys time.
                if by_a_fire.is_none() {
                    *left -= dt;
                }
                if *left <= 0.0 {
                    player.stance = Stance::Lost;
                    commands.entity(entity).remove::<crate::interact::Action>();
                    say.write(Say::new(format!("{} does not answer.", NAMES[who])));
                }
                continue;
            }
            Stance::Lost => continue,
        }
        exposure.at_the_fire_for = match by_a_fire {
            Some(_) => exposure.at_the_fire_for + dt,
            None => 0.0,
        };
        if run.crew[who].is_wounded && exposure.at_the_fire_for > CLOSES_AFTER {
            close_wound(
                &mut commands,
                &art,
                &mut run,
                &mut effects,
                &mut say,
                &mut cues,
                who,
                *pos,
            );
        }
        let only_if = |holds: bool, factor: f32| if holds { factor } else { 1.0 };
        exposure.per_second = match by_a_fire {
            Some((_, warms)) => warms.per_second,
            None => {
                -COLD_PER_SECOND
                    * NIGHT_COLD.lerp(1.0, daylight(run.hour))
                    * only_if(storm, STORM_COLD)
                    * only_if(sheltered, SHELTERED_COLD)
                    * only_if(run.crew[who].lined_coat, LINED_COLD)
                    * only_if(exposure.huddled, HUDDLED_COLD)
                    * only_if(run.crew[who].is_wounded, WOUNDED_COLD)
            }
        };
        run.warm(who, exposure.per_second * dt);
        if run.crew[who].warmth <= 0.0 {
            cues.write(By(who, Cue::Collapse));
            if together {
                fall(&mut commands, &art, &mut run, entity, &mut player, pos);
                tell_of_fall(&mut say, &mut menus, who, other_than(&crew, who));
                note_fall(&mut crew, who, player.stance);
            } else {
                run.ending = Some(Ending::Frozen);
            }
            continue;
        }
        let stage = Stage::of(run.crew[who].warmth);
        if stage > exposure.worst {
            exposure.worst = stage;
            match stage {
                Stage::Warm => {}
                Stage::Chilled => {
                    say.write(Say::to(who, "The cold is through your coat."));
                }
                Stage::Freezing => {
                    say.write(Say::to(
                        who,
                        "Your hands are stiff. Everything takes longer.",
                    ));
                }
                Stage::Numb => {
                    say.write(Say::to(who, "You can't feel your feet. Get warm."));
                }
            }
        }
        if stage < Stage::Numb || by_a_fire.is_some() {
            exposure.numb_for = 0.0;
            continue;
        }
        exposure.numb_for += dt;
        let person = &mut run.crew[who];
        if exposure.numb_for >= BITE_SECONDS && person.frostbite < MOST_FROSTBITE {
            exposure.numb_for = 0.0;
            if person.frostbite == 0.0 {
                say.write(Say::to(
                    who,
                    "Two fingers have gone white. Sleep brings them back.",
                ));
            }
            person.frostbite = (person.frostbite + BITE).min(MOST_FROSTBITE);
        }
    }

    if !together || run.ending.is_some() {
        return;
    }
    // Whoever lies in a warm car gets up again, if nothing is there with them.
    let has_hope = players.iter().any(|(_, player, pos, _)| {
        let recovers = player.aboard
            && player.stance != Stance::Lost
            && !danger_aboard
            && !run.is_cold_in(car_at(pos.tile.y));
        player.is_up() || recovers
    });
    if !has_hope {
        run.ending = Some(if danger_aboard {
            Ending::Taken
        } else {
            Ending::Frozen
        });
    }
}

/// Whether someone at this place loses less warmth because of the other player.
pub fn keeps_warm(tile: Vec2, other: &Mate) -> bool {
    !other.aboard && other.stance != Stance::Lost && other.tile.distance(tile) < HUDDLE_REACH
}

fn note_fall(crew: &mut [Mate], who: usize, stance: Stance) {
    if let Some(own) = crew.iter_mut().find(|mate| mate.who == who) {
        own.stance = stance;
    }
}

/// Nobody is told to help who lies in the snow themselves.
fn tell_of_fall(say: &mut MessageWriter<Say>, menus: &mut Menus, who: usize, mate: Option<Mate>) {
    let Some(mate) = mate.filter(|mate| mate.stance == Stance::Up) else {
        say.write(Say::to(who, "Your legs are gone. Crawl."));
        return;
    };
    say.write(Say::to(
        who,
        format!("Your legs are gone. Crawl, or wait for {}.", mate.name()),
    ));
    menus.0[mate.who].look_up();
    say.write(Say::to(
        mate.who,
        format!("{} is down. Pull {} up.", NAMES[who], NAMES[who]),
    ));
}
