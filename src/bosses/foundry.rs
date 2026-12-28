//! The big one of the casting yard, a furnace on two legs. It pours slag in lanes that go on burning, spits
//! it at whoever keeps away, slams the ground so that a wave runs out of it, and charges. Whoever stands so
//! that it charges into something solid cracks it open. From half its health on it runs hot: faster, with
//! fire in its steps, and it charges twice, but it has to let the steam out. Then it calls stokers, and one
//! that bursts beside it cracks it as well.

use bevy::{ecs::schedule::ScheduleConfigs, ecs::system::ScheduleSystem, prelude::*};

use super::{
    Bout, Reach,
    mind::{Mind, beside, call, draw_back, step_up},
    moves::{Arena, Sweep},
};
use crate::{
    art::{Art, creatures::Act},
    effects::{Effects, Particle, Say, flash, speck, spray},
    ground::Ground,
    iso::{Layer, Nudge, Pos},
    natives::stoker::Fuse,
    player::{Player, hurt},
    run::{Run, Toll},
    sound::{By, Cue},
    stops::AtStop,
    strangers::{Breed, LOSES_SIGHT, Stranger},
};

// The steps of its moves.
const WALKS: u8 = 0;
const POURS: u8 = 1;
const COOLS: u8 = 2;
const AIMS: u8 = 3;
const CHARGES: u8 = 4;
const LIFTS: u8 = 5;
const SLAMS: u8 = 6;
const OPEN: u8 = 7;
const SPITS: u8 = 8;
const FLARES: u8 = 9;

/// The share of its health from which on it runs hot, and at which it calls for the second time.
pub(super) const HOT: f32 = 0.5;
const CALLS_AGAIN: f32 = 0.2;
const RUNS_HOT: Color = Color::srgb(1.5, 0.92, 0.7);
/// Tiles per second and seconds between two moves, cold and hot.
const PACE: [f32; 2] = [2.4, 3.2];
const RESTS: [f32; 2] = [0.8, 0.5];
/// Seconds that it stands open: when it has cracked, and to vent after so many moves while it is hot.
const CRACKED: f32 = 1.5;
const VENTS: f32 = 1.2;
const VENTS_AFTER: u32 = 7;
/// How much more a hit takes out of a boss that stands open.
pub(super) const WHILE_OPEN: f32 = 1.5;

/// Seconds of warning, tiles and damage.
const POUR: (f32, f32, f32) = (0.9, 8.0, 16.0);
/// Tiles that it still comes closer before it pours or slams.
const STEPS_UP: f32 = 1.0;
const FAN: f32 = 0.45;
const LANE: f32 = 0.55;
/// Between two of the lanes that it pours while it is hot, in seconds.
const POURS_ON: f32 = 0.3;
const CHARGE: (f32, f32, f32) = (0.85, 9.0, 24.0);
/// The warning of a second charge, right after the first.
const TURNS: f32 = 0.7;
const SHOULDERS: f32 = 0.95;
const CHARGE_SPEED: f32 = 14.0;
/// It has run into something when it gets less far than this share of a step.
const RUNS_INTO: f32 = 0.7;
const SLAM: (f32, f32, f32) = (0.9, 2.5, 24.0);
/// The wave that runs out of the slam. Whoever has just got out goes back in, or farther away.
const WAVE: (f32, f32, f32) = (0.75, 4.4, 16.0);
/// Closer than this it slams.
const SLAMS_FROM: f32 = 3.0;
const SPIT: (f32, f32, f32) = (1.0, 1.1, 14.0);
/// Seconds between two of them, and how many, cold and hot. It walks on meanwhile.
const SPITS_EVERY: f32 = 0.45;
const SPITS_SO_MANY: [f32; 2] = [3.0, 4.0];
/// What bursts out of it when it begins to run hot.
const FLARE: (f32, f32, f32) = (1.0, 3.2, 18.0);
/// How close to it a stoker has to burst.
const CRACKS_WITHIN: f32 = 2.8;

const SLAG_BURNS: f32 = 6.0;
const SPIT_BURNS: f32 = 2.0;
const STEP_BURNS: f32 = 3.0;
const STEPS_APART: f32 = 0.95;
/// Seconds before a burning step hurts, so that nobody is surprised by it.
const CATCHES_FIRE: f32 = 0.6;
const BURN: f32 = 6.0;
const FIRE: Vec3 = Vec3::new(1.0, 0.42, 0.1);

