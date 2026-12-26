//! How the head goes along with what happens to the body: a dash, a landing, a blow, a door, the rails and the
//! cold. All of it is small and soon over, and what one aims at stays where the mouse has put it.

use bevy::prelude::*;

use crate::{
    art::figures::TWO_STEPS, cold::Stage, iso::unproject, own::Own, ride::Ride, train::TRAIN_WIDTH,
};

/// Is knocked away from its place, and comes back without swinging past it.
#[derive(Clone, Copy, Default)]
struct Spring {
    off: Vec3,
    speed: Vec3,
}

impl Spring {
    /// Goes about this far, and is there after the first of three parts of the time it takes.
    fn knock(&mut self, far: Vec3, quick: f32) {
        self.speed += far * quick * std::f32::consts::E;
    }

    fn go_on(&mut self, quick: f32, dt: f32) {
        let pull = self.speed + self.off * quick;
        let left = (-quick * dt).exp();
        self.off = (self.off + pull * dt) * left;
        self.speed = (self.speed - pull * quick * dt) * left;
    }
}

/// How far through two steps the feet are.
#[derive(Default)]
pub struct Paces {
    /// In turns, at the last two steps of the clock.
    turns: [f32; 2],
    /// Where they were when they last set off, and how far they have come since then.
    before: f32,
    stride: f32,
}

impl Paces {
    /// Whoever sets off again does it with one foot or the other. A step is heard whenever half a turn is over,
    /// and the feet get there little by little, or the head would jump.
    pub fn go_on(&mut self, stride: f32) {
        let last = self.turns[1];
        let mut now = last;
        if stride > 0.0 {
            if stride < self.stride || self.stride == 0.0 {
                (self.before, self.stride) = ((last * 2.0).round() / 2.0, 0.0);
            }
            now += (stride - self.stride) / TWO_STEPS;
            now += (self.before + stride / TWO_STEPS - now) * 0.08;
        }
        self.stride = stride;
        self.turns = [last, now];
    }

    pub fn wait(&mut self) {
        self.turns[0] = self.turns[1];
    }

    /// Between the last two steps of the clock, 0 to 1.
    pub fn at(&self, share: f32) -> f32 {
        self.turns[0].lerp(self.turns[1], share).fract()
    }
}

/// The feet start and stop at once. The head keeps going for a moment, but not faster than this, in tiles per
/// second.
const KEEPS_UP_TO: f32 = 4.0;
/// How quickly the head comes back, for each second, and how quickly it follows through a door.
const COMES_BACK: f32 = 15.0;
const FOLLOWS: f32 = 19.0;
/// Whoever goes through a door is on the other side in one step. The head takes a moment for the way from the
/// wall on, or it would look out of the middle of it. So far away from the wall it begins, in tiles.
const BEHIND_THE_WALL: f32 = 0.3;
/// Nobody comes farther than this through a door.
const DOOR: f32 = 3.0;

#[derive(Default)]
pub struct Neck {
    /// To the right, up and back, in tiles.
    shift: Spring,
    /// Up, and to the left shoulder, in radians.
    tilt: Spring,
    /// How far it still is behind the body, in tiles of the world.
    behind: Spring,
    /// How fast the body went in the last step, in tiles of the world per second.
    speed: Vec3,
    /// Seconds of this frame that it has followed the body already.
    followed: f32,
    /// How far the floor has lifted it, in tiles.
    lift: f32,
    /// How fast a dash looks, 0 to 1.
    rush: f32,
    leaps: bool,
    dashes: bool,
    aboard: bool,
    blow: f32,
}

/// What of it there is in one frame.
pub struct Held {
    pub shift: Vec3,
    pub behind: Vec3,
    pub tilt: Quat,
    pub rush: f32,
}

/// Turns a way on the flat picture into the one that somebody sees who looks this way: to the right, and ahead.
pub fn seen_from(yaw: f32, way: Vec2) -> Vec2 {
    let there = unproject(way, 0.0).normalize_or_zero();
    let turn = Quat::from_rotation_y(yaw);
    let [right, ahead] = [Vec3::X, Vec3::NEG_Z].map(|way| (turn * way).xz());
    Vec2::new(there.dot(right), there.dot(ahead)) * way.length()
}

impl Neck {
    pub fn of(own: &Own) -> Self {
        Self {
            aboard: own.player.aboard,
            ..default()
        }
    }

    /// The head was somewhere else in the last step, so far away. Says whether there is a door in between.
    pub fn goes_through_a_door(&mut self, own: &Own, gone: Vec3) -> bool {
        let has_crossed = self.aboard != own.player.aboard && own.player.leap.is_none();
        self.aboard = own.player.aboard;
        let is_door = has_crossed && !self.leaps && gone.length() < DOOR;
        if is_door {
            let beyond = (own.tile.x - TRAIN_WIDTH).abs() - BEHIND_THE_WALL;
            self.behind.off -= gone * (beyond / gone.x.abs().max(0.1)).clamp(0.0, 1.0);
            self.shift.knock(Vec3::new(0.0, -0.07, 0.0), COMES_BACK);
        }
        is_door
    }

