//! What several of the big ones have in common besides their moves: they choose the next one by lot, get
//! into place for it, and call others.

use bevy::prelude::*;

use super::moves::Arena;
use crate::{
    InRun,
    art::creatures::Act,
    dice::Dice,
    effects::{Particle, ring, speck, spray},
    ground::within_reach,
    iso::{Layer, Pos},
    sound::Cue,
    stops::AtStop,
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
};

/// The last moment before a blow, in which it stands and raises itself.
const RAISES: f32 = 0.25;
/// Seconds in which one sees where somebody comes up.
const COMES_IN: f32 = 1.3;
/// Tiles from the one who calls, and from whom it fights.
const COMES_WITHIN: f32 = 6.0;
const KEEPS_OFF: f32 = 3.0;

/// What it remembers besides its `Bout`.
#[derive(Component, Default)]
pub(super) struct Mind {
    last: u8,
    /// How often it has done the same without a pause.
    pub chain: u32,
    /// A second place that its move needs.
    pub to: Vec2,
    /// Where it last left something on the ground.
    pub trail: Vec2,
}

impl Mind {
    /// One of these moves, each as likely as its weight, and never the last one again.
    pub fn choose(&mut self, rng: &mut fastrand::Rng, moves: &[(u8, u32)]) -> u8 {
        let others = || moves.iter().filter(|(it, _)| *it != self.last);
        let mut lot = rng.u32(0..others().map(|it| it.1).sum::<u32>().max(1));
        let found = others().find(|(_, weight)| {
            let is_it = lot < *weight;
            lot = lot.saturating_sub(*weight);
            is_it
        });
        self.last = found.map_or(self.last, |it| it.0);
        self.last
    }
}

/// Where it goes to get at somebody: around them once it is there, and never into them.
pub(super) fn beside(from: Vec2, prey: Vec2) -> Vec2 {
    let out = (from - prey).normalize_or(Vec2::X);
    prey + Vec2::from_angle(0.8).rotate(out) * 1.8
}

/// Walks to where its blow has been announced, and raises itself in the last moment.
pub(super) fn step_up(
    arena: &Arena,
    boss: &mut Stranger,
    pos: &mut Pos,
    to: Vec2,
    left: f32,
    dt: f32,
) {
    if left > RAISES && pos.tile.distance(to) > 0.05 {
        // It takes all the time that there is.
        let pace = pos.tile.distance(to) / (left - RAISES).max(dt);
        boss.perform_as(Act::Walk, 0.1);
        boss.go_to(&arena.ground, pos, to, pace.min(3.5), dt);
    } else {
        boss.perform_as(Act::Wind, 0.1);
    }
}

/// Draws back before it runs, like a bull.
pub(super) fn draw_back(arena: &Arena, boss: &mut Stranger, pos: &mut Pos, dt: f32) {
    boss.perform_as(Act::Wind, 0.1);
    let back = -boss.facing.normalize_or_zero() * 0.9 * dt;
    boss.slip(&arena.ground, pos, back);
}

/// Somebody who has been called, and has not come up yet.
#[derive(Component)]
pub(super) struct Called {
    breed: Breed,
    left: f32,
    color: Color,
}

/// Two come to help it, and three when many fight it. The ground shows where.
pub(super) fn call(arena: &mut Arena, breed: Breed, from: Vec2, prey: Option<Vec2>, color: Color) {
    let cell = from.floor().as_ivec2();
    let places = within_reach(cell, |it| {
        (it - cell).as_vec2().length() < COMES_WITHIN && arena.ground.is_open(it, false)
    });
    let mut places: Vec<Vec2> = places.iter().map(|it| it.as_vec2() + 0.5).collect();
    places.retain(|at| {
        let is_off = |from: Vec2| from.distance(*at) > KEEPS_OFF;
        is_off(from)
            && prey.is_none_or(is_off)
            && !arena.ground.indoors.contains(&at.floor().as_ivec2())
    });
    arena.sounds(Cue::Roars, from);
    for _ in 0..=arena.run.players().div_ceil(2) {
        if places.is_empty() {
            return;
        }
        let at = places.swap_remove(arena.run.rng.index(places.len()));
        places.retain(|other| other.distance(at) > 2.0);
        for index in 0..14 {
            let around = Vec2::from_angle(index as f32 * 2.4) * (0.2 + index as f32 * 0.035);
            arena.commands.spawn((
                speck(&arena.art, color, 3.0 + (index % 3) as f32),
                Particle {
                    drift: Vec2::ZERO,
                    rise: 6.0 + (index % 4) as f32 * 5.0,
                    gravity: 0.0,
                    left: COMES_IN,
                },
                Pos::at(at + around, 1.0),
                Layer::NearSide,
            ));
        }
        let called = Called {
            breed,
            left: COMES_IN,
            color,
        };
        arena
            .commands
            .spawn((InRun, AtStop, called, Pos::at(at, 0.0)));
    }
}

/// Those who have been called come up.
pub(super) fn arrive(mut arena: Arena, mut called: Query<(Entity, &mut Called, &Pos)>) {
    let dt = arena.dt();
    let mut due = Vec::new();
    for (entity, mut it, at) in &mut called {
        it.left -= dt;
        if it.left <= 0.0 {
            arena.commands.entity(entity).despawn();
            due.push((it.breed, it.color, *at));
        }
    }
    due.sort_by(|a, b| crate::iso::by_place(&a.2, &b.2));
    for (breed, color, at) in due {
        let layer = Layer::NearSide;
        spray(&mut arena.commands, &arena.art, at, layer, color, 24);
        ring(&mut arena.commands, &arena.art, at, layer, color, 1.2);
        let other = new_stranger(breed, false).hunt_at_once();
        spawn_stranger(&mut arena.commands, &arena.art, at.tile, 0.0, other).insert(AtStop);
    }
}
