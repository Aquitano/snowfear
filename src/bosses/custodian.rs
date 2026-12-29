//! The refuelling machine that guards the core, and the end of the game. It hunts through the whole hall
//! and hardly ever stands still. What opens it is the crew's doing: it rams whatever they stand in front
//! of, or comes down on a rod of its own that sticks in the floor, and hangs there for a moment.
//!
//! First it goes on foot. When the first plates are gone it takes the crane over the hall and drops onto
//! somebody's shadow. In the end the vessel itself gives way, see `hall`. It chooses its moves by where
//! everybody stands, and never the same twice in a row.

pub mod hall;

use std::f32::consts::TAU;

use bevy::{platform::collections::HashSet, prelude::*};

use super::{
    Bout, Omen, Reach,
    foundry::free_way,
    moves::Arena,
    signals::{self, Signal},
};
use crate::{
    art::{creatures::Act, custodian::Frame},
    effects::{chunks, flash, ring, spray},
    ground::{Ground, within_reach},
    iso::{Layer, Pos},
    sound::Cue,
    station::{in_the_hall, is_in_the_hall},
    stops::AtStop,
    strangers::{Breed, Stranger},
};
use hall::{Hole, HotRod, Sticks, Vessel};

/// The shares of its health at which it takes the crane, and at which the vessel gives way.
pub(super) const PHASES: [f32; 2] = [0.66, 0.32];

/// In the middle of the hall, where it has touched down.
const LANDS_AT: Vec2 = Vec2::new(51.5, 15.5);

// What `Bout::step` says.
const WAKES: u8 = 0;
const STALKS: u8 = 1;
const CLAWS: u8 = 2;
const STOMPS: u8 = 3;
const AIMS: u8 = 4;
const SHOOTS: u8 = 5;
const THROWS: u8 = 6;
const LOWERS: u8 = 7;
const RAMS: u8 = 8;
const OPEN: u8 = 9;
const RISES: u8 = 10;
const HANGS: u8 = 11;
const FALLS: u8 = 12;
const BREAKS: u8 = 13;
const RESTS: u8 = 14;

/// Tiles per second on foot, by phase, and seconds between two moves.
const WALKS: [f32; 3] = [2.9, 3.2, 3.6];
const WAITS: [f32; 3] = [1.0, 0.8, 0.55];
/// How far from somebody it circles.
const CIRCLES_AT: f32 = 4.2;

/// Seconds of warning, tiles and damage. It still follows until the last moment of the warning.
const CLAW: (f32, f32, f32) = (0.62, 1.65, 20.0);
const CLAW_HOLDS: f32 = 0.3;
const CLAWS_FROM: f32 = 2.7;
const CLAW_AHEAD: f32 = 1.6;
const RAIL: (f32, f32, f32) = (1.1, 13.0, 16.0);
const RAIL_HOLDS: f32 = 0.5;
const FAN: f32 = 0.42;
const ROD: (f32, f32, f32) = (0.95, 1.25, 14.0);
const RODS_EVERY: f32 = 0.38;
/// More of them than this would leave no way through the hall.
const MOST_RODS: usize = 6;
const RAM: (f32, f32) = (0.95, 1.05);
const RAM_HOLDS: f32 = 0.5;
const RAMS_AT: f32 = 15.0;
const RAMS_PAST: f32 = 6.0;
const DROP: (f32, f32, f32) = (0.62, 2.2, 24.0);
const DROPS_IN: f32 = 0.16;
/// How high it hangs, in pixels, how fast it travels there, and for how long.
const HIGH: f32 = 52.0;
const TRAVELS: f32 = 5.4;
const HANGS_FOR: f32 = 1.7;
/// Seconds that it stands open, by the number of coolant pumps that run, and what a hit does then.
const OPEN_FOR: [f32; 3] = [2.2, 3.0, 3.8];
const WHILE_OPEN: f32 = 1.65;
/// What its own rods do to it.
const ROD_HURTS: f32 = 12.0;
const BREAKS_FOR: f32 = 1.25;
/// Seconds until something climbs out of the pools: the first time, and from then on.
const FIRST_CALL: f32 = 14.0;
const CALLS: f32 = 16.0;

/// Strikes that stop at steel. Steam is blocked by the vessel, exchangers and
/// doors, including one that a second player shut after the warning appeared.
#[derive(Component)]
pub struct Pressure;

