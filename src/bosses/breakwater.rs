//! The big one of the breakwater, frozen into its own ice. It stamps rings into the floe and hurls its
//! anchor. The floe breaks under it where it has stamped before, and then it has to climb out.

use bevy::prelude::*;

use super::{
    Bout, Reach,
    moves::{Arena, Sweep, run_out},
};
use crate::{
    InRun,
    art::creatures::Act,
    effects::{Say, ring, spray},
    ground::within_reach,
    iso::{Layer, Pos},
    sound::Cue,
    spots::Shock,
    stops::AtStop,
    strangers::{Breed, Stranger},
};

const TREADS: u8 = 0;
const STAMPS: u8 = 1;
const HURLS: u8 = 2;
const RESTS: u8 = 3;
const AIMS: u8 = 4;
const SLIDES: u8 = 5;
const SINKS: u8 = 6;

/// Below this share of its health the ice falls off it, and it slides.
pub(super) const SHEDS: f32 = 0.5;
/// From the middle outwards, and when each of them comes down after the first sign of it.
const RINGS: [([f32; 2], f32); 3] = [([0.0, 1.7], 0.9), ([1.7, 3.2], 1.45), ([3.2, 4.7], 2.0)];
const CRACKS: f32 = 0.34;
const RESTS_FOR: f32 = 2.2;
const HURLS_IN: f32 = 0.85;
const HURLS_FAR: f32 = 10.0;
const ANCHOR: f32 = 13.0;
const AIMS_FOR: f32 = 0.95;
/// Nobody gets out of the way of something this wide that starts on top of them.
const SLIDES_FROM: f32 = 2.5;
const SLIDE: f32 = 9.5;
const SLIDES_FAR: f32 = 10.0;
const CLIMBS_FOR: f32 = 3.0;
const ICE: Color = Color::srgb(0.75, 0.95, 1.15);
const WATER: Color = Color::srgb(0.5, 0.72, 0.8);

pub(super) fn fight(
    mut arena: Arena,
    mut say: MessageWriter<Say>,
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout)>,
) {
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    for (mut boss, mut pos, mut bout) in &mut bosses {
        if boss.breed != Breed::Icebound || boss.health() <= 0.0 {
            continue;
        }
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        if boss.health_share() < SHEDS && bout.phase == 0 {
            bout.phase = 1;
            shatter(&mut arena, *pos, ICE, 40);
            arena.sounds(Cue::Roars, pos.tile);
            say.write(Say::new("The ice falls off it. Now it is fast."));
        }
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        if bout.step != SINKS && is_hole(&arena, pos.tile) {
            shatter(&mut arena, *pos, WATER, 40);
            (bout.step, bout.clock) = (SINKS, CLIMBS_FOR);
        }
        match bout.step {
            TREADS => {
                let Some(prey) = prey else {
                    continue;
                };
                boss.perform_as(Act::Walk, 0.1);
                boss.go_to(&arena.ground, &mut pos, prey, 2.3, dt);
                if !is_over {
                    continue;
                }
                boss.facing = (prey - pos.tile).normalize_or(Vec2::Y);
                let is_near = prey.distance(pos.tile) < RINGS[2].0[1];
                bout.count += 1;
                bout.aim = prey;
                if bout.phase > 0 && bout.count % 3 != 0 && slide(&mut arena, &pos, &mut bout, prey)
                {
                    continue;
                }
                if is_near && bout.count % 2 == 1 {
                    for ([near, far], left) in RINGS {
                        let reach = match near {
                            0.0 => Reach::Circle(far),
                            _ => Reach::Ring(near, far),
                        };
                        arena.omen(pos.tile, reach, left, 24.0);
                    }
                    (bout.step, bout.clock) = (STAMPS, RINGS[2].1);
                } else {
                    for lane in anchors(&pos, &bout) {
                        let to = arena.ground.wall_between(lane.from, lane.to);
                        let to = to.unwrap_or(lane.to);
                        arena.sweep(Sweep { to, ..lane });
                    }
                    (bout.step, bout.clock) = (HURLS, HURLS_IN);
                }
            }
            STAMPS => {
                let since = RINGS[2].1 - bout.clock;
                let is_down = since >= RINGS[0].1;
                boss.perform_as(if is_down { Act::Attack } else { Act::Wind }, 0.1);
                for (reach, lands) in RINGS {
                    if since >= lands && since - dt < lands {
                        let shock = Shock {
                            reach,
                            strain: CRACKS,
                        };
                        arena.commands.spawn((InRun, AtStop, shock, *pos));
                        arena.sounds(Cue::Lands, pos.tile);
                    }
                }
                if is_over {
                    (bout.step, bout.clock) = (RESTS, RESTS_FOR);
                }
            }
            HURLS if is_over => {
                for lane in anchors(&pos, &bout) {
                    let to = arena.ground.wall_between(lane.from, lane.to);
                    let to = to.unwrap_or(lane.to);
                    arena.hurl(Sweep { to, ..lane }, Color::srgb(1.0, 1.05, 1.15));
                }
                arena.sounds(Cue::Swing, pos.tile);
                boss.perform_as(Act::Attack, 0.1);
                (bout.step, bout.clock) = (RESTS, RESTS_FOR);
            }
            RESTS if is_over => {
                bout.step = TREADS;
                bout.clock = if bout.phase > 0 { 0.6 } else { 1.4 };
            }
            RESTS => {
                // What it has thrown is still on its way in the first moment.
                let is_done = bout.clock < RESTS_FOR - 0.4;
                boss.perform_as(if is_done { Act::Reel } else { Act::Attack }, 0.1);
            }
            AIMS if is_over => (bout.step, bout.clock) = (SLIDES, SLIDES_FAR / SLIDE + 0.3),
            SLIDES => {
                boss.perform_as(Act::Rush, 0.1);
                let way = bout.aim - pos.tile;
                boss.go(&arena.ground, &mut pos, way.clamp_length_max(SLIDE * dt));
                if pos.tile.distance(bout.aim) < 0.05 || is_over {
                    // It does not stop at the edge of a hole.
                    let ahead = pos.tile + boss.facing.normalize_or(Vec2::Y) * 0.8;
                    if is_hole(&arena, ahead) {
                        pos.tile = ahead.floor() + 0.5;
                    }
                    arena.effects.jolt(5.0);
                    (bout.step, bout.clock) = (RESTS, RESTS_FOR);
                }
            }
            SINKS => {
                boss.perform_as(Act::Reel, 0.1);
                if !is_over {
                    continue;
                }
                let cell = pos.tile.floor().as_ivec2();
                let out = within_reach(cell, |other| {
                    (other - cell).abs().max_element() <= 4 && arena.ground.is_open(other, false)
                });
                // Without a way out it waits until the hole has closed.
                if let Some(out) = out.get(1) {
                    pos.tile = out.as_vec2() + 0.5;
                    shatter(&mut arena, *pos, WATER, 24);
                    (bout.step, bout.clock) = (TREADS, 1.0);
                }
            }
            _ => boss.perform(0.1),
        }
    }
}

