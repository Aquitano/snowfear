//! The big one of the ice desert. It swims under the ice, and only a crack and the shaking show where.
//! Nobody can hit it there, but it has to come out to bite, and then it lies there until it has found
//! its way back. So the fight is about where it comes out: against rock, or with a flare between its
//! teeth, it lies open for much longer.

use bevy::prelude::*;

use super::{Bout, Omen, Reach, omen};
use crate::{
    art::{Art, Look, creatures::Act},
    effects::{Effects, Say, flash, ring, spray},
    flare::BurningFlare,
    ground::Ground,
    iso::{Layer, Nudge, Pos, by_place},
    natives::burrower::{swim, tear},
    player::Player,
    run::Run,
    sound::{Cue, CueAt},
    stops::{AtStop, bounds},
    strangers::{Breed, Stranger},
};

// The steps of its `Bout`.
/// Under the ice, around whoever it wants.
const CIRCLES: u8 = 0;
/// Has been announced and is on its way up.
const RISES: u8 = 1;
/// Out of the ice, with its teeth shut on whatever was there.
const BITES: u8 = 2;
const LIES: u8 = 3;
const SINKS: u8 = 4;
/// About to break a lane of the ice from below.
const BREAKS: u8 = 5;

#[derive(Clone, Copy, PartialEq)]
enum Move {
    /// Out, and then it lies there.
    Burst,
    /// Out and in again at once.
    Snap,
    Lane,
}

/// What it does in turn, once it has lost so much. Whoever it wants changes after each round of it.
fn script(phase: u8) -> &'static [Move] {
    match phase {
        0 => &[Move::Burst],
        1 => &[Move::Lane, Move::Lane, Move::Lane, Move::Burst],
        _ => &[Move::Snap, Move::Snap, Move::Burst],
    }
}

/// The shares of its health at which it changes what it does.
pub(super) const PHASES: [f32; 2] = [0.6, 0.3];

/// Tiles between it and its prey while it circles, and tiles per second.
const KEEPS_AWAY: f32 = 4.5;
const SWIMS_AT: f32 = 6.5;
/// Seconds under the ice before a round of its moves, and between two of them.
const LURKS_FOR: f32 = 1.9;
const GOES_ON_AFTER: f32 = 0.3;
/// Seconds of warning, tiles and damage of what it does.
const BURST: (f32, f32, f32) = (0.95, 2.0, 28.0);
const SNAP: (f32, f32, f32) = (0.75, 1.7, 20.0);
const LANE: (f32, f32, f32) = (1.0, 0.8, 20.0);
const LANE_LENGTH: f32 = 12.0;
const BITES_FOR: f32 = 0.35;
const SINKS_FOR: f32 = 0.45;
/// Seconds for which it lies there, in each phase, and when something has stopped it.
const LIES_FOR: [f32; 3] = [2.6, 2.8, 4.2];
const STUNNED_FOR: f32 = 5.0;
/// A flare this close to its prey is what it goes for.
const SEES_FLARES: f32 = 7.0;
/// Tiles from where it comes out to the middle of a rock that stops it.
const RAMS: f32 = 2.0;
/// Seconds until the frost has closed a hole.
const HOLES_LAST: f32 = 9.0;
/// Tiles that the platform and the train have for themselves.
const KEEPS_OFF_THE_LINE: f32 = 7.0;

const ICE: Color = Color::srgb(0.72, 0.9, 1.0);

/// Water where a lane has been. Nobody gets over it until it freezes.
#[derive(Component)]
pub(super) struct Hole {
    cell: IVec2,
    left: f32,
}

fn cell_of(at: Vec2) -> IVec2 {
    at.floor().as_ivec2()
}