/// What it has to remember besides its `Bout`.
#[derive(Component)]
pub struct Crane {
    /// Its last move, which it does not do again at once.
    last: u8,
    /// Which way round it circles, 1 or -1.
    side: f32,
    /// What it has announced and still moves along with it.
    marks: Vec<Entity>,
    /// How often the move comes once more.
    again: u32,
    /// What follows after a rest.
    then: u8,
    /// Whether the way that it rams ends at something solid.
    crashes: bool,
    calls_in: f32,
    /// Where it has room, and how many tiles were blocked when that was found out.
    wide: Ground,
    known: usize,
}

/// One of its marks.
#[derive(Component)]
pub struct Marked;

/// How it stands, as `walks` says how its legs go, and how much of it is broken.
pub fn rig(bout: &Bout, walks: Frame) -> (Frame, u8) {
    let beat = match walks {
        Frame::Step(beat) => beat,
        _ => 0,
    };
    let frame = match bout.step {
        CLAWS | THROWS => Frame::Rods(beat),
        SHOOTS | LOWERS | RAMS | RESTS => Frame::Brace,
        STOMPS | BREAKS => Frame::Pressure,
        OPEN => Frame::Vent,
        RISES | HANGS | FALLS => Frame::Folded,
        _ => walks,
    };
    (frame, bout.phase.min(2))
}

/// Whether the crane over the hall has it, and whether the vessel has given way.
pub fn hangs(bout: &Bout) -> bool {
    matches!(bout.step, RISES | HANGS | FALLS)
}

pub fn melts(bout: &Bout) -> bool {
    bout.phase == 2
}

#[cfg(test)]
pub fn is_open(bout: &Bout) -> bool {
    bout.step == OPEN
}

/// Whether it runs somebody over right now.
pub fn rams(bout: &Bout) -> bool {
    bout.step == RAMS
}

/// The same ground for somebody three tiles wide, so that it never walks through a tank, and without the
/// corners into which it could not follow anybody.
fn wide_ground(ground: &Ground) -> Ground {
    let around = (-1..=1).flat_map(|y| (-1..=1).map(move |x| IVec2::new(x, y)));
    let blocked = ground.outside_blocked.iter();
    let mut wide = Ground {
        outside_blocked: blocked
            .flat_map(|cell| around.clone().map(move |away| *cell + away))
            .collect(),
        stop: ground.stop,
        ..default()
    };
    let from = in_the_hall(LANDS_AT).floor().as_ivec2();
    let reached: Vec<_> = within_reach(from, |cell| wide.is_open(cell, false));
    let reached: HashSet<IVec2> = reached.into_iter().collect();
    let hall = (-26..=26).flat_map(|y| (-26..=26).map(move |x| from + IVec2::new(x, y)));
    let corners = hall.filter(|cell| !reached.contains(cell));
    wide.outside_blocked.extend(corners);
    wide
}

/// The nearest place in which it has room.
fn room_near(wide: &Ground, at: Vec2, may: impl Fn(Vec2) -> bool) -> Vec2 {
    let is_open = |at: Vec2| may(at) && wide.is_open(at.floor().as_ivec2(), false);
    if is_open(at) {
        return at;
    }
    let around = (-7..=7).flat_map(|y| (-7..=7).map(move |x| Vec2::new(x as f32, y as f32)));
    around
        .map(|away| at.floor() + away + 0.5)
        .filter(|place| is_open(*place))
        .min_by(|a, b| at.distance(*a).total_cmp(&at.distance(*b)))
        .unwrap_or(at)
}

/// How far it gets when it runs straight on, and whether something solid ends it.
fn run_up(ground: &Ground, from: Vec2, way: Vec2, far: f32) -> (f32, bool) {
    const STEP: f32 = 0.2;
    let shoulders = [-0.8, 0.0, 0.8].map(|aside| way + way.perp() * aside);
    let mut gone = 0.0;
    while gone < far {
        let next = from + way * (gone + STEP);
        let is_free = |edge: &Vec2| ground.is_open((next + *edge).floor().as_ivec2(), false);
        if !shoulders.iter().all(is_free) {
            return (gone, true);
        }
        gone += STEP;
    }
    (far, false)
}

/// Everything one step of the fight needs.
struct Turn<'a, 'w, 's> {
    arena: &'a mut Arena<'w, 's>,
    crane: &'a mut Crane,
    /// Whoever stands outside, by their seats.
    people: &'a [(usize, Vec2)],
    phase: usize,
    dt: f32,
}

