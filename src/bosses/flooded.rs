//! The big one of the flooded station. As long as the water stands it dives and comes up under people,
//! pushes a swell along the floor, lets the water rise around them, or draws them in with an undertow. When
//! it hurries, those who drowned with it come up as well. Pumped dry it can only walk, and goes to turn the
//! pumps off.

use bevy::prelude::*;

use super::{
    Bout, Omen, Reach,
    mind::{Mind, beside, call, step_up},
    moves::{Arena, Sweep, run_out},
};
use crate::{
    InRun,
    art::creatures::Act,
    effects::{Particle, ring, speck, spray},
    ground::within_reach,
    iso::{Layer, Pos},
    sound::Cue,
    spots::FloodControl,
    stops::AtStop,
    strangers::{Breed, Stranger},
};

const WADES: u8 = 0;
/// Goes under, and is under while the circle shows where it comes up.
const DIVES: u8 = 1;
const UNDER: u8 = 2;
const IS_UP: u8 = 3;
const RESTS: u8 = 4;
const SWELLS: u8 = 5;
const SPOUTS: u8 = 6;
const DRAWS: u8 = 7;
/// Without water.
const STRANDED: u8 = 8;
const CRAWLS: u8 = 9;
const SLAMS: u8 = 10;
const LIES_OPEN: u8 = 11;
const PULLS: u8 = 12;

/// The share of its health from which on it is faster. It calls then, and at the second.
pub(super) const HURRIES: f32 = 0.5;
const CALLS_AGAIN: f32 = 0.2;
const IS_HURRYING: Color = Color::srgb(0.75, 1.35, 1.25);
/// Tiles per second and seconds between two moves, before and after that.
const PACE: [f32; 2] = [2.7, 3.4];
const WAITS: [f32; 2] = [0.7, 0.4];
const DIVE_TAKES: f32 = 0.3;
const COMES_UP_IN: [f32; 2] = [0.95, 0.75];
const HOLE: f32 = 1.7;
const TIMES: [u32; 2] = [2, 3];
const RESTS_FOR: f32 = 1.0;
/// Seconds of warning.
const SWELLS_IN: f32 = 0.85;
/// The second one, how far to the side and how much later.
const ASIDE: f32 = 0.6;
const ASIDE_AFTER: f32 = 0.55;
const SWELL_RUNS: f32 = 1.0;
/// Tiles that it still comes closer meanwhile.
const STEPS_UP: f32 = 0.9;
/// Seconds of warning, tiles from the middle, tiles and damage of the spouts around somebody.
const SPOUT: (f32, f32, f32, f32) = (1.0, 2.2, 0.95, 16.0);
/// And how much later the one in the middle comes.
const CLOSES: f32 = 0.7;
/// The undertow takes hold between these two, and then its fists come down.
const UNDERTOW: (f32, Reach, f32) = (0.9, Reach::Ring(1.9, 4.4), 8.0);
const PULL: f32 = -9.0;
const FISTS_IN: f32 = 0.95;
const FISTS: f32 = 1.9;
const DRAWS_FROM: f32 = 3.2;
const SLAM_TAKES: f32 = 0.9;
const SLAM: f32 = 2.2;
const LIES_FOR: f32 = 2.0;
/// Between two slams, so that nobody can hold it in one place for good.
const CRAWLS_FOR: f32 = 1.4;
const CRAWL: f32 = 1.2;
const PULLS_FOR: f32 = 1.2;
const WATER: Color = Color::srgb(0.5, 0.72, 0.8);
const FOAM: Color = Color::srgb(0.8, 1.05, 1.1);