pub(super) fn fight(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    flares: Query<(Entity, &Pos), (With<BurningFlare>, Without<Stranger>)>,
    mut bosses: Query<(&mut Stranger, &mut Pos, &mut Bout)>,
    mut holes: Query<(Entity, &mut Hole)>,
) {
    let dt = time.delta_secs().min(0.05);
    let Some(stop) = ground.stop.filter(|_| dt > 0.0 && run.is_docked()) else {
        return;
    };
    for (entity, mut hole) in &mut holes {
        hole.left -= dt;
        if hole.left <= 0.0 {
            ground.unblock(hole.cell);
            commands.entity(entity).despawn();
        }
    }
    let mut people: Vec<_> = players
        .iter()
        .filter(|(player, _)| !player.aboard && player.leap.is_none())
        .filter(|(player, _)| (run.person(player.who)).is_some_and(|it| it.fallen.is_none()))
        .map(|(player, at)| (player.who, at.tile))
        .collect();
    people.sort_by_key(|(who, _)| *who);
    let edge = bounds(stop).as_rect().inflate(-1.0);
    let edge = Rect::new(KEEPS_OFF_THE_LINE, edge.min.y, edge.max.x, edge.max.y);
    let inside = |at: Vec2| at.clamp(edge.min, edge.max);
    for (mut maw, mut at, mut bout) in &mut bosses {
        if maw.breed != Breed::Maw || maw.health() <= 0.0 {
            continue;
        }
        let moves = script(bout.phase);
        let index = bout.count as usize % moves.len();
        let round = bout.count as usize / moves.len() + usize::from(bout.phase);
        let near = Layer::NearSide;
        match bout.step {
            CIRCLES => {
                if !maw.is_under() {
                    maw.dive();
                    bout.clock = LURKS_FOR;
                }
                maw.perform_as(Act::Idle, 1.0);
                let Some((_, prey)) = people.get(round % people.len().max(1)).copied() else {
                    continue;
                };
                bout.clock -= dt;
                let out = (at.tile - prey).normalize_or(Vec2::X);
                let around = Vec2::from_angle(0.7).rotate(out) * KEEPS_AWAY;
                let goes = (inside(prey + around) - at.tile).clamp_length_max(SWIMS_AT * dt);
                maw.facing = goes.normalize_or(maw.facing);
                let goes = at.tile + goes;
                swim(&mut commands, &art, &mut at, goes, (1.5, 0.7));
                if bout.clock > 0.0 {
                    continue;
                }
                cues.write(Cue::IceCracks.at(at.tile));
                if moves[index] == Move::Lane {
                    let (left, half, damage) = LANE;
                    let along = (prey - at.tile).normalize_or(Vec2::X) * LANE_LENGTH;
                    // Whoever has a rock between them and it is safe.
                    let end = at.tile + along;
                    let end = ground.wall_between(at.tile, end).unwrap_or(end);
                    let along = end - at.tile;
                    let reach = Reach::Lane { along, half };
                    let blow = Omen {
                        reach,
                        left,
                        damage,
                        push: 5.0,
                    };
                    omen(&mut commands, &art, at.tile, blow);
                    maw.facing = along.normalize_or(maw.facing);
                    (bout.step, bout.clock, bout.aim) = (BREAKS, left, end);
                    continue;
                }
                let (left, far, damage) = match moves[index] {
                    Move::Snap => SNAP,
                    _ => BURST,
                };
                let bait = flares
                    .iter()
                    .map(|(_, flare)| *flare)
                    .filter(|flare| flare.tile.distance(prey) < SEES_FLARES)
                    .min_by(|a, b| {
                        let away = |flare: &Pos| flare.tile.distance(prey);
                        away(a).total_cmp(&away(b)).then(by_place(a, b))
                    });
                bout.aim = inside(bait.map_or(prey, |flare| flare.tile));
                let blow = Omen {
                    reach: Reach::Circle(far),
                    left,
                    damage,
                    push: 9.0,
                };
                omen(&mut commands, &art, bout.aim, blow);
                (bout.step, bout.clock) = (RISES, left);
            }
            RISES => {
                maw.perform_as(Act::Idle, 1.0);
                bout.clock -= dt;
                // It is there a little before it comes out, and shakes the ground.
                let goes = (bout.aim - at.tile).clamp_length_max(2.0 * SWIMS_AT * dt);
                maw.facing = goes.normalize_or(maw.facing);
                let goes = at.tile + goes;
                swim(&mut commands, &art, &mut at, goes, (1.5, 0.7));
                if bout.clock > 0.0 {
                    continue;
                }
                at.tile = bout.aim;
                maw.come_up();
                if let Some((_, prey)) = people.get(round % people.len().max(1)) {
                    maw.facing = (*prey - at.tile).normalize_or(maw.facing);
                }
                tear(&mut commands, &art, at.tile, 3.2, STUNNED_FOR);
                spray(&mut commands, &art, *at, near, ICE, 60);
                ring(&mut commands, &art, *at, near, ICE, BURST.1 * 1.3);
                effects.jolt(8.0);
                cues.write(Cue::IceBreaks.at(at.tile));
                cues.write(Cue::Roars.at(at.tile));
                (bout.step, bout.clock) = (BITES, BITES_FOR);
            }
            BITES => {
                maw.perform_as(Act::Attack, 1.0);
                bout.clock -= dt;
                if bout.clock > 0.0 {
                    continue;
                }
                let mut eaten = false;
                for (flare, there) in &flares {
                    if there.tile.distance(at.tile) < BURST.1 {
                        commands.entity(flare).despawn();
                        eaten = true;
                    }
                }
                let is_met = |rock: &IVec2| (rock.as_vec2() + 0.5).distance(at.tile) < RAMS;
                let is_rammed = ground.cover.iter().any(is_met);
                let lies_for = match moves[index] {
                    _ if eaten || is_rammed => STUNNED_FOR,
                    Move::Snap => 0.0,
                    _ => LIES_FOR[usize::from(bout.phase)],
                };
                if eaten || is_rammed {
                    say.write(Say::new(match eaten {
                        true => "It has bitten the flare. It chokes on it.",
                        false => "It has hit the rock. It lies there dazed.",
                    }));
                    effects.jolt(6.0);
                    flash(
                        &mut commands,
                        *at,
                        Vec3::new(0.6, 0.85, 1.0),
                        120.0,
                        2.4,
                        0.3,
                    );
                    cues.write(Cue::HitsIron.at(at.tile));
                }
                (bout.step, bout.clock) = (LIES, lies_for);
            }
            LIES => {
                maw.perform_as(Act::Reel, 1.0);
                bout.clock -= dt;
                if bout.clock <= 0.0 {
                    (bout.step, bout.clock) = (SINKS, SINKS_FOR);
                }
            }
            SINKS => {
                maw.perform_as(Act::Leap, 1.0);
                bout.clock -= dt;
                if bout.clock <= 0.0 {
                    spray(&mut commands, &art, *at, near, ICE, 30);
                    maw.dive();
                    next(&mut bout, maw.health_share());
                }
            }
            _ => {
                maw.perform_as(Act::Idle, 1.0);
                bout.clock -= dt;
                if bout.clock > 0.0 {
                    continue;
                }
                let along = bout.aim - at.tile;
                let is_near = |cell: IVec2| {
                    let middle = cell.as_vec2() + 0.5;
                    (players.iter()).any(|(_, player)| player.tile.distance(middle) < 1.3)
                };
                // Every other tile only, so that a lane is never a wall.
                for step in 1..=(along.length() / 2.0) as i32 {
                    let place = at.tile + along.normalize_or_zero() * step as f32 * 2.0;
                    let cell = cell_of(place);
                    tear(&mut commands, &art, place, 1.8, HOLES_LAST);
                    let there = Pos::at(cell.as_vec2() + 0.5, 0.0);
                    spray(&mut commands, &art, there, near, ICE, 12);
                    let is_free = ground.is_open(cell, false) && !ground.indoors.contains(&cell);
                    if !is_free || is_near(cell) || !edge.contains(there.tile) {
                        continue;
                    }
                    ground.outside_blocked.insert(cell);
                    commands.spawn((
                        crate::InRun,
                        AtStop,
                        Hole {
                            cell,
                            left: HOLES_LAST,
                        },
                        there,
                        Layer::Ground,
                        Nudge(32.3),
                        art.sprite(Look::IceHole),
                    ));
                }
                effects.jolt(5.0);
                cues.write(Cue::IceBreaks.at(at.tile));
                at.tile = inside(bout.aim);
                next(&mut bout, maw.health_share());
            }
        }
    }
}

/// The next move, or the first of others once it has lost enough.
fn next(bout: &mut Bout, health: f32) {
    let phase = PHASES.iter().filter(|share| health < **share).count() as u8;
    if phase > bout.phase {
        (bout.phase, bout.count) = (phase, 0);
    } else {
        bout.count += 1;
    }
    let is_new = (bout.count as usize).is_multiple_of(script(bout.phase).len());
    bout.step = CIRCLES;
    bout.clock = if is_new { LURKS_FOR } else { GOES_ON_AFTER };
}
