//! The big one of the ice desert. It swims under the ice, and only a crack and the shaking show where.
//! Nobody can hit it there, but it has to come out to bite. It bursts out where somebody stands, breaks a
//! lane of the ice, ploughs through it after them with its neck out, and leaps from hole to hole.
//!
//! It cannot tell rock from ice. Whoever leads it into one, or gives it a flare to bite, gets it to lie open
//! for much longer. What it has lost makes it glow, and calls its small ones.

use bevy::{math::ops, prelude::*};

use super::{
    Bout, Omen, Reach,
    change::{call, draw, surround},
    omen,
};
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

/// Its neck out of the ice, after somebody.
const PLOUGHS: u8 = 6;
/// Through the air to the next hole.
const LEAPS: u8 = 7;

// What it does, by lot.
const BURSTS: u8 = 1;
const LANES: u8 = 2;
const FOLLOWS: u8 = 3;
const JUMPS: u8 = 4;

/// How often it does that in a row, by phase.
fn times(kind: u8, phase: usize) -> u8 {
    match kind {
        BURSTS => [1, 1, 3][phase],
        LANES => [1, 2, 3][phase],
        JUMPS => [1, 2, 3][phase],
        _ => 1,
    }
}

/// What it keeps in mind besides its `Bout`.
#[derive(Component, Default)]
pub(super) struct Hunt {
    kind: u8,
    /// How often it still does the same.
    more: u8,
    /// Where it has left the ice, and which way it ploughs through it.
    from: Vec2,
    way: Vec2,
    /// Seconds until the next mark before it.
    marks_in: f32,
}

/// The shares of its health at which it changes what it does.
pub(super) const PHASES: [f32; 2] = [0.6, 0.3];

/// Tiles between it and its prey while it circles, and tiles per second.
const KEEPS_AWAY: f32 = 4.5;
const SWIMS_AT: f32 = 6.5;
/// Seconds under the ice before a round of its moves, and between two of them.
/// How fast it goes round the place where it is about to come out, in radians per second.
const ROUNDS: f32 = 9.0;
const LURKS_FOR: [f32; 3] = [1.3, 1.0, 0.8];
const GOES_ON_AFTER: f32 = 0.3;
/// Seconds of warning, tiles and damage of what it does.
const BURST: (f32, f32, f32) = (0.95, 2.0, 28.0);
const SNAP: (f32, f32, f32) = (0.75, 1.7, 20.0);
const LANE: (f32, f32, f32) = (1.0, 0.8, 20.0);
const LANE_LENGTH: f32 = 12.0;
const BITES_FOR: f32 = 0.35;
const SINKS_FOR: f32 = 0.3;
/// Seconds for which it lies there after a bite, and when something has stopped it.
const LIES_FOR: f32 = 0.8;
const STUNNED_FOR: f32 = 3.3;
/// Tiles per second while it ploughs, how fast it turns, and for how long. One walks a little slower, but
/// turns at once.
const PLOUGHS_AT: [f32; 3] = [3.6, 3.9, 4.3];
const TURNS: f32 = 1.5;
const PLOUGHS_FOR: f32 = 4.0;
/// Seconds between its marks, of warning, tiles and damage.
const MARKS_EVERY: f32 = 0.36;
const PLOUGH: (f32, f32, f32) = (0.7, 1.25, 20.0);
/// Seconds in the air, how high in pixels, and what it comes down with.
const FLIES_FOR: f32 = 0.9;
const HIGHEST: f32 = 30.0;
const LANDS: (f32, f32, f32) = (0.7, 1.9, 24.0);
/// A flare this close to its prey is what it goes for.
const SEES_FLARES: f32 = 7.0;
/// Tiles from where it comes out to the middle of a rock that stops it.
const RAMS: f32 = 1.7;
/// Seconds until the frost has closed a hole.
const HOLES_LAST: f32 = 9.0;
/// Tiles that the platform and the train have for themselves.
const KEEPS_OFF_THE_LINE: f32 = 7.0;