/// Ground that burns for a while.
#[derive(Component, Clone, Copy)]
pub struct Slag {
    reach: Reach,
    waits: f32,
    left: f32,
}

/// Slag that is still in the air for so many seconds.
#[derive(Component)]
pub(super) struct Flies(f32, Slag);

#[cfg(test)]
impl Slag {
    pub fn holds(self, from: Vec2, at: Vec2) -> bool {
        self.reach.holds(from, at)
    }
}

/// Everybody who can be a target, by seat: who stands outside and on their feet.
pub(super) fn targets<'a>(
    run: &mut Run,
    players: impl Iterator<Item = (&'a Player, &'a Pos)>,
) -> Vec<(usize, Vec2)> {
    let turn = run.turn();
    let mut found = Vec::new();
    for (player, at) in players {
        run.turn_to(player.who);
        if !player.aboard && player.leap.is_none() && run.me.fallen.is_none() {
            found.push((player.who, at.tile));
        }
    }
    run.turn_to(turn);
    found.sort_by_key(|(who, _)| *who);
    found
}

/// Somebody else each time, of those it can still see.
pub(super) fn target(targets: &[(usize, Vec2)], from: Vec2, count: u32) -> Option<Vec2> {
    let near = targets
        .iter()
        .filter(|(_, at)| at.distance(from) < LOSES_SIGHT);
    let near: Vec<Vec2> = near.map(|(_, at)| *at).collect();
    near.get(count as usize % near.len().max(1)).copied()
}

/// How far a straight line gets before a wall.
pub(crate) fn free_way(ground: &Ground, from: Vec2, way: Vec2, far: f32) -> f32 {
    let wall = ground.wall_between(from, from + way * far);
    wall.map_or(far, |at| from.distance(at))
}

/// Sets the ground on fire.
fn lay(commands: &mut Commands, art: &Art, at: Vec2, slag: Slag) {
    const APART: f32 = 0.4;
    let places: Vec<Vec2> = match slag.reach {
        Reach::Lane { along, half } => {
            let count = (along.length() / APART).ceil().max(1.0) as u32;
            let side = along.normalize_or_zero().perp() * half;
            (0..=count)
                .flat_map(|index| {
                    let on = along * (index as f32 / count as f32);
                    // Uneven, but the same everywhere.
                    let shift = (index * 5 % 7) as f32 / 7.0 - 0.5;
                    [-0.8, -0.25, 0.3, 0.85].map(|aside| on + side * (aside + shift * 0.3))
                })
                .collect()
        }
        Reach::Circle(far) | Reach::Ring(_, far) => (0..7)
            .map(|index| Vec2::from_angle(index as f32 * 2.4) * far * (0.25 + 0.1 * index as f32))
            .collect(),
    };
    for (index, place) in places.iter().enumerate() {
        let bright = 1.4 + (index % 3) as f32 * 0.6;
        let color = Color::srgb(bright, bright * 0.38, 0.08);
        commands.spawn((
            speck(art, color, 2.0 + (index % 3) as f32),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: slag.left - (index % 5) as f32 * 0.15,
            },
            Pos::at(at + *place, 1.0),
            Layer::NearSide,
            Nudge(-0.5),
        ));
    }
    for place in places.iter().step_by(9) {
        let power = 0.9;
        flash(
            commands,
            Pos::at(at + *place, 0.0),
            FIRE,
            46.0,
            power,
            slag.left,
        );
    }
    commands.spawn((crate::InRun, AtStop, slag, Pos::at(at, 0.0)));
}