pub(super) fn fight(
    mut arena: Arena,
    switch: Query<&Pos, (With<FloodControl>, Without<Stranger>)>,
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
    for (entity, mut boss, mut pos, mut bout, mind) in &mut bosses {
        if boss.breed != Breed::Drowned || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut mind) = mind else {
            arena.commands.entity(entity).insert(Mind::default());
            continue;
        };
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        // One dive belongs to one person, so that the circles follow each other.
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let is_dry = arena.run.flooded.active && arena.run.flooded.level == 0;
        let hurry = usize::from(bout.phase > 0);
        if is_dry && bout.step < STRANDED {
            if bout.step == UNDER {
                pos.tile = bout.aim;
            }
            boss.come_up();
            splash(&mut arena, *pos, 24);
            (bout.step, bout.clock) = (STRANDED, 2.6);
        } else if !is_dry && bout.step >= STRANDED {
            (bout.step, bout.clock) = (WADES, 0.8);
        }
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        match bout.step {
            WADES => {
                let Some(prey) = prey else {
                    continue;
                };
                let wanted = [HURRIES, CALLS_AGAIN].map(|share| boss.health_share() < share);
                if wanted.get(usize::from(bout.phase)) == Some(&true) {
                    bout.phase += 1;
                    boss.tint = IS_HURRYING;
                    splash(&mut arena, *pos, 50);
                    arena.effects.jolt(6.0);
                    call(&mut arena, Breed::Walker, pos.tile, Some(prey), FOAM);
                }
                let around = beside(pos.tile, prey);
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, around, PACE[hurry], dt);
                if !is_over {
                    continue;
                }
                bout.count += 1;
                mind.chain = 0;
                let way = (prey - pos.tile).normalize_or(Vec2::Y);
                boss.facing = way;
                let moves = match prey.distance(pos.tile) < DRAWS_FROM {
                    true => [(DRAWS, 4), (DIVES, 2), (SWELLS, 1)],
                    false => [(DIVES, 3), (SPOUTS, 3), (SWELLS, 2)],
                };
                mind.to = arena.ground.slide(pos.tile, way * STEPS_UP, false);
                let chosen = mind.choose(&mut arena.run.rng, &moves);
                let left = match chosen {
                    DIVES => DIVE_TAKES,
                    SWELLS => {
                        swell(&mut arena, mind.to, way, SWELLS_IN);
                        if hurry > 0 {
                            // The next one comes to one side of it, and the other one is free.
                            let turn = if arena.run.rng.bool() { ASIDE } else { -ASIDE };
                            let way = Vec2::from_angle(turn).rotate(way);
                            swell(&mut arena, mind.to, way, SWELLS_IN + ASIDE_AFTER);
                        }
                        SWELLS_IN + ASIDE_AFTER * hurry as f32
                    }
                    SPOUTS => {
                        spouts(&mut arena, prey);
                        SPOUT.0 + CLOSES
                    }
                    _ => {
                        let (left, reach, damage) = UNDERTOW;
                        let push = PULL;
                        let blow = Omen {
                            reach,
                            left,
                            damage,
                            push,
                        };
                        super::omen(&mut arena.commands, &arena.art, mind.to, blow);
                        left
                    }
                };
                bout.step = chosen;
                bout.clock = left;
                arena.sounds(Cue::Roars, pos.tile);
            }
            DIVES if !is_over => {
                boss.perform_as(Act::Leap, 0.1);
                let to = prey.unwrap_or(pos.tile);
                boss.go_to(&arena.ground, &mut pos, to, PACE[hurry], dt);
            }
            DIVES => {
                splash(&mut arena, *pos, 18);
                boss.dive();
                // With nobody left it comes up where it is.
                let at = prey.unwrap_or(pos.tile);
                let lead = COMES_UP_IN[hurry];
                arena.omen(at, Reach::Circle(HOLE), lead, 22.0);
                (bout.step, bout.clock, bout.aim) = (UNDER, lead, at);
            }
            UNDER => {
                boss.perform(0.1);
                // One sees the water move where it is.
                let left = bout.clock.max(0.0) + dt;
                pos.tile = pos.tile.lerp(bout.aim, dt / left);
                if pos.tile.distance(mind.trail) > 0.3 {
                    mind.trail = pos.tile;
                    wake(&mut arena, pos.tile);
                }
                if !is_over {
                    continue;
                }
                pos.tile = bout.aim;
                boss.come_up();
                mind.chain += 1;
                splash(&mut arena, *pos, 34);
                arena.effects.jolt(5.0);
                arena.sounds(Cue::IceBreaks, pos.tile);
                if let Some(prey) = prey {
                    boss.facing = (prey - pos.tile).normalize_or(Vec2::Y);
                }
                (bout.step, bout.clock) = (IS_UP, 0.3);
                if mind.chain >= TIMES[hurry] && hurry > 0 {
                    // Whoever has just got out of the circle goes back in.
                    arena.omen(pos.tile, Reach::Ring(HOLE, 3.4), 0.75, 18.0);
                }
            }
            IS_UP => {
                boss.perform_as(Act::Attack, 0.1);
                if is_over {
                    (bout.step, bout.clock) = if mind.chain < TIMES[hurry] {
                        (DIVES, DIVE_TAKES)
                    } else {
                        (RESTS, RESTS_FOR)
                    };
                }
            }
            SWELLS if !is_over => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
            }
            SPOUTS if !is_over => {
                boss.perform_as(Act::Walk, 0.1);
                let to = prey.unwrap_or(pos.tile);
                boss.go_to(&arena.ground, &mut pos, to, PACE[hurry] * 0.7, dt);
            }
            DRAWS if !is_over => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
                foam(&mut arena, mind.to, bout.clock, dt);
            }
            DRAWS if mind.chain == 0 => {
                mind.chain = 1;
                bout.clock = FISTS_IN;
                let way = prey.map_or(Vec2::ZERO, |prey| prey - pos.tile);
                let step = way.clamp_length_max(0.4);
                mind.to = arena.ground.slide(pos.tile, step, false);
                arena.omen(mind.to, Reach::Circle(FISTS), FISTS_IN, 22.0);
            }
            SWELLS | SPOUTS | DRAWS => {
                if bout.step == DRAWS {
                    splash(&mut arena, *pos, 30);
                    arena.sounds(Cue::Lands, pos.tile);
                }
                // The water has to run out first.
                let waits = if bout.step == SWELLS {
                    SWELL_RUNS
                } else {
                    WAITS[hurry]
                };
                (bout.step, bout.clock) = (WADES, waits);
            }
            RESTS | LIES_OPEN | STRANDED if is_over => {
                (bout.step, bout.clock) = match bout.step {
                    RESTS => (WADES, WAITS[hurry]),
                    _ => (CRAWLS, CRAWLS_FOR),
                };
            }
            RESTS | LIES_OPEN | STRANDED => boss.perform_as(Act::Reel, 0.1),
            CRAWLS => {
                boss.perform_as(Act::Walk, 0.1);
                let near = prey.filter(|prey| prey.distance(pos.tile) < SLAM);
                if is_over && near.is_some() {
                    arena.omen(pos.tile, Reach::Circle(SLAM), SLAM_TAKES, 24.0);
                    (bout.step, bout.clock) = (SLAMS, SLAM_TAKES);
                    bout.count += 1;
                    continue;
                }
                let Some(switch) = switch.iter().next().map(|at| at.tile) else {
                    continue;
                };
                // The closest it gets. A door in between does not keep it from the cables.
                let cell = pos.tile.floor().as_ivec2();
                let there = within_reach(cell, |cell| arena.ground.is_open(cell, false))
                    .into_iter()
                    .map(|cell| cell.as_vec2() + 0.5)
                    .min_by(|a, b| a.distance(switch).total_cmp(&b.distance(switch)))
                    .unwrap_or(pos.tile);
                boss.go_to(&arena.ground, &mut pos, there, CRAWL, dt);
                if pos.tile.distance(there) < 0.4 {
                    boss.facing = switch - pos.tile;
                    (bout.step, bout.clock) = (PULLS, PULLS_FOR);
                }
            }
            SLAMS if is_over => (bout.step, bout.clock) = (LIES_OPEN, LIES_FOR),
            PULLS if is_over => {
                arena.run.flooded.powered = false;
                arena.run.flooded.timer = 0.0;
                arena.sounds(Cue::HitsIron, pos.tile);
                (bout.step, bout.clock) = (CRAWLS, CRAWLS_FOR);
            }
            _ => boss.perform(0.1),
        }
    }
}