const ICE: Color = Color::srgb(0.72, 0.9, 1.0);
const GLOWS: Vec3 = Vec3::new(0.3, 0.75, 1.0);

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
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<CueAt>,
    players: Query<(&Player, &Pos), Without<Stranger>>,
    flares: Query<(Entity, &Pos), (With<BurningFlare>, Without<Stranger>)>,
    mut bosses: Query<(
        Entity,
        &mut Stranger,
        &mut Pos,
        &mut Bout,
        Option<&mut Hunt>,
    )>,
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
    let blow = |(left, far, damage): (f32, f32, f32)| Omen {
        reach: Reach::Circle(far),
        left,
        damage,
        push: 9.0,
    };
    for (entity, mut maw, mut at, mut bout, hunt) in &mut bosses {
        if maw.breed != Breed::Maw || maw.health() <= 0.0 {
            continue;
        }
        let Some(mut hunt) = hunt else {
            commands.entity(entity).insert(Hunt::default());
            continue;
        };
        let near = Layer::NearSide;
        let phase = usize::from(bout.phase);
        let prey = people.get(bout.count as usize % people.len().max(1));
        let prey = prey.map(|(_, prey)| *prey);
        let bait = prey.and_then(|prey| {
            let away = |flare: &Pos| flare.tile.distance(prey);
            flares
                .iter()
                .map(|(_, flare)| *flare)
                .filter(|flare| away(flare) < SEES_FLARES)
                .min_by(|a, b| away(a).total_cmp(&away(b)).then(by_place(a, b)))
        });
        bout.clock -= dt;
        let is_due = bout.clock <= 0.0;
        // What stands this close to a place on its way.
        let is_rock = |at: Vec2, far: f32| {
            let mut rocks = ground.cover.iter();
            rocks.any(|rock| (rock.as_vec2() + 0.5).distance(at) < far)
        };
        match bout.step {
            CIRCLES => {
                if !maw.is_under() {
                    maw.dive();
                    at.height = 0.0;
                    bout.clock = LURKS_FOR[phase];
                }
                maw.perform_as(Act::Idle, 1.0);
                let Some(prey) = prey else {
                    bout.clock = LURKS_FOR[phase];
                    continue;
                };
                let out = (at.tile - prey).normalize_or(Vec2::X);
                let around = Vec2::from_angle(0.7).rotate(out) * KEEPS_AWAY;
                let goes = (inside(prey + around) - at.tile).clamp_length_max(SWIMS_AT * dt);
                maw.facing = goes.normalize_or(maw.facing);
                let goes = at.tile + goes;
                swim(&mut commands, &art, &mut at, goes, (1.5, 0.7));
                if !is_due {
                    continue;
                }
                if hunt.more == 0 {
                    let is_free = !is_rock(at.tile, RAMS);
                    let moves = [
                        (BURSTS, true),
                        (LANES, true),
                        (FOLLOWS, is_free),
                        (JUMPS, is_free),
                    ];
                    // The first time one sees what it is. And no flare lets it think of anything else.
                    let is_plain = bait.is_some() || !bout.has_begun();
                    let kind = draw(&mut run, &moves, hunt.kind).filter(|_| !is_plain);
                    hunt.kind = kind.unwrap_or(BURSTS);
                    hunt.more = times(hunt.kind, phase);
                }
                hunt.more -= 1;
                cues.write(Cue::IceCracks.at(at.tile));
                match hunt.kind {
                    LANES => {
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
                        hunt.from = at.tile;
                        (bout.step, bout.clock, bout.aim) = (BREAKS, left, end);
                    }
                    BURSTS => {
                        let mark = if phase == 2 { SNAP } else { BURST };
                        bout.aim = inside(bait.map_or(prey, |flare| flare.tile));
                        omen(&mut commands, &art, bout.aim, blow(mark));
                        (bout.step, bout.clock) = (RISES, mark.0);
                    }
                    _ => {
                        // It comes out where it is, some steps away from them.
                        bout.aim = at.tile;
                        omen(&mut commands, &art, at.tile, blow(LANDS));
                        (bout.step, bout.clock) = (RISES, LANDS.0);
                    }
                }
            }
            RISES => {
                maw.perform_as(Act::Idle, 1.0);
                // It is there a little before it comes out, and goes round the place.
                let turn = Vec2::from_angle(bout.clock * ROUNDS) * bout.clock.min(0.8);
                let goes = (bout.aim + turn - at.tile).clamp_length_max(2.0 * SWIMS_AT * dt);
                maw.facing = goes.normalize_or(maw.facing);
                let goes = at.tile + goes;
                swim(&mut commands, &art, &mut at, goes, (1.5, 0.7));
                if !is_due {
                    continue;
                }
                at.tile = bout.aim;
                maw.come_up();
                let way = prey.map_or(maw.facing, |prey| prey - at.tile);
                maw.facing = way.normalize_or(maw.facing);
                breaks_out(&mut commands, &art, *at);
                effects.jolt(8.0);
                cues.write(Cue::IceBreaks.at(at.tile));
                cues.write(Cue::Roars.at(at.tile));
                (hunt.from, hunt.way, hunt.marks_in) = (at.tile, maw.facing, 0.0);
                (bout.step, bout.clock) = match hunt.kind {
                    FOLLOWS => (PLOUGHS, PLOUGHS_FOR),
                    JUMPS => {
                        bout.aim = inside(prey.unwrap_or(at.tile + maw.facing * 4.0));
                        let landing = (FLIES_FOR, LANDS.1, LANDS.2);
                        omen(&mut commands, &art, bout.aim, blow(landing));
                        (LEAPS, FLIES_FOR)
                    }
                    _ => (BITES, BITES_FOR),
                };
            }
            PLOUGHS => {
                maw.perform_as(Act::Attack, 1.0);
                let goal = bait.map(|flare| flare.tile).or(prey);
                let wanted = goal.map_or(hunt.way, |goal| goal - at.tile);
                let turn = hunt.way.angle_to(wanted).clamp(-TURNS * dt, TURNS * dt);
                hunt.way = Vec2::from_angle(turn)
                    .rotate(hunt.way)
                    .normalize_or(Vec2::X);
                maw.facing = hunt.way;
                let speed = maw.walk_speed(PLOUGHS_AT[phase]);
                let goes = inside(at.tile + hunt.way * speed * dt);
                swim(&mut commands, &art, &mut at, goes, (2.2, 0.6));
                hunt.marks_in -= dt;
                if hunt.marks_in <= 0.0 && bout.clock > PLOUGH.0 * 0.5 {
                    hunt.marks_in = MARKS_EVERY;
                    let there = inside(at.tile + hunt.way * speed * PLOUGH.0);
                    omen(&mut commands, &art, there, blow(PLOUGH));
                    spray(&mut commands, &art, *at, near, ICE, 14);
                    cues.write(Cue::IceCracks.at(at.tile));
                }
                let is_far = at.tile.distance(hunt.from) > RAMS;
                let has_met = is_far && is_rock(at.tile + hunt.way * 0.6, RAMS * 0.6);
                let has_flare = bait.is_some_and(|it| it.tile.distance(at.tile) < 1.0);
                if is_due || has_met || has_flare {
                    (bout.step, bout.clock) = (BITES, 0.0);
                }
            }
            LEAPS => {
                maw.perform_as(Act::Attack, 1.0);
                let share = (1.0 - bout.clock / FLIES_FOR).min(1.0);
                at.tile = hunt.from.lerp(bout.aim, share);
                at.height = ops::sin(share * std::f32::consts::PI) * HIGHEST;
                if is_due {
                    at.height = 0.0;
                    breaks_out(&mut commands, &art, *at);
                    effects.jolt(8.0);
                    cues.write(Cue::IceBreaks.at(at.tile));
                    (bout.step, bout.clock) = (BITES, 0.0);
                }
            }
            BITES => {
                maw.perform_as(Act::Attack, 1.0);
                if !is_due {
                    continue;
                }
                let mut eaten = false;
                for (flare, there) in &flares {
                    if there.tile.distance(at.tile) < BURST.1 {
                        commands.entity(flare).despawn();
                        eaten = true;
                    }
                }
                let is_rammed = is_rock(at.tile, RAMS);
                let lies_for = match hunt.kind {
                    _ if eaten || is_rammed => STUNNED_FOR,
                    _ if hunt.more > 0 => 0.0,
                    _ => LIES_FOR,
                };
                if eaten || is_rammed {
                    hunt.more = 0;
                    say.write(Say::new(match eaten {
                        true => "It bit the flare. It is choking.",
                        false => "It hit the rock. It is dazed.",
                    }));
                    effects.jolt(6.0);
                    let light = Vec3::new(0.6, 0.85, 1.0);
                    flash(&mut commands, *at, light, 120.0, 2.4, 0.3);
                    cues.write(Cue::HitsIron.at(at.tile));
                }
                (bout.step, bout.clock) = (LIES, lies_for);
            }
            LIES => {
                maw.perform_as(Act::Reel, 1.0);
                if is_due {
                    (bout.step, bout.clock) = (SINKS, SINKS_FOR);
                }
            }
            SINKS => {
                maw.perform_as(Act::Leap, 1.0);
                if is_due {
                    spray(&mut commands, &art, *at, near, ICE, 30);
                    maw.dive();
                    is_over(&mut bout, hunt.more);
                }
            }
            _ => {
                maw.perform_as(Act::Idle, 1.0);
                // One sees it run along the lane before the ice breaks.
                let share = (1.0 - bout.clock / LANE.0).clamp(0.0, 1.0);
                let goes = inside(hunt.from.lerp(bout.aim, share));
                swim(&mut commands, &art, &mut at, goes, (1.5, 1.2));
                if !is_due {
                    continue;
                }
                break_lane(
                    &mut commands,
                    &art,
                    &mut ground,
                    &players,
                    (hunt.from, bout.aim),
                    edge,
                );
                effects.jolt(5.0);
                cues.write(Cue::IceBreaks.at(at.tile));
                at.tile = inside(bout.aim);
                is_over(&mut bout, hunt.more);
            }
        }
        // It has gone under, and comes back as another one.
        let health = maw.health_share();
        let phase = PHASES.iter().filter(|share| health < **share).count() as u8;
        if phase > bout.phase && bout.step == CIRCLES && maw.is_under() {
            (bout.phase, hunt.more) = (phase, 0);
            effects.jolt(8.0);
            cues.write(Cue::Roars.at(at.tile));
            let far = if phase == 1 { 1.5 } else { 2.1 };
            let lights = (7, far, 16.0 + 14.0 * f32::from(phase));
            surround(&mut commands, &art, (entity, *at), GLOWS, lights);
            if let Some(prey) = prey {
                let who = (Breed::Burrower, prey);
                call(&mut commands, &art, &ground, &mut run, who);
            }
        }
    }
}

