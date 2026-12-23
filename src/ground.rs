//! Where people can walk.

use std::collections::VecDeque;

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use crate::{
    stops::{Stop, bounds},
    train::{CAR_LENGTH, CAR_PITCH, TRAIN_WIDTH, car_start},
};

#[derive(Resource, Default)]
pub struct Ground {
    pub aboard_blocked: HashSet<IVec2>,
    pub outside_blocked: HashSet<IVec2>,
    /// Tiles of the stop with a floor and walls around them.
    pub indoors: HashSet<IVec2>,
    pub stop: Option<Stop>,
    pub cars_open: usize,
}

const BODY: f32 = 0.27;

impl Ground {
    pub fn is_open(&self, cell: IVec2, aboard: bool) -> bool {
        if aboard {
            self.is_open_aboard(cell)
        } else {
            self.stop.is_some_and(|stop| bounds(stop).contains(cell))
                && !self.outside_blocked.contains(&cell)
        }
    }

    fn is_open_aboard(&self, cell: IVec2) -> bool {
        if cell.x < 0
            || cell.x >= TRAIN_WIDTH as i32
            || cell.y < 0
            || self.aboard_blocked.contains(&cell)
        {
            return false;
        }
        let along = cell.y as f32 + 0.5;
        let car = (along / CAR_PITCH) as usize;
        let in_gangway = along > car_start(car) + CAR_LENGTH;
        let in_middle = cell.x == 1 || cell.x == 2;
        if in_gangway {
            in_middle && car + 1 < self.cars_open
        } else {
            car < self.cars_open
        }
    }

    /// Moves a body and lets it slide along whatever is in the way.
    pub fn slide(&self, from: Vec2, step: Vec2, aboard: bool) -> Vec2 {
        let fits = |at: Vec2| {
            [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
                .iter()
                .all(|&(x, y)| {
                    self.is_open((at + Vec2::new(x, y) * BODY).floor().as_ivec2(), aboard)
                })
        };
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
        let (start, goal) = (from.floor().as_ivec2(), to.floor().as_ivec2());
        if start == goal {
            return Some(to);
        }
        let mut came_from = HashMap::from([(goal, goal)]);
        let mut queue = VecDeque::from([goal]);
        while let Some(cell) = queue.pop_front() {
            for side in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let next = cell + side;
                if next == start {
                    return Some(cell.as_vec2() + 0.5);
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
