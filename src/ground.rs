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
    stops::{PLATFORM, Stop, bounds},
    train::{
        CAR_LENGTH, CAR_PITCH, CARS, DOOR_HALF, DOOR_Y, ENGINE_LENGTH, TRAIN_WIDTH, car_at,
        car_start, doorstep, nearest_door,
    },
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

/// A stranger can force a door the crew shut behind them. A door that
/// hasn't been opened yet is a wall until its seal has been released.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Latch {
    Sealed,
    Shut,
}

#[derive(Resource, Default)]
pub struct Ground {
    pub aboard_blocked: HashSet<IVec2>,
    pub outside_blocked: HashSet<IVec2>,
    /// What really stands on a blocked tile outside, where that is less than all of it.
    pub slim: HashMap<IVec2, Vec<Rect>>,
    /// Tiles of the stop with a floor and walls around them.
    pub indoors: HashSet<IVec2>,
    /// Tiles that only bear somebody who carries little.
    pub ice: HashSet<IVec2>,
    /// The walls and trucks of the stop.
    pub cover: HashSet<IVec2>,
    /// All three tiles of a closed door share one state on the survey and in pathfinding.
    pub doors: HashMap<IVec2, Latch>,
    pub stop: Option<Stop>,
    /// Outside is the deck of the other train while there is one.
    pub deck: Option<Deck>,
    /// The side doors stand open.
    pub is_door_open: bool,
}

const BODY: f32 = 0.27;
/// The doors between the cars, across the train, and the side door along it.
const GANGWAY: [f32; 2] = [1.0, 3.0];
const SIDE_DOOR: [f32; 2] = [DOOR_Y - DOOR_HALF, DOOR_Y + DOOR_HALF];
/// Half of what the long side of a car is thick.
const SIDE: f32 = 0.05;