/// The slag comes down, cools, and burns whoever stands in it.
fn burn(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut effects: ResMut<Effects>,
    (mut say, mut cues): (MessageWriter<Say>, MessageWriter<By>),
    mut flying: Query<(Entity, &mut Flies, &Pos), Without<Player>>,
    mut slags: Query<(Entity, &mut Slag, &Pos), Without<Player>>,
    mut players: Query<(&mut Player, &Pos)>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut it, at) in &mut flying {
        it.0 -= dt;
        if it.0 <= 0.0 {
            commands.entity(entity).despawn();
            lay(&mut commands, &art, at.tile, it.1);
        }
    }
    let mut hot = Vec::new();
    for (entity, mut slag, at) in &mut slags {
        slag.waits -= dt;
        slag.left -= dt;
        if slag.left <= 0.0 {
            commands.entity(entity).despawn();
        } else if slag.waits <= 0.0 {
            hot.push((slag.reach, at.tile));
        }
    }
    if hot.is_empty() {
        return;
    }
    let turn = run.turn();
    let mut people: Vec<_> = players.iter_mut().collect();
    people.sort_by_key(|(player, _)| player.who);
    for (mut player, at) in people {
        let is_in_it = hot.iter().any(|(reach, from)| reach.holds(*from, at.tile));
        if player.aboard || !is_in_it {
            continue;
        }
        run.turn_to(player.who);
        let damage = (BURN, Toll::Strangers);
        hurt(
            &mut commands,
            &art,
            &mut run,
            &mut player,
            &mut effects,
            &mut say,
            &mut cues,
            *at,
            damage,
            Vec2::ZERO,
        );
    }
    run.turn_to(turn);
}

pub(super) fn fight() -> ScheduleConfigs<ScheduleSystem> {
    (burn, go_on).chain()
}