/// Water where the floe has given way.
fn is_hole(arena: &Arena, at: Vec2) -> bool {
    let cell = at.floor().as_ivec2();
    arena.ground.ice.contains(&cell) && arena.ground.outside_blocked.contains(&cell)
}

/// One lane at first, and later one on each side of it as well. Between them is room.
fn anchors(pos: &Pos, bout: &Bout) -> impl Iterator<Item = Sweep> + use<> {
    let from = pos.tile;
    let way = (bout.aim - from).normalize_or(Vec2::Y);
    let turns: &[f32] = if bout.phase > 0 {
        &[0.0, 0.7, -0.7]
    } else {
        &[0.0]
    };
    turns.iter().map(move |turn| Sweep {
        from,
        to: from + Vec2::from_angle(*turn).rotate(way) * HURLS_FAR,
        half: 0.6,
        starts_in: HURLS_IN,
        speed: ANCHOR,
        damage: 20.0,
    })
}

fn slide(arena: &mut Arena, pos: &Pos, bout: &mut Bout, prey: Vec2) -> bool {
    let way = (prey - pos.tile).normalize_or(Vec2::Y);
    let (end, _) = run_out(&arena.ground, pos.tile, way, SLIDES_FAR, &[]);
    if end.distance(pos.tile) < 2.0 || prey.distance(pos.tile) < SLIDES_FROM {
        return false;
    }
    arena.sweep(Sweep {
        from: pos.tile,
        to: end + way * 0.4,
        half: 0.85,
        starts_in: AIMS_FOR,
        speed: SLIDE,
        damage: 24.0,
    });
    (bout.step, bout.clock, bout.aim) = (AIMS, AIMS_FOR, end);
    true
}

fn shatter(arena: &mut Arena, at: Pos, color: Color, count: usize) {
    let layer = Layer::NearSide;
    spray(&mut arena.commands, &arena.art, at, layer, color, count);
    ring(&mut arena.commands, &arena.art, at, layer, color, 2.0);
    arena.effects.jolt(6.0);
}