impl Turn<'_, '_, '_> {
    fn mark(&mut self, at: Vec2, hit: Omen, signal: Signal) -> Entity {
        let mark = signals::mark(&mut self.arena.commands, &self.arena.art, at, hit, signal);
        self.arena.commands.entity(mark).insert(Marked);
        if matches!(hit.reach, Reach::Lane { .. } | Reach::Ring(..)) {
            self.arena.commands.entity(mark).insert(Pressure);
        }
        self.crane.marks.push(mark);
        mark
    }

    fn sounds(&mut self, cue: Cue, at: Vec2) {
        self.arena.sounds(cue, at);
    }

    /// One step on foot, around everything that stands there.
    fn walk(&mut self, boss: &mut Stranger, at: &mut Pos, to: Vec2, speed: f32) {
        let (ground, wide) = (&self.arena.ground, &self.crane.wide);
        let cell = at.tile.floor().as_ivec2();
        let has_room = wide.is_open(cell, false);
        let beside = room_near(wide, to, |_| true);
        let is_as_close = !has_room || at.tile.distance(beside) < 0.7;
        if !ground.is_open(cell, false) {
            // It has torn down what stands there.
            at.tile += (beside - at.tile).clamp_length_max(speed * self.dt);
        } else if is_as_close && at.tile.distance(to) > CLAWS_FROM {
            // Into a corner after somebody who hides there.
            boss.go_to(ground, at, to, speed, self.dt);
        } else if has_room && wide.is_open(beside.floor().as_ivec2(), false) {
            boss.go_to(wide, at, beside, speed, self.dt);
        } else if has_room {
            // Behind a shut door, which it breaks.
            boss.go_to(ground, at, to, speed, self.dt);
        } else {
            let room = room_near(wide, at.tile, |_| true);
            boss.go_to(ground, at, room, speed, self.dt);
        }
    }

    /// The nearest place in the hall on which it can come down.
    fn landing(&self, at: Vec2) -> Vec2 {
        room_near(&self.crane.wide, at, is_in_the_hall)
    }

    /// Goes round somebody, or after them when they are far away or behind something.
    fn stalk(&mut self, boss: &mut Stranger, at: &mut Pos, prey: Vec2, pace: f32) {
        let speed = WALKS[self.phase] * pace;
        let away = at.tile - prey;
        let sees = self.arena.ground.is_clear(at.tile, prey);
        let goal = if !sees || away.length() > CIRCLES_AT + 3.0 {
            prey
        } else {
            // On round the same side as long as there is room, and back where something stands.
            let side = self.crane.side;
            let ways = [(side, 1.0), (side, 0.65), (-side, 1.0), (-side, 0.65)];
            let ways = ways.map(|(side, share)| {
                let turn = Vec2::from_angle(0.75 * side);
                let way = turn.rotate(away.normalize_or(Vec2::X));
                (side, prey + way * CIRCLES_AT * share)
            });
            let wide = &self.crane.wide;
            let is_open = |at: Vec2| wide.is_open(at.floor().as_ivec2(), false);
            let free = ways.into_iter().find(|(_, to)| is_open(*to));
            let (side, to) = free.unwrap_or((side, prey));
            self.crane.side = side;
            to
        };
        self.walk(boss, at, goal, speed);
        if sees {
            boss.facing = -away.normalize_or(Vec2::NEG_Y);
        }
        boss.perform_as(Act::Walk, 0.1);
    }

    /// The ways of its shot: one, and three with room between them later.
    fn lanes(&self, from: Vec2, prey: Vec2) -> Vec<Vec2> {
        let way = (prey - from).normalize_or(Vec2::Y);
        let turns: &[f32] = match self.phase {
            0 => &[0.0],
            _ => &[0.0, -FAN, FAN],
        };
        turns
            .iter()
            .map(|turn| Vec2::from_angle(*turn).rotate(way))
            .map(|way| way * free_way(&self.arena.ground, from, way, RAIL.1))
            .collect()
    }

    /// The next move, by where everybody stands.
    fn choose(&mut self, at: Vec2, prey: Vec2, rods: usize) -> Option<u8> {
        let far = at.distance(prey);
        let sees = self.arena.ground.is_clear(at, prey);
        let is_near = |reach: f32| {
            let mut people = self.people.iter();
            people.any(|(_, it)| it.distance(at) < reach)
        };
        let way = (prey - at).normalize_or(Vec2::Y);
        let (run, crashes) = run_up(&self.arena.ground, at, way, far + RAMS_PAST);
        let is_inside = is_in_the_hall(at) && is_in_the_hall(prey);
        let moves = [
            (CLAWS, 6, is_near(CLAWS_FROM + 0.4)),
            (STOMPS, 3, is_near(3.6) && self.phase < 2),
            (AIMS, 3, sees && far > 3.0 && far < RAIL.1),
            (THROWS, 3, far > 2.5 && rods < MOST_RODS / 2),
            // What stands behind them invites it.
            (
                LOWERS,
                if crashes { 8 } else { 2 },
                sees && far > 2.5 && run > 3.0,
            ),
            (RISES, 5, self.phase == 1 && is_inside),
        ];
        let open = moves
            .iter()
            .filter(|(step, _, may)| *may && *step != self.crane.last);
        let all: u32 = open.clone().map(|(_, weight, _)| weight).sum();
        if all == 0 {
            return None;
        }
        let mut lot = self.arena.run.rng.u32(..all);
        for (step, weight, _) in open {
            if lot < *weight {
                return Some(*step);
            }
            lot -= weight;
        }
        None
    }

    /// Begins a move. Returns the step and its seconds.
    fn begin(&mut self, step: u8, boss: &mut Stranger, at: &Pos, bout: &mut Bout) -> (u8, f32) {
        let prey = bout.aim;
        self.crane.marks.clear();
        self.crane.last = step;
        self.crane.then = STALKS;
        let hit = |reach: Reach, left: f32, damage: f32| Omen {
            reach,
            left,
            damage,
            push: 8.0,
        };
        let sees = self.arena.ground.is_clear(at.tile, prey);
        if sees {
            boss.facing = (prey - at.tile).normalize_or(boss.facing);
        }
        match step {
            CLAWS => {
                let (warns, far, damage) = CLAW;
                let warns = warns - 0.06 * self.phase as f32;
                let place = at.tile + boss.facing * CLAW_AHEAD;
                self.mark(
                    place,
                    hit(Reach::Circle(far), warns, damage),
                    Signal::Hammer,
                );
                self.sounds(Cue::Winch, at.tile);
                (CLAWS, warns)
            }
            STOMPS => {
                self.mark(at.tile, hit(Reach::Ring(1.6, 3.8), 0.8, 15.0), Signal::Wave);
                self.mark(
                    at.tile,
                    hit(Reach::Ring(4.2, 6.6), 1.25, 13.0),
                    Signal::Wave,
                );
                self.sounds(Cue::BoilerWarns, at.tile);
                (STOMPS, 1.25)
            }
            AIMS => {
                for along in self.lanes(at.tile, prey) {
                    let half = if self.phase == 0 { 0.8 } else { 0.5 };
                    let reach = Reach::Lane { along, half };
                    self.mark(at.tile, hit(reach, RAIL.0, RAIL.2), Signal::Rail);
                }
                self.sounds(Cue::Loads, at.tile);
                (AIMS, RAIL.0 - RAIL_HOLDS)
            }
            THROWS => {
                self.crane.again = 2 + self.phase as u32 + self.people.len() as u32 / 2;
                self.sounds(Cue::ValveOpens, at.tile);
                (THROWS, RODS_EVERY)
            }
            LOWERS => {
                let (warns, half) = RAM;
                let warns = warns - 0.08 * self.phase as f32;
                let along = boss.facing;
                let reach = Reach::Lane { along, half };
                self.mark(at.tile, hit(reach, warns, 0.0), Signal::Dive);
                self.sounds(Cue::Roars, at.tile);
                (LOWERS, warns)
            }
            _ => {
                self.sounds(Cue::Winch, at.tile);
                (RISES, 0.7)
            }
        }
    }

    /// It has run into something, or come down on one of its rods.
    fn opens(&mut self, boss: &mut Stranger, at: &Pos) -> (u8, f32) {
        let pumps = self.arena.run.station.cooling();
        let place = Pos::at(at.tile + boss.facing * 0.8, 20.0);
        let (commands, art) = (&mut self.arena.commands, &self.arena.art);
        let sparks = Color::srgb(2.6, 1.3, 0.4);
        spray(commands, art, place, Layer::NearSide, sparks, 34);
        chunks(
            commands,
            art,
            place,
            Layer::NearSide,
            Color::srgb(0.5, 0.52, 0.5),
            10,
        );
        let blue = Vec3::new(0.22, 0.75, 1.0);
        flash(commands, Pos::at(at.tile, 40.0), blue, 118.0, 2.4, 0.5);
        // The water of each pump that runs comes down on it.
        for side in [1.0, -1.0].into_iter().take(pumps) {
            let beside = Pos::at(at.tile + boss.facing.perp() * side, 62.0);
            let water = Color::srgb(0.4, 1.4, 2.0);
            spray(commands, art, beside, Layer::NearSide, water, 22);
        }
        self.arena.effects.jolt(9.0);
        self.arena.effects.freeze(5);
        self.sounds(Cue::Boom, at.tile);
        self.sounds(Cue::BoilerVents, at.tile);
        (OPEN, OPEN_FOR[pumps])
    }
}