fn splash(arena: &mut Arena, at: Pos, count: usize) {
    let layer = Layer::NearSide;
    spray(&mut arena.commands, &arena.art, at, layer, WATER, count);
    ring(&mut arena.commands, &arena.art, at, layer, WATER, HOLE);
}

/// A wall of water along the floor.
fn swell(arena: &mut Arena, from: Vec2, way: Vec2, starts_in: f32) {
    let (end, _) = run_out(&arena.ground, from, way, 9.0, &[]);
    arena.sweep(Sweep {
        from,
        to: end + way * 0.4,
        half: 1.0,
        starts_in,
        speed: 8.0,
        damage: 18.0,
    });
}

/// The water rises around somebody, and then where they stand. There is room between the outer ones.
fn spouts(arena: &mut Arena, prey: Vec2) {
    let (left, apart, far, damage) = SPOUT;
    let turn = arena.run.rng.f32();
    let around = (0..6)
        .map(|index| Vec2::from_angle((index as f32 + turn) * std::f32::consts::FRAC_PI_3) * apart);
    let around = around.map(|aside| (aside, left));
    for (aside, left) in around.chain([(Vec2::ZERO, left + CLOSES)]) {
        let at = prey + aside;
        if arena.ground.is_open(at.floor().as_ivec2(), false) {
            arena.omen(at, Reach::Circle(far), left, damage);
            let water = Spout(left);
            arena
                .commands
                .spawn((InRun, AtStop, water, Pos::at(at, 0.0)));
        }
    }
}