fn go_on(
    mut arena: Arena,
    fuses: Query<(&Fuse, &Pos), Without<Stranger>>,
    mut bosses: Query<(
        Entity,
        &mut Stranger,
        &mut Pos,
        &mut Bout,
        Option<&mut Mind>,
    )>,
) {
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    'bosses: for (entity, mut boss, mut pos, mut bout, mind) in &mut bosses {
        if boss.breed != Breed::Smelter || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut mind) = mind else {
            arena.commands.entity(entity).insert(Mind::default());
            continue;
        };
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let is_open = bout.step == OPEN;
        boss.set_boss_resistance(if is_open { WHILE_OPEN } else { 1.0 });
        bout.clock -= dt;
        let is_due = bout.clock <= 0.0;
        let hot = usize::from(bout.phase > 0);
        // What comes after this step, and for how long.
        let mut next = None;
        match bout.step {
            WALKS => 'walks: {
                let wanted = [HOT, CALLS_AGAIN].map(|share| boss.health_share() < share);
                let Some(at) = prey else {
                    boss.rouse();
                    continue 'bosses;
                };
                boss.perform_as(Act::Walk, 0.1);
                // Right behind a wall there is no place beside anybody.
                let around = match arena.ground.is_clear(pos.tile, at) {
                    true => beside(pos.tile, at),
                    false => at,
                };
                boss.go_to(&arena.ground, &mut pos, around, PACE[hot], dt);
                if wanted.get(usize::from(bout.phase)) == Some(&true) {
                    bout.phase += 1;
                    bout.count = 1;
                    boss.tint = RUNS_HOT;
                    let (left, far, damage) = FLARE;
                    let way = (at - pos.tile).normalize_or(Vec2::Y);
                    mind.to = arena.ground.slide(pos.tile, way * STEPS_UP, false);
                    arena.omen(mind.to, Reach::Circle(far), left, damage);
                    arena.sounds(Cue::BoilerWarns, pos.tile);
                    let embers = Color::srgb(2.4, 0.9, 0.2);
                    call(&mut arena, Breed::Stoker, pos.tile, prey, embers);
                    (bout.step, bout.clock) = (FLARES, left);
                    continue 'bosses;
                }
                if !is_due || !arena.ground.is_clear(pos.tile, at) {
                    break 'walks;
                }
                bout.count += 1;
                if hot > 0 && bout.count.is_multiple_of(VENTS_AFTER) {
                    (bout.step, bout.clock) = (OPEN, VENTS);
                    arena.sounds(Cue::BoilerVents, pos.tile);
                    continue 'bosses;
                }
                let way = (at - pos.tile).normalize_or(Vec2::Y);
                boss.facing = way;
                mind.chain = 0;
                let is_near = pos.tile.distance(at) < SLAMS_FROM;
                let moves = match is_near {
                    true => [(LIFTS, 4), (AIMS, 1), (SPITS, 1)],
                    false => [(POURS, 3), (AIMS, 2 - hot as u32), (SPITS, 3)],
                };
                let chosen = mind.choose(&mut arena.run.rng, &moves);
                let steps_up = arena.ground.slide(pos.tile, way * STEPS_UP, false);
                next = Some(match chosen {
                    LIFTS => {
                        let (left, far, damage) = SLAM;
                        mind.to = steps_up;
                        arena.omen(steps_up, Reach::Circle(far), left, damage);
                        arena.sounds(Cue::Roars, pos.tile);
                        (LIFTS, left)
                    }
                    AIMS => {
                        bout.aim = charge(&mut arena, pos.tile, way, CHARGE.0);
                        (AIMS, CHARGE.0)
                    }
                    SPITS => {
                        bout.aim = at;
                        (SPITS, SPITS_EVERY * SPITS_SO_MANY[hot])
                    }
                    _ => {
                        mind.to = steps_up;
                        let left = pour(&mut arena, steps_up, way, hot > 0);
                        arena.sounds(Cue::ValveOpens, pos.tile);
                        (POURS, left)
                    }
                });
            }
            POURS | LIFTS if !is_due => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
            }
            POURS => {
                arena.sounds(Cue::FireFlares, pos.tile);
                next = Some((COOLS, 0.2));
            }
            LIFTS => {
                let (left, far, damage) = WAVE;
                arena.omen(pos.tile, Reach::Ring(SLAM.1, far), left, damage);
                arena.effects.jolt(6.0);
                arena.sounds(Cue::Lands, pos.tile);
                next = Some((SLAMS, 0.25));
            }
            COOLS | SLAMS => {
                boss.perform_as(Act::Attack, 0.1);
                next = is_due.then_some((WALKS, RESTS[hot]));
            }
            SPITS => {
                boss.perform_as(Act::Walk, 0.1);
                let around = beside(pos.tile, prey.unwrap_or(bout.aim));
                boss.go_to(&arena.ground, &mut pos, around, PACE[hot], dt);
                let shot = |clock: f32| (clock / SPITS_EVERY).ceil();
                if let Some(at) = prey.filter(|_| shot(bout.clock) < shot(bout.clock + dt)) {
                    bout.aim = at;
                    spit(&mut arena, *pos, at);
                }
                // The last ones come down before it does anything else.
                next = is_due.then_some((WALKS, SPIT.0 - 0.1));
            }
            AIMS => {
                draw_back(&arena, &mut boss, &mut pos, dt);
                // A little farther than the mark, so that it does meet what ends it.
                next = is_due.then_some((CHARGES, (bout.aim.length() + 1.4) / CHARGE_SPEED));
            }
            CHARGES => {
                boss.perform_as(Act::Rush, 0.1);
                let wanted = bout.aim.normalize_or_zero() * CHARGE_SPEED * dt;
                let got = boss.slip(&arena.ground, &mut pos, wanted);
                if got < wanted.length() * RUNS_INTO {
                    next = Some((OPEN, CRACKED));
                } else if is_due && hot > 0 && mind.chain == 0 && prey.is_some() {
                    mind.chain = 1;
                    let way = prey.map_or(Vec2::Y, |at| (at - pos.tile).normalize_or(Vec2::Y));
                    boss.facing = way;
                    bout.aim = charge(&mut arena, pos.tile, way, TURNS);
                    next = Some((AIMS, TURNS));
                } else if is_due {
                    next = Some((WALKS, RESTS[hot]));
                }
            }
            FLARES => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
                if is_due {
                    let (sparks, layer) = (Color::srgb(2.6, 1.0, 0.2), Layer::NearSide);
                    spray(&mut arena.commands, &arena.art, *pos, layer, sparks, 60);
                    arena.effects.jolt(8.0);
                    arena.sounds(Cue::Boom, pos.tile);
                    next = Some((WALKS, 0.2));
                }
            }
            _ => {
                boss.perform_as(Act::Reel, 0.1);
                steam(&mut arena.commands, &arena.art, *pos, bout.clock, dt);
                next = is_due.then_some((WALKS, RESTS[hot]));
            }
        }
        let bursts = |(fuse, at): (&Fuse, &Pos)| {
            fuse.left < 0.05 && at.tile.distance(pos.tile) < CRACKS_WITHIN
        };
        if !is_open && fuses.iter().any(bursts) {
            next = Some((OPEN, CRACKED));
        }
        if let Some((step, clock)) = next {
            if step == OPEN {
                arena.effects.jolt(9.0);
                arena.sounds(Cue::Boom, pos.tile);
                let sparks = Color::srgb(2.2, 0.9, 0.3);
                let layer = Layer::NearSide;
                spray(&mut arena.commands, &arena.art, *pos, layer, sparks, 40);
            }
            (bout.step, bout.clock) = (step, clock);
        }
        // With fire behind every step nobody finds a way out of the next blow.
        let burns = hot > 0 && !matches!(bout.step, WALKS | OPEN);
        if burns && pos.tile.distance(mind.trail) > STEPS_APART {
            mind.trail = pos.tile;
            let slag = Slag {
                reach: Reach::Circle(0.45),
                waits: CATCHES_FIRE,
                left: STEP_BURNS,
            };
            lay(&mut arena.commands, &arena.art, pos.tile, slag);
        }
    }
}