/// The share of the way after which a straight line meets a box, if it does.
fn meets(from: Vec2, to: Vec2, block: Rect) -> Option<f32> {
    // A line grazing a corner must hit the same wall in either direction. Keep the extra
    // precision through both subtractions and divisions, until the hit has been decided.
    let from = from.as_dvec2();
    let way = to.as_dvec2() - from;
    let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
    for axis in 0..2 {
        let low = f64::from(block.min[axis]) - from[axis];
        let high = f64::from(block.max[axis]) - from[axis];
        if way[axis] == 0.0 {
            if low > 0.0 || high < 0.0 {
                return None;
            }
            continue;
        }
        let (a, b) = (low / way[axis], high / way[axis]);
        enters = enters.max(a.min(b));
        leaves = leaves.min(a.max(b));
    }
    (enters <= leaves).then_some(enters as f32)
}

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
        self.slim.remove(&cell);
        self.cover.remove(&cell);
    }

    /// Two separate floors meet at the side of the train. Cross when the leading foot touches
    /// the sill, keeping the line of travel wherever there is room on both sides. A crate or
    /// something the crew built can narrow the opening. The last half tile is kept free.
    pub fn through_door(&self, at: Vec2, aboard: bool, step: Vec2) -> Option<Vec2> {
        let out = if aboard { 1.0 } else { -1.0 };
        let door = nearest_door(at.y);
        let across = (door.x - at.x) * out;
        if self.stop.is_none()
            || self.deck.is_some()
            || !self.is_door_open
            || across < 0.0
            || across > BODY + step.x * out
            || step.x * out <= 0.0
        {
            return None;
        }
        let along = at.y + step.y - door.y;
        let clear = DOOR_HALF - BODY - 0.01;
        // A shoulder can brush a post. Sliding along the outside is still just walking.
        if along.abs() > clear + 0.24 || (along.abs() > clear && along * step.y > 0.0) {
            return None;
        }
        let side = Vec2::X * (BODY + 0.01) * out;
        let y = along.clamp(-clear, clear);
        for line in [y, y.max(BODY + 0.01)] {
            let sill = door + Vec2::Y * line;
            let to = sill + side;
            if (line - along).abs() <= 0.42
                && self.fits(to, !aboard)
                && self.can_walk_to(at, sill - side, aboard)
            {
                return Some(to);
            }
        }
        None
    }

    /// A deliberate press lands further clear of the sill. Check that nobody can board
    /// through furniture, including when pointing at the door from the side.
    pub fn door_landing(&self, at: Vec2, aboard: bool) -> Option<Vec2> {
        let door = nearest_door(at.y);
        let out = if aboard { 1.0 } else { -1.0 };
        let entry = door + Vec2::new(-out * 0.35, 0.5);
        let to = door + Vec2::new(if aboard { 0.7 } else { -0.6 }, 0.5);
        (self.is_door_open
            && self.deck.is_none()
            && self.fits(to, !aboard)
            && self.can_walk_to(at, entry, aboard))
        .then_some(to)
    }

    pub fn is_open(&self, cell: IVec2, aboard: bool) -> bool {
        if aboard {
            is_floor(cell, CARS, &self.aboard_blocked)
        } else if let Some(deck) = &self.deck {
            is_floor(cell - IVec2::X * DECK_X as i32, deck.cars, &deck.blocked)
        } else {
            self.stop
                .is_some_and(|stop| PLATFORM.contains(cell) || bounds(stop).contains(cell))
                && !self.outside_blocked.contains(&cell)
        }
    }

    /// Everything of both trains that stops a shot. The other one has no walls behind its engine.
    pub(crate) fn hull(&self) -> impl Iterator<Item = Rect> {
        let block = |x: [f32; 2], y: [f32; 2]| Rect::new(x[0], y[0], x[1], y[1]);
        let end = car_start(CARS);
        let near = [TRAIN_WIDTH - SIDE, TRAIN_WIDTH + SIDE];
        let whole = [0.0, TRAIN_WIDTH + SIDE];
        let engine = |x: f32| block([x, x + TRAIN_WIDTH + SIDE], [-ENGINE_LENGTH, 0.0]);
        let cars = (0..CARS).flat_map(move |car| {
            let (from, to) = (car_start(car), car_start(car) + CAR_LENGTH);
            // Nothing goes through where the side is open.
            let open = match () {
                () if self.is_open_side(car) => [from, to],
                () if self.is_door_open => SIDE_DOOR.map(|y| from + y),
                () => [to, to],
            };
            // The bellows are as thick as the way through them is long. No door of the train is shut, also
            // where a car is still under the ice, but nothing comes after the last one.
            let gap = match car + 1 < CARS {
                true => GANGWAY,
                false => [whole[1], whole[1]],
            };
            [
                block(near, [from, open[0]]),
                block(near, [open[1], to]),
                block([whole[0], gap[0]], [to, from + CAR_PITCH]),
                block([gap[1], whole[1]], [to, from + CAR_PITCH]),
            ]
        });
        [
            block([-2.0 * SIDE, 0.0], [-ENGINE_LENGTH, end]),
            engine(0.0),
        ]
        .into_iter()
        .chain(self.deck.is_some().then(|| engine(DECK_X)))
        .chain(cars)
        // What is open all the way has no wall left.
        .filter(|block| block.width() > 0.0 && block.height() > 0.0)
    }

    /// Whether the two trains stand open to each other beside this car.
    pub fn is_open_side(&self, car: usize) -> bool {
        car < self.shared_cars()
    }

    /// How many cars have one of the other train beside them.
    fn shared_cars(&self) -> usize {
        let beside = self.deck.as_ref().map_or(0, |deck| deck.cars);
        beside.min(CARS)
    }

    /// The place along both trains, closest to this one, from which somebody can jump over.
    pub fn along_the_gap(&self, y: f32) -> f32 {
        let car = car_at(y).min(self.shared_cars().saturating_sub(1));
        let from = car_start(car);
        y.clamp(from + 0.6, from + CAR_LENGTH - 0.6)
    }

    /// The share of the way after which a straight line meets a wall of the stop.
    fn meets_cover(&self, from: Vec2, to: Vec2, except: Option<IVec2>) -> Option<f32> {
        // The other train only comes where there is no stop.
        if self.deck.is_some() || self.cover.is_empty() {
            return None;
        }
        let (low, high) = (from.min(to).floor(), from.max(to).floor());
        (low.x as i32..=high.x as i32)
            .flat_map(|x| (low.y as i32..=high.y as i32).map(move |y| IVec2::new(x, y)))
            .filter(|cell| except != Some(*cell) && self.cover.contains(cell))
            .filter_map(|cell| {
                let corner = cell.as_vec2();
                meets(from, to, Rect::from_corners(corner, corner + 1.0))
            })
            .min_by(f32::total_cmp)
    }

    /// Where a straight line from one place to another first meets a wall. This is for shots, blows and
    /// eyes, on every side: the hull of both trains with its doors, ruins and trucks.
    pub fn wall_between(&self, from: Vec2, to: Vec2) -> Option<Vec2> {
        self.hull()
            .filter_map(|block| meets(from, to, block))
            .chain(self.meets_cover(from, to, None))
            .min_by(f32::total_cmp)
            .map(|share| from.lerp(to, share))
    }

    /// Whether nothing stands between two places.
    pub fn is_clear(&self, from: Vec2, to: Vec2) -> bool {
        // Sight and sound only need one obstruction. Check nearby cover before the train.
        self.meets_cover(from, to, None).is_none()
            && !self.hull().any(|block| meets(from, to, block).is_some())
    }

    /// Whether a wall stands between a place outside and a thing. The thing itself is no wall, and
    /// whoever is closer than a wall is thick stands on the same side.
    pub fn is_walled_off(&self, from: Vec2, to: Vec2) -> bool {
        // Somebody who leans on a wall is a little further than this from the middle of the next tile.
        const BEHIND_A_WALL: f32 = 1.5;
        from.distance(to) > BEHIND_A_WALL && self.is_covered(from, to)
    }

    /// The same for loot, which can lie right against the far side of a wall.
    pub fn is_covered(&self, from: Vec2, to: Vec2) -> bool {
        let itself = Some(to.floor().as_ivec2());
        self.meets_cover(from, to, itself).is_some()
    }

    /// Where somebody comes down who jumps over from this place along the train. Nobody lands on what
    /// stands there.
    pub fn landing(&self, y: f32) -> Vec2 {
        let wanted = Vec2::new(TRAIN_WIDTH - 0.7, self.along_the_gap(y));
        let car = car_at(wanted.y);
        let door = doorstep(car);
        let reachable = within_reach(door, |cell| self.is_open(cell, true));
        let is_reachable = |at: Vec2| reachable.contains(&at.floor().as_ivec2());
        if self.fits(wanted, true) && is_reachable(wanted) {
            return wanted;
        }
        let from = car_start(car) as i32;
        let away = |at: &Vec2| at.distance_squared(wanted);
        (0..TRAIN_WIDTH as i32)
            .flat_map(|x| (from..from + CAR_LENGTH as i32).map(move |y| IVec2::new(x, y)))
            .filter(|cell| reachable.contains(cell) && self.fits(cell.as_vec2() + 0.5, true))
            .map(|cell| cell.as_vec2() + 0.5)
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .unwrap_or(wanted)
    }

    pub fn body_cells(at: Vec2) -> [IVec2; 4] {
        [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)]
            .map(|(x, y)| (at + Vec2::new(x, y) * BODY).floor().as_ivec2())
    }

    pub(crate) fn fits(&self, at: Vec2, aboard: bool) -> bool {
        Self::body_cells(at)
            .into_iter()
            .all(|cell| self.is_open(cell, aboard))
    }

    /// Walking and planning a walk must agree about how much of the tile is solid.
    fn hits_solid(&self, cell: IVec2, aboard: bool, hits: impl Fn(Rect) -> bool) -> bool {
        if self.is_open(cell, aboard) {
            return false;
        }
        if self.side(aboard) == Side::Snow
            && let Some(solids) = self.slim.get(&cell)
        {
            return solids.iter().copied().any(hits);
        }
        let corner = cell.as_vec2();
        hits(Rect::from_corners(corner, corner + 1.0))
    }

    /// Whether something keeps a body from moving its leading edge this far along one axis.
    fn stops(&self, from: Vec2, axis: usize, step: f32, aboard: bool) -> bool {
        let across = 1 - axis;
        let edge = from[axis] + step + BODY.copysign(step);
        let (low, high) = (from[across] - BODY, from[across] + BODY);
        // Furniture can return under somebody's feet. Only what the centre has not reached yet is in
        // the way, so there is always a way out, but none into the next thing.
        let is_in_the_way = |solid: Rect| {
            let is_beside = high >= solid.min[across] && low < solid.max[across];
            is_beside
                && if step > 0.0 {
                    from[axis] < solid.min[axis] && edge >= solid.min[axis]
                } else {
                    from[axis] >= solid.max[axis] && edge < solid.max[axis]
                }
        };
        let (first, last) = (from[axis].min(edge).floor(), from[axis].max(edge).floor());
        (low.floor() as i32..=high.floor() as i32).any(|beside| {
            (first as i32..=last as i32).any(|along| {
                let mut cell = IVec2::splat(beside);
                cell[axis] = along;
                self.hits_solid(cell, aboard, is_in_the_way)
            })
        })
    }

    /// Moves a body and lets it slide along whatever is in the way.
    pub fn slide(&self, from: Vec2, step: Vec2, aboard: bool) -> Vec2 {
        // The leading edge can reach at most one tile beyond the current centre.
        let steps = (step.abs().max_element() / (1.0 - BODY)).ceil() as u32;
        if steps == 0 {
            return from;
        }
        let step = step / steps as f32;
        let mut at = from;
        for _ in 0..steps {
            for axis in 0..2 {
                if step[axis] != 0.0 && !self.stops(at, axis, step[axis], aboard) {
                    at[axis] += step[axis];
                }
            }
        }
        at
    }

    /// A step of somebody who walks. Along a wall they keep their speed, and where only a shoulder
    /// catches on a corner they step aside and go on.
    pub fn walk(&self, from: Vec2, step: Vec2, aboard: bool) -> Vec2 {
        /// How far somebody steps aside, in tiles.
        const ASIDE: f32 = 0.42;
        const LOOKS_EVERY: f32 = 0.06;
        let at = self.slide(from, step, aboard);
        let length = step.length();
        let is_held = |axis: usize| step[axis] != 0.0 && at[axis] == from[axis];
        let axis = match [is_held(0), is_held(1)] {
            [true, false] => 0,
            [false, true] => 1,
            _ => return at,
        };
        let across = 1 - axis;
        if step[across] != 0.0 {
            let mut rest = Vec2::ZERO;
            rest[across] = (length - step[across].abs()).copysign(step[across]);
            return self.slide(at, rest, aboard);
        }
        // Whoever pushes with both sides against something wants to stay there.
        let ways = (1..=(ASIDE / LOOKS_EVERY) as i32).flat_map(|far| [far, -far]);
        let way = ways.map(|far| far as f32 * LOOKS_EVERY).find(|far| {
            let mut aside = Vec2::ZERO;
            aside[across] = *far;
            let beside = self.slide(from, aside, aboard);
            // Far enough past the corner that it is a way and not a dent.
            beside == from + aside && !self.stops(beside, axis, BODY.copysign(step[axis]), aboard)
        });
        let mut aside = Vec2::ZERO;
        aside[across] = way.map_or(0.0, |far| far.clamp(-length, length));
        self.slide(from, aside, aboard)
    }

    /// The next tile centre on the shortest way to `to`.
    pub fn next_step(&self, from: Vec2, to: Vec2, aboard: bool) -> Option<Vec2> {
        self.path(from, to, aboard)?.first().copied()
    }

    /// Sweep the square body along the segment. A gap wide enough for a shot may catch a shoulder.
    pub(crate) fn can_walk_to(&self, from: Vec2, to: Vec2, aboard: bool) -> bool {
        let low = (from.min(to) - BODY).floor().as_ivec2();
        let high = (from.max(to) + BODY).floor().as_ivec2();
        let hits = |solid: Rect| meets(from, to, solid.inflate(BODY)).is_some();
        !(low.x..=high.x)
            .any(|x| (low.y..=high.y).any(|y| self.hits_solid(IVec2::new(x, y), aboard, hits)))
    }

    /// Reconnect a rescue line after a ride or a change of doors. Only pursuers
    /// can force a shut door. Include both tile centres so a shoulder can clear
    /// a tight corner even when the player is standing against the wall.
    pub fn rescue_route(&self, beacon: Vec2, here: Vec2) -> Option<Vec<Vec2>> {
        if !self.fits(beacon, false) || !self.can_walk_to(here, here, false) {
            return None;
        }
        if self.can_walk_to(beacon, here, false) {
            return Some(vec![beacon, here]);
        }
        let mut path = self.path_where(beacon, here, |cell| self.is_open(cell, false))?;
        path.insert(0, beacon.floor() + 0.5);
        path.push(here);
        let mut route = Self::corners(beacon, &path, |from, to| self.can_walk_to(from, to, false))?;
        route.insert(0, beacon);
        Some(route)
    }

    /// Go straight if possible. Otherwise keep a usable detour or look as far along a new
    /// one as the body can travel in a straight line. A shut door stays a goal to beat on.
    pub fn waypoint(&self, from: Vec2, to: Vec2, aboard: bool, via: Option<Vec2>) -> Option<Vec2> {
        let clear = |at| self.can_walk_to(from, at, aboard);
        if clear(to) {
            return Some(to);
        }
        if let Some(at) = via
            && clear(at)
        {
            return Some(at);
        }
        let path = self.path(from, to, aboard)?;
        let seen = path.iter().take_while(|at| clear(**at)).last();
        seen.or(path.first()).copied()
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

    /// An outdoor walk for a guide. Keep the corners a player needs and
    /// skip intervening tile centres. Nobody has to break down a door.
    pub fn trail(&self, from: Vec2, to: Vec2) -> Option<Vec<Vec2>> {
        if !self.fits(from, false) || !self.fits(to, false) {
            return None;
        }
        // The crew may be carrying everything in the case. A guide
        // never counts on thin ice holding up under that load.
        let safe = |tile| self.is_open(tile, false) && !self.ice.contains(&tile);
        let mut path = self.path_where(from, to, safe)?;
        if path.last() != Some(&to) {
            path.push(to);
        }
        Self::corners(from, &path, |here, at| {
            // A player advances one axis at a time. Leave room to do
            // that around corners, even where an object is very thin.
            let margin = BODY + 0.15;
            let low = (here.min(at) - margin).floor().as_ivec2();
            let high = (here.max(at) + margin).floor().as_ivec2();
            (low.x..=high.x).all(|x| {
                (low.y..=high.y).all(|y| {
                    let cell = IVec2::new(x, y);
                    let xy = cell.as_vec2();
                    safe(cell)
                        || meets(here, at, Rect::from_corners(xy, xy + 1.).inflate(margin))
                            .is_none()
                })
            })
        })
    }

    fn corners(
        mut here: Vec2,
        mut left: &[Vec2],
        clear: impl Fn(Vec2, Vec2) -> bool,
    ) -> Option<Vec<Vec2>> {
        let mut points = Vec::new();
        while !left.is_empty() {
            let count = left.iter().take_while(|&&at| clear(here, at)).count();
            if count == 0 {
                return None;
            }
            here = left[count - 1];
            points.push(here);
            left = &left[count..];
        }
        Some(points)
    }

    /// The tile centres on the shortest way to `to`. The last tile may be blocked.
    fn path(&self, from: Vec2, to: Vec2, aboard: bool) -> Option<Vec<Vec2>> {
        self.path_where(from, to, |next| {
            let can_force = !aboard && self.doors.get(&next) == Some(&Latch::Shut);
            can_force || self.is_open(next, aboard)
        })
    }

    fn path_where(
        &self,
        from: Vec2,
        to: Vec2,
        passable: impl Fn(IVec2) -> bool,
    ) -> Option<Vec<Vec2>> {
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
                if !came_from.contains_key(&next) && passable(next) {
                    came_from.insert(next, cell);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn a_shot_grazing_a_door_can_pass_both_ways_or_neither(
            car in 0..CARS,
            edge in 0..SIDE_DOOR.len(),
            x in 3..37u8,
            gap in 1..=9u8,
            beyond in prop_oneof![Just(1.0), 0.5f32..2.5],
        ) {
            let ground = Ground { is_door_open: true, ..default() };
            // Aim through a corner so small rounding errors can change which side gets hit.
            let corner = Vec2::new(TRAIN_WIDTH - SIDE, car_start(car) + SIDE_DOOR[edge]);
            let dy = f32::from(gap) / 10.0;
            let y = if edge == 0 { corner.y - dy } else { corner.y + dy };
            let inside = Vec2::new(f32::from(x) / 10.0, y);
            let outside = corner + (corner - inside) * beyond;
            prop_assert_eq!(ground.is_clear(inside, outside), ground.is_clear(outside, inside));
            // A hair to either side of the corner there is no doubt.
            let inwards = Vec2::Y * if edge == 0 { 0.001 } else { -0.001 };
            prop_assert!(ground.is_clear(inside + inwards, outside + inwards));
            prop_assert!(!ground.is_clear(inside - inwards, outside - inwards));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OUTSIDE: Vec2 = Vec2::new(5.0, 3.0);
    const INSIDE: Vec2 = Vec2::new(2.0, 3.0);

    fn beside(cars: usize) -> Ground {
        Ground {
            deck: Some(Deck { cars, ..default() }),
            ..default()
        }
    }

    #[test]
    fn a_step_needs_a_platform_and_a_clear_landing() {
        let mut ground = Ground {
            stop: Some(Stop::Halt),
            ..default()
        };
        let at = Vec2::new(TRAIN_WIDTH + 0.31, DOOR_Y + 0.5);
        let step = Vec2::NEG_X * 0.06;
        assert_eq!(ground.through_door(at, false, step), None);
        ground.is_door_open = true;
        for offset in [-1.0, 0.0] {
            let at = at + Vec2::Y * offset;
            let to = ground.through_door(at, false, step).unwrap();
            assert!(ground.fits(to, true));
            assert_eq!(to.y, at.y);
        }
        assert_eq!(ground.through_door(at + Vec2::Y, false, step), None);
        assert_eq!(ground.through_door(at, false, -step), None);
        ground.aboard_blocked.insert(doorstep(0));
        assert_eq!(ground.through_door(at, false, step), None);
        assert_eq!(ground.door_landing(at, false), None);
        ground.aboard_blocked.clear();
        ground.deck = Some(Deck {
            cars: 1,
            ..default()
        });
        assert_eq!(ground.through_door(at, false, step), None);
    }

    #[test]
    fn the_side_is_a_wall_except_at_its_open_door_and_beside_the_other_train() {
        let mut ground = Ground::default();
        let wall = ground.wall_between(OUTSIDE, INSIDE).unwrap();
        assert!((wall.x - TRAIN_WIDTH).abs() < 0.1, "{wall}");
        let door = Vec2::Y * (DOOR_Y - OUTSIDE.y);
        assert!(!ground.is_clear(OUTSIDE + door, INSIDE + door));
        ground.is_door_open = true;
        assert!(ground.is_clear(OUTSIDE + door, INSIDE + door));
        assert!(!ground.is_clear(OUTSIDE, INSIDE));
        assert!(beside(3).is_clear(OUTSIDE, INSIDE));
        // Nothing is beside the second car once the other train has only one.
        let next = Vec2::Y * CAR_PITCH;
        assert!(beside(2).is_clear(OUTSIDE + next, INSIDE + next));
        assert!(!beside(1).is_clear(OUTSIDE + next, INSIDE + next));
        assert!(!beside(3).is_clear(INSIDE, Vec2::new(-3.0, 3.0)));
    }

    #[test]
    fn between_two_cars_only_the_open_door_lets_something_through() {
        let ground = beside(3);
        let (here, there) = (Vec2::new(2.0, 8.0), Vec2::new(2.0, 11.0));
        let aside = Vec2::X * 1.5;
        assert!(ground.is_clear(here, there));
        assert!(!ground.is_clear(here + aside, there + aside));
        // The last car has a wall there.
        let further = Vec2::Y * car_start(CARS - 1);
        assert!(!ground.is_clear(here + further, there + further));
    }

    #[test]
    fn nobody_lands_on_furniture_or_is_pushed_out_of_the_train() {
        let mut ground = beside(3);
        ground.aboard_blocked.insert(IVec2::new(3, 0));
        let landed = ground.landing(0.6);
        assert!(ground.fits(landed, true), "{landed}");
        let stuck = Vec2::new(3.3, 0.3);
        for push in [Vec2::NEG_Y, Vec2::X] {
            let pushed = ground.slide(stuck, push, true);
            assert_eq!(pushed, stuck);
        }
        assert_ne!(ground.slide(stuck, Vec2::NEG_X, true), stuck);
    }

    #[test]
    fn a_shortcut_needs_room_for_both_shoulders() {
        let mut ground = Ground {
            stop: Some(Stop::Halt),
            ..default()
        };
        let corner = IVec2::new(8, 6);
        ground.outside_blocked.insert(corner);
        let from = Vec2::new(7.5, 6.75);
        let to = Vec2::new(9.5, 8.75);
        let via = ground.waypoint(from, to, false, None).unwrap();
        assert_ne!(via, to);
        assert!(ground.can_walk_to(from, via, false));
        // A narrow post in the same cell leaves enough room.
        ground
            .slim
            .insert(corner, vec![Rect::new(8.4, 6.4, 8.6, 6.6)]);
        assert_eq!(ground.waypoint(from, to, false, Some(via)), Some(to));
    }

    #[test]
    fn escaping_an_overlap_does_not_let_you_walk_through_the_next_object() {
        let mut ground = Ground::default();
        ground
            .aboard_blocked
            .extend([IVec2::new(1, 2), IVec2::new(2, 2)]);
        let stuck = Vec2::new(1.7, 2.5);
        assert_eq!(ground.slide(stuck, Vec2::X * 0.1, true), stuck);
        let beside = Vec2::new(0.85, 2.5);
        assert_eq!(ground.slide(beside, Vec2::X * 0.2, true), beside);
        assert!(ground.fits(ground.slide(beside, Vec2::NEG_X * 0.2, true), true));
        let from = Vec2::new(0.5, 2.5);
        assert_eq!(ground.slide(from, Vec2::X * 3.0, true), from);
        assert_eq!(
            ground.slide(from, Vec2::new(0.4, 0.4), true),
            Vec2::new(0.5, 2.9)
        );
        ground.aboard_blocked.remove(&IVec2::new(2, 2));
        assert_eq!(ground.slide(beside, Vec2::X, true), beside);
    }

    /// Walks for a second and a half with the same keys down.
    fn walk_on(ground: &Ground, from: Vec2, way: Vec2, aboard: bool) -> Vec2 {
        let step = way.normalize() * 3.75 / 60.0;
        (0..90).fold(from, |at, _| ground.walk(at, step, aboard))
    }

    #[test]
    fn a_shoulder_does_not_catch_on_a_corner_but_a_wall_still_holds() {
        let mut ground = Ground::default();
        ground.aboard_blocked.insert(IVec2::new(1, 4));
        for x in [0.75, 2.25] {
            let end = walk_on(&ground, Vec2::new(x, 2.5), Vec2::Y, true);
            assert!(end.y > 6.0, "caught at {end}");
        }
        let middle = Vec2::new(1.5, 2.5);
        let end = walk_on(&ground, middle, Vec2::Y, true);
        assert!(end.x == middle.x && end.y < 4.0, "{end}");
    }

    #[test]
    fn nobody_gets_slower_along_a_wall() {
        let ground = Ground::default();
        let from = Vec2::new(3.7, 6.0);
        let end = walk_on(&ground, from, Vec2::new(1.0, -1.0), true);
        assert!(from.y - end.y > 5.5, "{end}");
    }

    #[test]
    fn landing_stays_in_the_door_component_when_furniture_boxes_a_tile_in() {
        let mut ground = beside(3);
        ground
            .aboard_blocked
            .extend([IVec2::new(2, 2), IVec2::new(3, 1), IVec2::new(3, 3)]);
        let landed = ground.landing(2.5);
        let door = doorstep(0).as_vec2() + 0.5;
        assert_ne!(landed.floor().as_ivec2(), IVec2::new(3, 2));
        assert!(ground.way(door, landed, true).is_some(), "{landed}");
    }

    #[test]
    fn no_step_is_too_long_for_a_wall() {
        let mut ground = Ground::default();
        ground.cover.insert(IVec2::new(10, 5));
        let (from, to) = (Vec2::new(8.0, 5.5), Vec2::new(40.0, 5.5));
        let wall = ground.wall_between(from, to).unwrap();
        assert!((wall.x - 10.0).abs() < 0.01, "{wall}");
        assert!(ground.is_clear(from + Vec2::Y, to + Vec2::Y));
    }
}