/// Under the ice again. The next move is for the next one of them.
fn is_over(bout: &mut Bout, more: u8) {
    bout.count += 1;
    bout.step = CIRCLES;
    bout.clock = match more {
        0 => LURKS_FOR[usize::from(bout.phase)],
        _ => GOES_ON_AFTER,
    };
}

fn breaks_out(commands: &mut Commands, art: &Art, at: Pos) {
    let near = Layer::NearSide;
    tear(commands, art, at.tile, 3.2, STUNNED_FOR);
    spray(commands, art, at, near, ICE, 60);
    ring(commands, art, at, near, ICE, BURST.1 * 1.3);
}

/// Holes along a lane, every other tile only, so that it is never a wall.
fn break_lane(
    commands: &mut Commands,
    art: &Art,
    ground: &mut Ground,
    players: &Query<(&Player, &Pos), Without<Stranger>>,
    (from, to): (Vec2, Vec2),
    edge: Rect,
) {
    let along = to - from;
    let is_near = |cell: IVec2| {
        let middle = cell.as_vec2() + 0.5;
        (players.iter()).any(|(_, player)| player.tile.distance(middle) < 1.3)
    };
    for step in 1..=(along.length() / 2.0) as i32 {
        let place = from + along.normalize_or_zero() * step as f32 * 2.0;
        let cell = cell_of(place);
        tear(commands, art, place, 1.8, HOLES_LAST);
        let there = Pos::at(cell.as_vec2() + 0.5, 0.0);
        spray(commands, art, there, Layer::NearSide, ICE, 12);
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
}