/// Marks the lane of a charge. What stands in the way stops it, and that is what one wants.
fn charge(arena: &mut Arena, from: Vec2, way: Vec2, starts_in: f32) -> Vec2 {
    let along = way * free_way(&arena.ground, from, way, CHARGE.1);
    arena.sweep(Sweep {
        from,
        to: from + along,
        half: SHOULDERS,
        starts_in,
        speed: CHARGE_SPEED,
        damage: CHARGE.2,
    });
    arena.sounds(Cue::Roars, from);
    along
}

/// Marks one lane, or three with room between them while it is hot, which come one after the other from
/// either side. Returns the seconds until the last one.
fn pour(arena: &mut Arena, from: Vec2, way: Vec2, is_hot: bool) -> f32 {
    let (warns, far, damage) = POUR;
    let side = if arena.run.rng.bool() { FAN } else { -FAN };
    let turns: &[f32] = if is_hot { &[side, 0.0, -side] } else { &[0.0] };
    let mut left = warns;
    for turn in turns {
        let way = Vec2::from_angle(*turn).rotate(way);
        let along = way * free_way(&arena.ground, from, way, far);
        let reach = Reach::Lane { along, half: LANE };
        arena.omen(from, reach, left, damage);
        let slag = Slag {
            reach,
            // The blow itself comes first.
            waits: 0.3,
            left: SLAG_BURNS,
        };
        let flies = Flies(left, slag);
        arena
            .commands
            .spawn((crate::InRun, AtStop, flies, Pos::at(from, 0.0)));
        left += POURS_ON;
    }
    left - POURS_ON
}

/// A lump of slag in a high arc, which burns for a while where it lands.
fn spit(arena: &mut Arena, from: Pos, to: Vec2) {
    const CHEST: f32 = 44.0;
    const FALLS: f32 = 190.0;
    let (left, far, damage) = SPIT;
    arena.omen(to, Reach::Circle(far), left, damage);
    let slag = Slag {
        reach: Reach::Circle(far * 0.7),
        waits: 0.4,
        left: SPIT_BURNS,
    };
    let there = Pos::at(to, 0.0);
    arena
        .commands
        .spawn((crate::InRun, AtStop, Flies(left, slag), there));
    for (index, size) in [6.0, 5.0, 4.0, 3.0, 2.0].into_iter().enumerate() {
        // The smaller ones trail behind it.
        let late = index as f32 * 0.035;
        let bright = 3.0 - index as f32 * 0.4;
        arena.commands.spawn((
            speck(&arena.art, Color::srgb(bright, bright * 0.4, 0.1), size),
            Particle {
                drift: (to - from.tile) / left,
                rise: 0.5 * FALLS * left - CHEST / left,
                gravity: FALLS,
                left: left - late,
            },
            Pos::at(from.tile, CHEST - index as f32 * 3.0),
            Layer::NearSide,
            Nudge(1.0),
        ));
    }
    arena.sounds(Cue::FireFlares, from.tile);
}

/// White steam out of its seams while it stands open.
fn steam(commands: &mut Commands, art: &Art, at: Pos, clock: f32, dt: f32) {
    const EVERY: f32 = 0.06;
    let puff = (clock / EVERY).floor();
    if puff == ((clock + dt) / EVERY).floor() {
        return;
    }
    let way = Vec2::from_angle(puff * 2.4);
    commands.spawn((
        speck(art, Color::srgba(0.86, 0.9, 0.95, 0.7), 5.0),
        Particle {
            drift: way * 1.4,
            rise: 42.0,
            gravity: 0.0,
            left: 0.7,
        },
        Pos::at(at.tile + way * 0.5, 34.0),
        Layer::NearSide,
        Nudge(1.0),
    ));
}
