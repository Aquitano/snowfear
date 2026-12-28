//! The big one of the breakwater, frozen into its own ice. It jumps at people so that a ring runs into the
//! floe, and swings its anchor or hurls it and hauls itself after it. The floe breaks under it where it has
//! come down before, and then it has to climb out. Once its ice has fallen off it slides, and the crew of
//! the barges climbs out of the water.

use bevy::{math::ops, prelude::*};

use super::{
    Bout, Reach,
    mind::{Mind, beside, call, draw_back, step_up},
    moves::{Arena, Sweep, run_out},
};
use crate::{
    InRun,
    art::creatures::Act,
    effects::{Particle, ring, speck, spray},
    ground::within_reach,
    iso::{Layer, Nudge, Pos},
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
const JUMPS: u8 = 7;
const HAULS: u8 = 8;
const SWINGS: u8 = 9;

/// Below this share of its health the ice falls off it, and it slides. It calls then, and at the second.
pub(super) const SHEDS: f32 = 0.5;
const CALLS_AGAIN: f32 = 0.2;
const WITHOUT_ICE: Color = Color::srgb(0.72, 0.95, 1.5);
/// Tiles per second and seconds between two moves, in its ice and without it.
const PACE: [f32; 2] = [2.6, 3.4];
const WAITS: [f32; 2] = [0.7, 0.4];
/// From the middle outwards, and when each of them comes down after the first sign of it.
const RINGS: [([f32; 2], f32); 2] = [([0.0, 1.7], 0.95), ([1.7, 3.6], 1.6)];
const CRACKS: f32 = 0.5;
/// Where it comes down itself, so that the second time breaks it.
const CRACKS_BELOW: f32 = 0.2;
const JUMPS_FAR: f32 = 5.5;
/// Seconds in the air, and pixels.
const FLIES_FOR: f32 = 0.6;
const FLIES_HIGH: f32 = 46.0;
const RESTS_FOR: f32 = 0.3;
/// Tiles that it still comes closer before it hurls or swings.
const STEPS_UP: f32 = 0.9;
const HURLS_IN: f32 = 0.9;
const HURLS_FAR: f32 = 10.0;
const ANCHOR: f32 = 13.0;
/// Seconds that the anchor holds before it hauls itself there, and tiles per second.
const HOLDS: f32 = 0.3;
const HAUL: f32 = 10.0;
/// The chain goes around it. Whoever is right beside it stands under it.
const SWING: (f32, Reach, f32) = (0.9, Reach::Ring(1.25, 3.3), 20.0);
const SWINGS_FROM: f32 = 3.3;
const AIMS_FOR: f32 = 0.95;
/// The warning of the second slide in a row.
const TURNS: f32 = 0.75;
/// Nobody gets out of the way of something this wide that starts on top of them.
const SLIDES_FROM: f32 = 2.5;
const SLIDE: f32 = 9.5;
const SLIDES_FAR: f32 = 10.0;
const CLIMBS_FOR: f32 = 1.8;
const ICE: Color = Color::srgb(0.75, 0.95, 1.15);
const IRON: Color = Color::srgb(1.0, 1.05, 1.15);
const WATER: Color = Color::srgb(0.5, 0.72, 0.8);

pub(super) fn fight(
    mut arena: Arena,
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
        if boss.breed != Breed::Icebound || boss.health() <= 0.0 {
            continue;
        }
        let Some(mut mind) = mind else {
            arena.commands.entity(entity).insert(Mind::default());
            continue;
        };
        let is_fighting = bout.count > 0 || boss.health_share() < 1.0;
        let prey = arena.prey(pos.tile, bout.count, is_fighting);
        let bare = usize::from(bout.phase > 0);
        // It gets over a hole in the air, and on its chain only up to the edge.
        if !matches!(bout.step, SINKS | JUMPS) && is_hole(&arena, pos.tile) {
            shatter(&mut arena, *pos, WATER, 40);
            (bout.step, bout.clock) = (SINKS, CLIMBS_FOR);
        }
        bout.clock -= dt;
        let is_over = bout.clock <= 0.0;
        match bout.step {
            TREADS => {
                let Some(prey) = prey else {
                    continue;
                };
                let wanted = [SHEDS, CALLS_AGAIN].map(|share| boss.health_share() < share);
                if wanted.get(usize::from(bout.phase)) == Some(&true) {
                    bout.phase += 1;
                    boss.tint = WITHOUT_ICE;
                    shatter(&mut arena, *pos, ICE, 60);
                    call(&mut arena, Breed::Walker, pos.tile, Some(prey), WATER);
                }
                boss.perform_as(Act::Walk, 0.1);
                let around = beside(pos.tile, prey);
                boss.go_to(&arena.ground, &mut pos, around, PACE[bare], dt);
                if !is_over {
                    continue;
                }
                let way = (prey - pos.tile).normalize_or(Vec2::Y);
                boss.facing = way;
                bout.count += 1;
                bout.aim = prey;
                mind.chain = 0;
                let slides = 3 * u32::from(bare > 0);
                let moves = match prey.distance(pos.tile) < SWINGS_FROM {
                    true => [(SWINGS, 3), (JUMPS, 2), (HURLS, 1 - bare as u32)],
                    false => [(HURLS, 3), (JUMPS, 3), (AIMS, slides)],
                };
                match mind.choose(&mut arena.run.rng, &moves) {
                    AIMS if slide(&mut arena, &pos, &mut bout, prey, AIMS_FOR) => {}
                    SWINGS => {
                        let (left, reach, damage) = SWING;
                        mind.to = arena.ground.slide(pos.tile, way * STEPS_UP, false);
                        arena.omen(mind.to, reach, left, damage);
                        arena.sounds(Cue::Roars, pos.tile);
                        (bout.step, bout.clock) = (SWINGS, left);
                    }
                    JUMPS => {
                        let far = prey.distance(pos.tile).min(JUMPS_FAR);
                        bout.aim = run_out(&arena.ground, pos.tile, way, far, &[]).0;
                        for ([near, far], left) in RINGS {
                            let reach = match near {
                                0.0 => Reach::Circle(far),
                                _ => Reach::Ring(near, far),
                            };
                            arena.omen(bout.aim, reach, left, 24.0);
                        }
                        arena.sounds(Cue::Roars, pos.tile);
                        (bout.step, bout.clock) = (JUMPS, RINGS[0].1);
                    }
                    _ => {
                        mind.to = arena.ground.slide(pos.tile, way * STEPS_UP, false);
                        for lane in anchors(&arena, mind.to, bout.aim, bare) {
                            arena.sweep(lane);
                        }
                        // The one in the middle holds, and it comes after it.
                        let haul = haul(&arena, mind.to, bout.aim, bare);
                        arena.sweep(haul);
                        (bout.step, bout.clock) = (HURLS, HURLS_IN);
                    }
                }
            }
            JUMPS => {
                if bout.clock > FLIES_FOR {
                    draw_back(&arena, &mut boss, &mut pos, dt);
                    mind.to = pos.tile;
                    continue;
                }
                boss.perform_as(Act::Leap, 0.1);
                let gone = 1.0 - (bout.clock / FLIES_FOR).max(0.0);
                pos.tile = mind.to.lerp(bout.aim, gone);
                pos.height = ops::sin(gone * std::f32::consts::PI) * FLIES_HIGH;
                if is_over {
                    pos.height = 0.0;
                    crack(&mut arena, *pos, [0.0, 1.0], CRACKS_BELOW);
                    arena.effects.jolt(6.0);
                    (bout.step, bout.clock) = (STAMPS, RINGS[1].1 - RINGS[0].1);
                }
            }
            STAMPS => {
                boss.perform_as(Act::Attack, 0.1);
                let since = RINGS[1].1 - bout.clock;
                for (reach, lands) in RINGS {
                    if since >= lands && since - dt < lands {
                        crack(&mut arena, *pos, reach, CRACKS);
                    }
                }
                if is_over {
                    (bout.step, bout.clock) = (RESTS, RESTS_FOR);
                }
            }
            HURLS if !is_over => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
            }
            HURLS => {
                for lane in anchors(&arena, mind.to, bout.aim, bare) {
                    arena.hurl(lane, IRON);
                }
                arena.sounds(Cue::Swing, pos.tile);
                let haul = haul(&arena, mind.to, bout.aim, bare);
                bout.aim = haul.to;
                let starts_in = haul.starts_in - HURLS_IN;
                chain(&mut arena, haul, starts_in);
                (bout.step, bout.clock) = (HAULS, starts_in + haul.seconds());
            }
            HAULS => {
                let way = bout.aim - pos.tile;
                if bout.clock > mind.to.distance(bout.aim) / HAUL {
                    // It leans into the chain until that holds.
                    boss.perform_as(Act::Walk, 0.1);
                    boss.slip(&arena.ground, &mut pos, way.clamp_length_max(1.1 * dt));
                    continue;
                }
                boss.perform_as(Act::Rush, 0.1);
                boss.slip(&arena.ground, &mut pos, way.clamp_length_max(HAUL * dt));
                if way.length() < 0.1 || is_over {
                    stops(&arena, &mut pos, bout.aim - mind.to);
                    arena.effects.jolt(4.0);
                    arena.sounds(Cue::HitsIron, pos.tile);
                    (bout.step, bout.clock) = (TREADS, WAITS[bare]);
                }
            }
            SWINGS if !is_over => {
                step_up(&arena, &mut boss, &mut pos, mind.to, bout.clock, dt);
            }
            SWINGS => {
                let layer = Layer::NearSide;
                ring(&mut arena.commands, &arena.art, *pos, layer, IRON, 3.3);
                arena.sounds(Cue::Swing, pos.tile);
                (bout.step, bout.clock) = (TREADS, WAITS[bare]);
            }
            RESTS if is_over => (bout.step, bout.clock) = (TREADS, WAITS[bare]),
            RESTS => boss.perform_as(Act::Reel, 0.1),
            AIMS if is_over => (bout.step, bout.clock) = (SLIDES, SLIDES_FAR / SLIDE + 0.3),
            AIMS => draw_back(&arena, &mut boss, &mut pos, dt),
            SLIDES => {
                boss.perform_as(Act::Rush, 0.1);
                let way = bout.aim - pos.tile;
                boss.slip(&arena.ground, &mut pos, way.clamp_length_max(SLIDE * dt));
                if way.length() > 0.1 && !is_over {
                    continue;
                }
                stops(&arena, &mut pos, boss.facing);
                crack(&mut arena, *pos, [0.0, 1.3], CRACKS);
                arena.effects.jolt(5.0);
                mind.chain += 1;
                let again = prey.filter(|_| mind.chain < 3 && !is_hole(&arena, pos.tile));
                if !again.is_some_and(|at| slide(&mut arena, &pos, &mut bout, at, TURNS)) {
                    (bout.step, bout.clock) = (TREADS, WAITS[bare]);
                } else {
                    boss.facing = bout.aim - pos.tile;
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
                    (bout.step, bout.clock) = (TREADS, WAITS[bare]);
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

/// It does not stop at the edge of a hole.
fn stops(arena: &Arena, pos: &mut Pos, way: Vec2) {
    let ahead = pos.tile + way.normalize_or(Vec2::Y) * 0.8;
    if is_hole(arena, ahead) {
        pos.tile = ahead.floor() + 0.5;
    }
}

fn crack(arena: &mut Arena, at: Pos, reach: [f32; 2], strain: f32) {
    let shock = Shock { reach, strain };
    arena.commands.spawn((InRun, AtStop, shock, at));
    arena.sounds(Cue::Lands, at.tile);
}

/// One lane at first, and later one on each side of it as well. Between them is room.
fn anchors(arena: &Arena, from: Vec2, aim: Vec2, bare: usize) -> Vec<Sweep> {
    let way = (aim - from).normalize_or(Vec2::Y);
    let turns: &[f32] = [&[0.0][..], &[0.0, 0.7, -0.7]][bare];
    let lanes = turns.iter().map(|turn| {
        let far = from + Vec2::from_angle(*turn).rotate(way) * HURLS_FAR;
        Sweep {
            from,
            to: arena.ground.wall_between(from, far).unwrap_or(far),
            half: 0.6,
            starts_in: HURLS_IN,
            speed: ANCHOR,
            damage: 20.0,
        }
    });
    lanes.collect()
}

/// The way that it goes after its anchor, as soon as that holds.
fn haul(arena: &Arena, from: Vec2, aim: Vec2, bare: usize) -> Sweep {
    let out = anchors(arena, from, aim, bare)[0];
    let way = out.to - from;
    let (to, _) = run_out(
        &arena.ground,
        from,
        way.normalize_or(Vec2::Y),
        way.length(),
        &[],
    );
    Sweep {
        to,
        half: 0.85,
        starts_in: HURLS_IN + out.seconds() + HOLDS,
        speed: HAUL,
        damage: 22.0,
        ..out
    }
}

/// The links lie there until it has pulled them in.
fn chain(arena: &mut Arena, haul: Sweep, starts_in: f32) {
    let way = haul.to - haul.from;
    let links = (way.length() / 0.35) as u32;
    for index in 0..links {
        let along = index as f32 / links as f32;
        arena.commands.spawn((
            speck(&arena.art, IRON, 3.0 + (index % 2) as f32 * 2.0),
            Particle {
                drift: Vec2::ZERO,
                rise: 0.0,
                gravity: 0.0,
                left: starts_in + haul.seconds() * along,
            },
            Pos::at(haul.from + way * along, 5.0),
            Layer::NearSide,
            Nudge(0.5),
        ));
    }
}

fn slide(arena: &mut Arena, pos: &Pos, bout: &mut Bout, prey: Vec2, starts_in: f32) -> bool {
    let way = (prey - pos.tile).normalize_or(Vec2::Y);
    let (end, _) = run_out(&arena.ground, pos.tile, way, SLIDES_FAR, &[]);
    if end.distance(pos.tile) < 2.0 || prey.distance(pos.tile) < SLIDES_FROM {
        return false;
    }
    arena.sweep(Sweep {
        from: pos.tile,
        to: end + way * 0.4,
        half: 0.85,
        starts_in,
        speed: SLIDE,
        damage: 24.0,
    });
    arena.sounds(Cue::Roars, pos.tile);
    (bout.step, bout.clock, bout.aim) = (AIMS, starts_in, end);
    true
}

fn shatter(arena: &mut Arena, at: Pos, color: Color, count: usize) {
    let layer = Layer::NearSide;
    spray(&mut arena.commands, &arena.art, at, layer, color, count);
    ring(&mut arena.commands, &arena.art, at, layer, color, 2.0);
    arena.effects.jolt(6.0);
}