/// The big one of the plant decides.
pub(super) fn fight(
    mut arena: Arena,
    mut bosses: Query<(
        Entity,
        &mut Stranger,
        &mut Pos,
        &mut Bout,
        Option<&mut Crane>,
    )>,
    mut others: Query<(&mut Stranger, &Pos), Without<Bout>>,
    mut marks: Query<
        (&mut Omen, &mut Pos),
        (
            With<Marked>,
            Without<Stranger>,
            Without<HotRod>,
            Without<crate::player::Player>,
        ),
    >,
    mut rods: Query<(&mut HotRod, &Pos), Without<Stranger>>,
) {
    let Some((entity, mut boss, mut at, mut bout, crane)) = bosses
        .iter_mut()
        .find(|(_, it, ..)| it.breed == Breed::Custodian && it.can_be_hurt())
    else {
        return;
    };
    let dt = arena.dt();
    if dt == 0.0 || !arena.run.is_docked() {
        return;
    }
    boss.perform_as(Act::Idle, 0.1);
    let Some(mut crane) = crane else {
        arena.sounds(Cue::FrameRattles, at.tile);
        arena.commands.entity(entity).insert(Crane {
            last: WAKES,
            side: 1.0,
            marks: Vec::new(),
            again: 0,
            then: STALKS,
            crashes: false,
            calls_in: FIRST_CALL,
            wide: default(),
            known: 0,
        });
        // Time to drop the case and take the weapon back in hand.
        (bout.step, bout.clock) = (STALKS, 2.0);
        return;
    };
    let people = arena.people();
    if people.is_empty() {
        // It waits for whoever has gone aboard, on its feet.
        for mark in crane.marks.drain(..) {
            arena.commands.entity(mark).try_despawn();
        }
        at.height = 0.0;
        (bout.step, bout.clock) = (STALKS, 1.0);
        return;
    }
    if crane.known != arena.ground.outside_blocked.len() {
        crane.known = arena.ground.outside_blocked.len();
        crane.wide = wide_ground(&arena.ground);
    }
    let phase = usize::from(bout.phase.min(2));
    let mut turn = Turn {
        arena: &mut arena,
        crane: &mut crane,
        people: &people,
        phase,
        dt,
    };
    // Someone else each time, so that nobody has it to themselves.
    let (_, prey) = people[bout.count as usize % people.len()];

    // A phase ends where it breaks, however hard the last hit was.
    let share = boss.health_share();
    let breaks = PHASES.get(phase).copied().filter(|at| share <= *at);
    if let Some(left) = breaks {
        let whole = boss.health() / share.max(0.01);
        boss.set_health(whole * left);
        break_a_part(&mut turn, &at, &mut marks);
        bout.phase += 1;
        (bout.step, bout.clock) = (BREAKS, BREAKS_FOR);
        bout.aim = turn.landing(at.tile);
        return;
    }
    call(&mut turn, prey, &others);

    bout.clock -= dt;
    let is_over = bout.clock <= 0.0;
    boss.set_boss_resistance(match bout.step {
        OPEN => WHILE_OPEN,
        BREAKS => 0.35,
        _ => 1.0,
    });
    let mut next = None;
    match bout.step {
        STALKS => {
            turn.stalk(&mut boss, &mut at, prey, 1.0);
            // Whoever comes up close does not get to wait.
            let is_hugged = people.iter().any(|(_, it)| it.distance(at.tile) < 2.2);
            let is_hugged = is_hugged && bout.clock < WAITS[phase] - 0.35;
            if is_over || is_hugged {
                let count = rods.iter().count();
                bout.aim = prey;
                next = Some(match turn.choose(at.tile, prey, count) {
                    Some(step) => turn.begin(step, &mut boss, &at, &mut bout),
                    None => (STALKS, 0.3),
                });
            }
        }
        CLAWS => {
            boss.perform_as(Act::Wind, 0.1);
            if bout.clock > CLAW_HOLDS {
                let away = prey - at.tile;
                // Not over them, or they would see nothing but its legs.
                if away.length() > 2.1 {
                    let step = WALKS[phase] * 0.8;
                    turn.walk(&mut boss, &mut at, prey, step);
                }
                boss.facing = away.normalize_or(boss.facing);
                for mark in &turn.crane.marks {
                    if let Ok((_, mut place)) = marks.get_mut(*mark) {
                        place.tile = at.tile + boss.facing * CLAW_AHEAD;
                    }
                }
            }
            if is_over {
                turn.arena.effects.jolt(5.0);
                turn.sounds(Cue::HitsIron, at.tile);
                next = Some((RESTS, 0.4));
            }
        }
        STOMPS => {
            boss.perform_as(Act::Wind, 0.1);
            if is_over {
                next = Some((STALKS, WAITS[phase]));
            }
        }
        AIMS => {
            turn.stalk(&mut boss, &mut at, prey, 0.8);
            boss.perform_as(Act::Wind, 0.1);
            let lanes = turn.lanes(at.tile, prey);
            for (mark, way) in turn.crane.marks.iter().zip(lanes) {
                if let Ok((mut omen, mut place)) = marks.get_mut(*mark)
                    && let Reach::Lane { along, .. } = &mut omen.reach
                {
                    (*along, place.tile) = (way, at.tile);
                }
            }
            if is_over {
                boss.facing = (prey - at.tile).normalize_or(boss.facing);
                turn.sounds(Cue::WheelTurns, at.tile);
                next = Some((SHOOTS, RAIL_HOLDS));
            }
        }
        SHOOTS => {
            boss.perform_as(Act::Wind, 0.1);
            if is_over {
                turn.arena.effects.jolt(4.0);
                turn.sounds(Cue::Boom, at.tile);
                next = Some((RESTS, 0.3));
            }
        }
        THROWS => {
            turn.stalk(&mut boss, &mut at, prey, 0.8);
            boss.perform_as(Act::Wind, 0.1);
            if is_over {
                turn.crane.again = turn.crane.again.saturating_sub(1);
                let whom = (bout.count + turn.crane.again) as usize % people.len();
                let mut place = people[whom].1;
                // The first one is for where they stand, the others for where they go.
                if turn.crane.marks.len() >= people.len() {
                    let way = Vec2::from_angle(turn.arena.run.rng.f32() * TAU);
                    place += way * 2.6;
                }
                let is_free = turn.arena.ground.is_open(place.floor().as_ivec2(), false);
                if is_free {
                    let (left, far, damage) = ROD;
                    let blow = Omen {
                        reach: Reach::Circle(far),
                        left,
                        damage,
                        push: 5.0,
                    };
                    let rod = turn.mark(place, blow, Signal::Plunger);
                    turn.arena.commands.entity(rod).insert(Sticks);
                    turn.sounds(Cue::Swing, at.tile);
                }
                next = Some(match turn.crane.again {
                    0 => (STALKS, WAITS[phase]),
                    _ => (THROWS, RODS_EVERY),
                });
            }
        }
        LOWERS => {
            boss.perform_as(Act::Wind, 0.1);
            if bout.clock > RAM_HOLDS {
                boss.facing = (prey - at.tile).normalize_or(boss.facing);
                let far = prey.distance(at.tile) + RAMS_PAST;
                let (goes, crashes) = run_up(&turn.arena.ground, at.tile, boss.facing, far);
                (bout.aim, turn.crane.crashes) = (boss.facing * goes, crashes);
                for mark in &turn.crane.marks {
                    if let Ok((mut omen, _)) = marks.get_mut(*mark)
                        && let Reach::Lane { along, .. } = &mut omen.reach
                    {
                        // Up to where its arms reach.
                        *along = boss.facing * (goes + 1.45);
                    }
                }
            }
            if is_over {
                turn.sounds(Cue::Dashes, at.tile);
                next = Some((RAMS, bout.aim.length() / RAMS_AT));
            }
        }
        RAMS => {
            boss.perform_as(Act::Rush, 0.1);
            let step = boss.facing * RAMS_AT * dt.min(bout.clock + dt);
            at.tile = turn.arena.ground.slide(at.tile, step, false);
            let back = Pos::at(at.tile - boss.facing, 2.0);
            let sparks = Color::srgb(2.6, 1.1, 0.3);
            spray(
                &mut turn.arena.commands,
                &turn.arena.art,
                back,
                Layer::NearSide,
                sparks,
                3,
            );
            for (mut other, there) in &mut others {
                if other.can_be_hurt() && !other.aboard && there.tile.distance(at.tile) < 1.5 {
                    let aside = (there.tile - at.tile).normalize_or(boss.facing);
                    other.hurt(60.0, aside * 9.0, false, None);
                }
            }
            for (mut rod, there) in &mut rods {
                if rod.holds > 0.0 && there.tile.distance(at.tile) < 1.3 {
                    rod.holds = 0.0;
                    boss.hurt(ROD_HURTS, Vec2::ZERO, false, None);
                }
            }
            if is_over && turn.crane.crashes {
                next = Some(turn.opens(&mut boss, &at));
            } else if is_over {
                turn.sounds(Cue::ScrapesGlass, at.tile);
                next = Some((RESTS, 0.4));
            }
        }
        RISES => {
            at.height = HIGH * (1.0 - (bout.clock / 0.7).clamp(0.0, 1.0));
            if is_over {
                let (_, far, damage) = DROP;
                let blow = Omen {
                    reach: Reach::Circle(far),
                    left: DROP.0,
                    damage,
                    push: 10.0,
                };
                turn.crane.marks.clear();
                turn.mark(at.tile, blow, Signal::Hammer);
                next = Some((HANGS, HANGS_FOR + DROP.0));
            }
        }
        HANGS => {
            let follows = bout.clock > DROP.0;
            if follows {
                // The crane does not reach out of the hall.
                let to = if is_in_the_hall(prey) { prey } else { at.tile };
                bout.aim = turn.landing(to);
            }
            let way = bout.aim - at.tile;
            at.tile += way.clamp_length_max(TRAVELS * dt);
            boss.facing = way.normalize_or(boss.facing);
            let mark = turn.crane.marks.first();
            if let Some((mut omen, mut place)) = mark.and_then(|it| marks.get_mut(*it).ok()) {
                place.tile = at.tile;
                if follows {
                    omen.left = DROP.0;
                }
            }
            // Where it stops, it stays.
            if follows && bout.clock - dt <= DROP.0 {
                bout.aim = turn.landing(at.tile);
                turn.sounds(Cue::Uncoupled, at.tile);
            }
            if bout.clock <= DROPS_IN {
                next = Some((FALLS, bout.clock));
            }
        }
        FALLS => {
            at.height = HIGH * (bout.clock / DROPS_IN).clamp(0.0, 1.0);
            if is_over {
                at.height = 0.0;
                next = Some(lands(&mut turn, &mut boss, &at, &mut rods));
            }
        }
        BREAKS => {
            // Out of the crane as well.
            at.height = (at.height - 260.0 * dt).max(0.0);
            let way = bout.aim - at.tile;
            at.tile += way.clamp_length_max(6.0 * dt);
            if is_over {
                turn.crane.again = 2;
                turn.crane.calls_in = turn.crane.calls_in.min(2.0);
                next = Some(match phase {
                    1 if is_in_the_hall(at.tile) => {
                        bout.aim = prey;
                        turn.begin(RISES, &mut boss, &at, &mut bout)
                    }
                    _ => (STALKS, 0.4),
                });
            }
        }
        OPEN => {
            boss.perform_as(Act::Reel, 0.1);
            if is_over {
                next = Some((STALKS, WAITS[phase] * 0.5));
            }
        }
        _ => {
            if is_over {
                next = Some(match turn.crane.then {
                    RISES => {
                        bout.aim = prey;
                        turn.begin(RISES, &mut boss, &at, &mut bout)
                    }
                    _ => (STALKS, WAITS[phase]),
                });
            }
        }
    }
    if let Some((step, clock)) = next {
        if step == STALKS && bout.step != STALKS {
            bout.count += 1;
        }
        (bout.step, bout.clock) = (step, clock);
    }
}