    /// The body has another speed since the last step, which came so many seconds after the last frame. Up and
    /// down the head goes along with it, since it jumps and falls softly enough.
    pub fn keeps_going(&mut self, speed: Vec3, has_jumped: bool, after: f32) {
        let speed = speed.with_y(0.0);
        self.behind.go_on(FOLLOWS, after);
        self.followed = after;
        if !has_jumped {
            self.behind.speed += (self.speed - speed).clamp_length_max(KEEPS_UP_TO);
        }
        self.speed = speed;
    }

    /// `blow` is where the player has been hit from, on the flat picture.
    pub fn feel(&mut self, own: &Own, ride: &Ride, yaw: f32, blow: Vec2, dt: f32) {
        let player = &own.player;
        if player.leap.is_none() && std::mem::take(&mut self.leaps) {
            self.shift.knock(Vec3::new(0.0, -0.2, 0.0), COMES_BACK);
            self.tilt.knock(Vec3::new(-0.022, 0.0, 0.0), COMES_BACK);
        }
        self.leaps = player.leap.is_some();

        let way = player.dash.as_ref().map(|dash| dash.way);
        if let Some(way) = way.filter(|_| !self.dashes) {
            // Into the way it goes.
            let turn = Quat::from_rotation_y(-yaw);
            let way = turn * Vec3::new(way.x, 0.0, way.y);
            self.tilt
                .knock(Vec3::new(way.z * 0.014, 0.0, -way.x * 0.03), COMES_BACK);
            self.shift.knock(Vec3::new(0.0, -0.09, 0.0), COMES_BACK);
        }
        self.dashes = way.is_some();
        let quick = if self.dashes { 26.0 } else { 7.0 };
        let wanted = f32::from(u8::from(self.dashes));
        self.rush += (wanted - self.rush) * (1.0 - (-quick * dt).exp());

        // It only gets less by itself.
        let force = blow.length();
        if force > self.blow + 0.01 {
            let from = seen_from(yaw, blow);
            self.shift
                .knock(Vec3::new(-from.x, -0.3 * force, from.y) * 0.13, COMES_BACK);
            self.tilt
                .knock(Vec3::new(from.y * 0.045, 0.0, from.x * 0.06), COMES_BACK);
        }
        self.blow = force;

        // The knees take what goes through the floor.
        let floor = if player.aboard {
            ride.heave / 16.0
        } else {
            0.0
        };
        self.lift += (floor - self.lift) * (1.0 - (-14.0 * dt).exp());

        self.shift.go_on(COMES_BACK, dt);
        self.tilt.go_on(COMES_BACK, dt);
        self.behind
            .go_on(FOLLOWS, dt - std::mem::take(&mut self.followed));
    }

    pub fn held(&self, warmth: f32, seconds: f32) -> Held {
        let shivers = shiver(warmth, seconds);
        let tilt = self.tilt.off;
        Held {
            shift: self.shift.off + Vec3::X * shivers * 0.008,
            behind: self.behind.off + Vec3::Y * self.lift,
            tilt: Quat::from_euler(EulerRot::YXZ, 0.0, tilt.x, tilt.z + shivers * 0.003),
            rush: self.rush,
        }
    }
}

/// In short fits, as often as the figure does on the flat picture, see `traces::shiver`.
fn shiver(warmth: f32, seconds: f32) -> f32 {
    const LASTS: f32 = 0.5;
    let every = match Stage::of(warmth) {
        Stage::Warm | Stage::Chilled => return 0.0,
        Stage::Freezing => 2.0,
        Stage::Numb => 0.9,
    };
    let share = seconds % every / LASTS;
    if share > 1.0 {
        return 0.0;
    }
    (share * std::f32::consts::PI).sin() * (seconds * 75.0).sin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso::project;

    #[test]
    fn a_blow_is_seen_on_the_side_it_came_from() {
        for step in 0..16 {
            let yaw = step as f32 / 16.0 * std::f32::consts::TAU;
            let turn = Quat::from_rotation_y(yaw);
            for (way, seen) in [(Vec3::X, Vec2::X), (Vec3::NEG_Z, Vec2::Y)] {
                // As `player::hurt` says it.
                let blow = project((turn * way).xz(), 0.0).normalize() * 0.7;
                let from = seen_from(yaw, blow);
                assert!(from.distance(seen * 0.7) < 1e-3, "{yaw}: {from}");
            }
        }
    }

    #[test]
    fn a_knock_goes_as_far_as_it_says_at_any_frame_rate() {
        for frames in [30, 60, 240] {
            let mut spring = Spring::default();
            spring.knock(Vec3::X, COMES_BACK);
            let far = (0..frames).map(|_| {
                spring.go_on(COMES_BACK, 1.0 / frames as f32);
                spring.off.x
            });
            let far = far.fold(0.0, f32::max);
            assert!((0.9..=1.001).contains(&far), "{frames}: {far}");
            assert!(spring.off.x.abs() < 0.01, "and it is back after a second");
        }
    }
}
