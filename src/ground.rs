//! Where people can walk.

use std::collections::VecDeque;

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::{
    art::models::FLOOR,
    iso::Layer,
    rival::DECK_X,
    stops::{Stop, bounds},
    train::{CAR_LENGTH, CAR_PITCH, TRAIN_WIDTH, car_start},
};

/// Where somebody can stand.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Train,
    Snow,
    /// On the open cars of the other train.
    Deck,
}

impl Side {
    pub fn floor(self) -> f32 {
        match self {
            Side::Snow => 0.0,
            Side::Train | Side::Deck => FLOOR,
        }
    }

    pub fn layer(self) -> Layer {
        match self {
            Side::Train => Layer::Train,
            Side::Snow | Side::Deck => Layer::NearSide,
        }
    }
}

/// The other train while it runs alongside. It lies at `DECK_X`, car beside car.
#[derive(Clone, Default, Debug)]
pub struct Deck {
    pub cars: usize,
    pub blocked: HashSet<IVec2>,
}

#[derive(Resource, Default)]
pub struct Ground {
    pub aboard_blocked: HashSet<IVec2>,
    pub outside_blocked: HashSet<IVec2>,
    /// Tiles of the stop with a floor and walls around them.
    pub indoors: HashSet<IVec2>,
    /// What a bullet does not get through.
    pub cover: HashSet<IVec2>,
    pub stop: Option<Stop>,
    /// Outside is the deck of the other train while there is one.
    pub deck: Option<Deck>,
    pub cars_open: usize,
}

const BODY: f32 = 0.27;

/// Whether a tile is part of a train with this many cars, counted from its first car.
fn is_floor(cell: IVec2, cars: usize, blocked: &HashSet<IVec2>) -> bool {
    if cell.x < 0 || cell.x >= TRAIN_WIDTH as i32 || cell.y < 0 || blocked.contains(&cell) {
        return false;
    }
    let along = cell.y as f32 + 0.5;
    let car = (along / CAR_PITCH) as usize;
    let in_gangway = along > car_start(car) + CAR_LENGTH;
    let in_middle = cell.x == 1 || cell.x == 2;
    if in_gangway {
        in_middle && car + 1 < cars
    } else {
        car < cars
    }
}

/// Everything somebody can walk to from a tile, the tile itself first and then the nearest.
pub fn within_reach(from: IVec2, is_open: impl Fn(IVec2) -> bool) -> Vec<IVec2> {
    let mut seen = HashSet::from([from]);
    let mut reached = vec![from];
    let mut next = 0;
    while let Some(cell) = reached.get(next).copied() {
        next += 1;
        for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
            if is_open(cell + side) && seen.insert(cell + side) {
                reached.push(cell + side);
            }
        }
    }
    reached
}

impl Ground {
    /// What being aboard or not means now.
    pub fn side(&self, aboard: bool) -> Side {
        match (aboard, &self.deck) {
            (true, _) => Side::Train,
            (false, Some(_)) => Side::Deck,
            (false, None) => Side::Snow,
        }
    }

    pub fn unblock(&mut self, cell: IVec2) {
        self.outside_blocked.remove(&cell);
        self.cover.remove(&cell);
    }

    pub fn is_open(&self, cell: IVec2, aboard: bool) -> bool {
        if aboard {
            is_floor(cell, self.cars_open, &self.aboard_blocked)
        } else if let Some(deck) = &self.deck {
            is_floor(cell - IVec2::X * DECK_X as i32, deck.cars, &deck.blocked)
        } else {
            self.stop.is_some_and(|stop| bounds(stop).contains(cell))
                && !self.outside_blocked.contains(&cell)
        }
    }

    /// Whether a wall stands between a place outside and a thing. The thing itself is no wall, and
    /// whoever is closer than a wall is thick stands on the same side.
    pub fn is_walled_off(&self, from: Vec2, to: Vec2) -> bool {
        const BEHIND_A_WALL: f32 = 1.5 + BODY - 0.05;
        let steps = (from.distance(to) / 0.2).ceil();
        self.deck.is_none()
            && from.distance(to) > BEHIND_A_WALL
            && (1..steps as u32)
                .map(|step| from.lerp(to, step as f32 / steps).floor())
                .any(|cell| cell != to.floor() && self.cover.contains(&cell.as_ivec2()))
    }

    fn fits(&self, at: Vec2, aboard: bool) -> bool {
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .iter()
            .all(|&(x, y)| self.is_open((at + Vec2::new(x, y) * BODY).floor().as_ivec2(), aboard))
    }

    /// Moves a body and lets it slide along whatever is in the way.
    pub fn slide(&self, from: Vec2, step: Vec2, aboard: bool) -> Vec2 {
        let fits = |at: Vec2| self.fits(at, aboard);
        let mut at = from;
        for step in [Vec2::X * step.x, Vec2::Y * step.y] {
            // A body that is already stuck may always move, so nothing can trap it.
            if fits(at + step) || !fits(at) {
                at += step;
            }
        }
        at
    }

    /// The next tile centre on the shortest way to `to`.
    pub fn next_step(&self, from: Vec2, to: Vec2, aboard: bool) -> Option<Vec2> {
        self.path(from, to, aboard)?.first().copied()
    }

    #[cfg(test)]
    /// The step to take towards `to`, which cuts the corners of the way there.
    pub fn way(&self, from: Vec2, to: Vec2, aboard: bool) -> Option<Vec2> {
        let is_clear = |at: Vec2| {
            let steps = (from.distance(at) / (BODY / 2.0)).ceil();
            (1..=steps as u32).all(|step| self.fits(from.lerp(at, step as f32 / steps), aboard))
        };
        if is_clear(to) {
            return Some(to - from);
        }
        let path = self.path(from, to, aboard)?;
        let seen = path.iter().take_while(|at| is_clear(**at)).last();
        seen.or(path.first()).map(|at| at - from)
    }

    /// The tile centres on the shortest way to `to`. The last tile may be blocked.
    fn path(&self, from: Vec2, to: Vec2, aboard: bool) -> Option<Vec<Vec2>> {
        let (start, goal) = (from.floor().as_ivec2(), to.floor().as_ivec2());
        if start == goal {
            return Some(vec![to]);
        }
        let mut came_from = HashMap::from([(goal, goal)]);
        let mut queue = VecDeque::from([goal]);
        while let Some(cell) = queue.pop_front() {
            for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let next = cell + side;
                if next == start {
                    let mut path = vec![cell];
                    while let Some(&cell) = path.last().filter(|cell| **cell != goal) {
                        path.push(came_from[&cell]);
                    }
                    return Some(path.iter().map(|cell| cell.as_vec2() + 0.5).collect());
                }
                if self.is_open(next, aboard) && !came_from.contains_key(&next) {
                    came_from.insert(next, cell);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}