/// It comes down out of the crane.
fn lands(
    turn: &mut Turn,
    boss: &mut Stranger,
    at: &Pos,
    rods: &mut Query<(&mut HotRod, &Pos), Without<Stranger>>,
) -> (u8, f32) {
    turn.arena.effects.jolt(8.0);
    turn.sounds(Cue::Lands, at.tile);
    turn.sounds(Cue::HitsIron, at.tile);
    let mut hits_a_rod = false;
    for (mut rod, there) in rods {
        if rod.holds > 0.0 && there.tile.distance(at.tile) < 1.9 {
            rod.holds = 0.0;
            hits_a_rod = true;
        }
    }
    if hits_a_rod {
        boss.hurt(ROD_HURTS, Vec2::ZERO, false, None);
        return turn.opens(boss, at);
    }
    let wave = Omen {
        reach: Reach::Ring(DROP.1, 4.4),
        left: 0.55,
        damage: 12.0,
        push: 5.0,
    };
    turn.mark(at.tile, wave, Signal::Wave);
    turn.crane.again = turn.crane.again.saturating_sub(1);
    turn.crane.then = match turn.crane.again {
        0 => STALKS,
        _ => RISES,
    };
    (RESTS, 0.55)
}

/// It loses a part of itself, and whatever it was about to do is off.
fn break_a_part(
    turn: &mut Turn,
    at: &Pos,
    marks: &mut Query<
        (&mut Omen, &mut Pos),
        (
            With<Marked>,
            Without<Stranger>,
            Without<HotRod>,
            Without<crate::player::Player>,
        ),
    >,
) {
    for mark in turn.crane.marks.drain(..) {
        if marks.contains(mark) {
            turn.arena.commands.entity(mark).despawn();
        }
    }
    let (commands, art) = (&mut turn.arena.commands, &turn.arena.art);
    let place = Pos::at(at.tile, at.height + 34.0);
    let near = Layer::NearSide;
    chunks(
        commands,
        art,
        place,
        near,
        Color::srgb(0.75, 0.72, 0.66),
        26,
    );
    spray(commands, art, place, near, Color::srgb(2.8, 1.2, 0.3), 40);
    ring(commands, art, *at, near, Color::srgb(0.8, 0.5, 0.35), 3.4);
    flash(commands, place, Vec3::new(1.0, 0.5, 0.2), 210.0, 3.0, 0.6);
    turn.arena.effects.jolt(11.0);
    turn.arena.effects.freeze(12);
    turn.crane.last = BREAKS;
    turn.sounds(Cue::BoilerBursts, at.tile);
    if turn.phase == 0 {
        turn.sounds(Cue::FrameRattles, at.tile);
    } else {
        turn.sounds(Cue::PowerDies, at.tile);
        turn.sounds(Cue::Alarm, at.tile);
        let vessel = (crate::InRun, AtStop, Vessel::default());
        turn.arena.commands.spawn(vessel);
    }
}

/// Something small and fast climbs out of one of the pools, where somebody can see it.
fn call(turn: &mut Turn, prey: Vec2, others: &Query<(&mut Stranger, &Pos), Without<Bout>>) {
    turn.crane.calls_in -= turn.dt;
    if turn.crane.calls_in > 0.0 {
        return;
    }
    let awake = others
        .iter()
        .filter(|(it, _)| it.breed == Breed::Crawler && it.is_hunting())
        .count();
    let people = turn.people;
    let ground = &turn.arena.ground;
    let place = hall::holes()
        .into_iter()
        .filter(|at| people.iter().all(|(_, it)| it.distance(*at) > 3.5))
        .filter(|at| prey.distance(*at) < 13.0 && ground.is_clear(prey, *at))
        .min_by(|a, b| prey.distance(*a).total_cmp(&prey.distance(*b)));
    let Some(place) = place.filter(|_| awake < 2) else {
        turn.crane.calls_in = 1.0;
        return;
    };
    turn.crane.calls_in = CALLS;
    let count = 1 + people.len() as u32;
    let hole = (crate::InRun, AtStop, Hole::new(count), Pos::at(place, 0.0));
    turn.arena.commands.spawn(hole);
    turn.sounds(Cue::ValveOpens, place);
}
