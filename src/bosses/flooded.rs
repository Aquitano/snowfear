//! The big one of the flooded station. As long as the water stands it dives and comes up under people,
//! or pushes a swell along the floor. Pumped dry it can only walk, and goes to turn the pumps off.

use bevy::prelude::*;

use super::{
    Bout, Reach,
    moves::{Arena, Sweep, run_out},
};
use crate::{
    art::creatures::Act,
    effects::{Say, ring, spray},
    ground::within_reach,
    iso::{Layer, Pos},
    sound::Cue,
    spots::FloodControl,
    strangers::{Breed, Stranger},
};

const WADES: u8 = 0;
/// Goes under, and is under while the circle shows where it comes up.
const DIVES: u8 = 1;
const UNDER: u8 = 2;
const IS_UP: u8 = 3;
const RESTS: u8 = 4;
const SWELLS: u8 = 5;
/// Without water.
const STRANDED: u8 = 6;
const CRAWLS: u8 = 7;
const SLAMS: u8 = 8;
const LIES_OPEN: u8 = 9;
const PULLS: u8 = 10;

/// The share of its health from which on it is faster.
pub(super) const HURRIES: f32 = 0.5;
const DIVE_TAKES: f32 = 0.4;
const COMES_UP_IN: f32 = 0.95;
/// Below half of its health it is faster, and the last time a wave runs outwards from it.
const COMES_UP_SOON: f32 = 0.75;
const HOLE: f32 = 1.7;
const TIMES: u32 = 3;
const RESTS_FOR: f32 = 2.6;
const SLAM_TAKES: f32 = 0.9;
const SLAM: f32 = 2.2;
const LIES_FOR: f32 = 2.0;
/// Between two slams, so that nobody can hold it in one place for good.
const CRAWLS_FOR: f32 = 1.4;
const CRAWL: f32 = 1.2;
const PULLS_FOR: f32 = 1.2;
const WATER: Color = Color::srgb(0.5, 0.72, 0.8);

pub(super) fn fight(
    mut arena: Arena,
    mut say: MessageWriter<Say>,
    switch: Query<&Pos, (With<FloodControl>, Without<Stranger>)>,
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout)>,
    // How often it has come up since it began to dive.
    mut times: Local<u32>,
) {
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    for (mut boss, mut pos, mut bout) in &mut bosses {
        if boss.breed != Breed::Drowned || boss.health() <= 0.0 {
            continue;
        }
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        // One dive belongs to one person, so that the circles follow each other.
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let is_dry = arena.run.flooded.active && arena.run.flooded.level == 0;
        if boss.health_share() < HURRIES && bout.phase == 0 {
            bout.phase = 1;
            arena.sounds(Cue::Roars, pos.tile);
            say.write(Say::new(
                "It is faster now. Step back in on the third pass.",
            ));
        }
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        if is_dry && bout.step < STRANDED {
            boss.come_up();
            splash(&mut arena, *pos, 24);
            say.write(Say::new("The water leaves it lying there."));
            (bout.step, bout.clock) = (STRANDED, RESTS_FOR);
        } else if !is_dry && bout.step >= STRANDED {
            (bout.step, bout.clock) = (WADES, 0.8);
        }
        match bout.step {
            WADES => {
                let Some(prey) = prey else {
                    continue;
                };
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, prey, 2.4, dt);
                if !is_over {
                    continue;
                }
                bout.count += 1;
                if bout.count % 3 == 0 {
                    boss.facing = prey - pos.tile;
                    swell(&mut arena, *pos, prey);
                    (bout.step, bout.clock) = (SWELLS, 0.8);
                } else {
                    *times = 0;
                    arena.sounds(Cue::Roars, pos.tile);
                    (bout.step, bout.clock) = (DIVES, DIVE_TAKES);
                }
            }
            DIVES if is_over => {
                splash(&mut arena, *pos, 18);
                boss.dive();
                // With nobody left it comes up where it is.
                let at = prey.unwrap_or(pos.tile);
                let lead = if bout.phase > 0 {
                    COMES_UP_SOON
                } else {
                    COMES_UP_IN
                };
                arena.omen(at, Reach::Circle(HOLE), lead, 22.0);
                (bout.step, bout.clock, bout.aim) = (UNDER, lead, at);
            }
            UNDER => {
                boss.perform(0.1);
                if !is_over {
                    continue;
                }
                pos.tile = bout.aim;
                boss.come_up();
                *times += 1;
                splash(&mut arena, *pos, 34);
                arena.effects.jolt(5.0);
                arena.sounds(Cue::IceBreaks, pos.tile);
                if let Some(prey) = prey {
                    boss.facing = (prey - pos.tile).normalize_or(Vec2::Y);
                }
                (bout.step, bout.clock) = (IS_UP, 0.6);
                if *times >= TIMES && bout.phase > 0 {
                    // Whoever has just got out of the circle goes back in.
                    arena.omen(pos.tile, Reach::Ring(HOLE, 3.4), 0.7, 18.0);
                    bout.clock = 0.8;
                }
            }
            IS_UP => {
                boss.perform_as(Act::Attack, 0.1);
                if is_over {
                    (bout.step, bout.clock) = if *times < TIMES {
                        (DIVES, DIVE_TAKES)
                    } else {
                        (RESTS, RESTS_FOR)
                    };
                }
            }
            SWELLS if is_over => {
                boss.perform_as(Act::Attack, 0.1);
                (bout.step, bout.clock) = (RESTS, RESTS_FOR);
            }
            RESTS | LIES_OPEN | STRANDED if is_over => {
                (bout.step, bout.clock) = match bout.step {
                    RESTS => (WADES, 1.0),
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
                say.write(Say::new("It tore out the pump cables."));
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
fn swell(arena: &mut Arena, pos: Pos, prey: Vec2) {
    let way = (prey - pos.tile).normalize_or(Vec2::Y);
    let (end, _) = run_out(&arena.ground, pos.tile, way, 9.0, &[]);
    arena.sweep(Sweep {
        from: pos.tile,
        to: end + way * 0.4,
        half: 1.1,
        starts_in: 0.8,
        speed: 8.0,
        damage: 18.0,
    });
}