/// Water that shoots up in so many seconds.
#[derive(Component)]
pub(super) struct Spout(f32);

pub(super) fn gush(mut arena: Arena, mut spouts: Query<(Entity, &mut Spout, &Pos)>) {
    let dt = arena.dt();
    for (entity, mut spout, at) in &mut spouts {
        spout.0 -= dt;
        if spout.0 > 0.0 {
            continue;
        }
        arena.commands.entity(entity).despawn();
        for index in 0..22 {
            let index = index as f32;
            let around = Vec2::from_angle(index * 2.4) * 0.06 * (index % 9.0);
            arena.commands.spawn((
                speck(&arena.art, FOAM, 3.0 + index % 4.0),
                Particle {
                    drift: around * 0.8,
                    rise: 110.0 + index * 6.0,
                    gravity: 420.0,
                    left: 0.55 + index * 0.02,
                },
                Pos::at(at.tile + around, 2.0),
                Layer::NearSide,
            ));
        }
    }
}

/// What swims away to the sides of it while it is under.
fn wake(arena: &mut Arena, at: Vec2) {
    for index in 0..5 {
        let around = Vec2::from_angle(index as f32 * 1.26);
        arena.commands.spawn((
            speck(&arena.art, FOAM, 3.0),
            Particle {
                drift: around * 0.9,
                rise: 14.0,
                gravity: 40.0,
                left: 0.5,
            },
            Pos::at(at + around * 0.25, 2.0),
            Layer::NearSide,
        ));
    }
}

/// The water runs towards it.
fn foam(arena: &mut Arena, to: Vec2, clock: f32, dt: f32) {
    const EVERY: f32 = 0.05;
    let drop = (clock / EVERY).floor();
    if drop == ((clock + dt) / EVERY).floor() {
        return;
    }
    for index in 0..3 {
        let way = Vec2::from_angle(drop * 2.4 + index as f32 * 2.1);
        arena.commands.spawn((
            speck(&arena.art, FOAM, 3.0),
            Particle {
                drift: way.rotate(Vec2::from_angle(0.5)) * -5.0,
                rise: 0.0,
                gravity: 0.0,
                left: 0.55,
            },
            Pos::at(to + way * 4.2, 2.0),
            Layer::NearSide,
        ));
    }
}
