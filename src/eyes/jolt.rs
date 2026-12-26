//! What a blow does to the head. The flat picture is pushed and shaken by whole pixels. Moving the camera by as
//! much shows on nothing but what is right before it, so here the head is thrown over and the lens gives way.

use bevy::prelude::*;

use super::in_space;
use crate::{iso::unproject, own::Own, view::Mood};

/// Swings back like a head on a neck, a little too far and then not again.
#[derive(Default)]
pub struct Jolt {
    /// How far it is thrown to the right and ahead, in pixels of the flat picture.
    at: Vec2,
    speed: Vec2,
}

/// What it does to the camera in this frame.
pub struct Felt {
    pub turn: Quat,
    /// In tiles, to the right and up.
    pub moved: Vec2,
    /// How much wider the picture is, as a share of it.
    pub wider: f32,
}

/// How hard and how loosely the head hangs on its neck, for each second.
const PULLS: f32 = 58.0;
const HOLDS: f32 = 0.5;
/// Radians for each pixel that the flat picture is pushed or shaken.
const NODS: f32 = 0.016;
const TILTS: f32 = 0.014;
const SHAKES: f32 = 0.0034;
/// Farther than this it does not get, however hard a blow is, in pixels.
const FARTHEST: f32 = 6.0;
/// The share by which the lens closes on what is hit, for each pixel.
const CLOSES: f32 = 0.0075;
/// The share of a kick that throws the head back. Shots come fast, one after the other.
const GOES_BACK: f32 = 0.55;
/// The bar goes from the right to the left, and takes the head along by this share of its blow.
const FOLLOWS: f32 = 0.7;

/// Large ones count for less and less, so that nobody gets sick.
fn soft(pixels: f32) -> f32 {
    pixels / (1.0 + pixels / FARTHEST)
}

impl Jolt {
    /// Goes on for so many seconds while the head looks this way.
    pub fn go_on(&mut self, mood: &Mood, own: &Own, yaw: f32, seconds: f32, dt: f32) -> Felt {
        const PARTS: u16 = 4;
        let look = Quat::from_rotation_y(yaw);
        let way = in_space(unproject(mood.push, 0.0), 0.0).normalize_or_zero();
        let mut thrown = Vec2::new(way.dot(look * Vec3::X), way.dot(look * Vec3::NEG_Z));
        if own.player.swing > 0.0 && thrown.y > 0.0 {
            thrown.x -= thrown.y * FOLLOWS;
        }
        if thrown.y < 0.0 {
            thrown *= GOES_BACK;
        }
        let thrown = thrown * soft(mood.push.length());
        let part = dt / f32::from(PARTS);
        for _ in 0..PARTS {
            let pull = (thrown - self.at) * PULLS * PULLS - self.speed * 2.0 * HOLDS * PULLS;
            self.speed += pull * part;
            self.at += self.speed * part;
        }
        let shakes = [71.0, 57.0, 43.0].map(|often| (seconds * often).sin()) as [f32; 3];
        let [aside, up, over] = shakes.map(|share| share * soft(mood.shake) * SHAKES);
        let Vec2 { x: right, y: ahead } = self.at;
        Felt {
            turn: Quat::from_euler(
                EulerRot::YXZ,
                aside - right * NODS * 0.5,
                up - ahead * NODS,
                over - right * TILTS,
            ),
            moved: Vec2::new(right + shakes[0] * mood.shake, shakes[1] * mood.shake) * 0.009,
            wider: -ahead * CLOSES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso::project;

    #[test]
    fn the_head_goes_the_way_of_the_blow_and_is_back_at_once() {
        for yaw in [0.0, 0.8, 2.5, 4.0] {
            let look = Quat::from_rotation_y(yaw);
            for (way, thrown) in [(Vec3::X, Vec2::X), (Vec3::NEG_Z, Vec2::Y)] {
                let mut mood = Mood {
                    push: project((look * way).xz(), 0.0).normalize() * 14.0,
                    ..default()
                };
                let mut jolt = Jolt::default();
                for _ in 0..4 {
                    jolt.go_on(&mood, &Own::default(), yaw, 0.0, 1.0 / 60.0);
                }
                assert!(jolt.at.normalize().dot(thrown) > 0.99, "{yaw}: {}", jolt.at);
                assert!(jolt.at.length() > 3.0, "one feels it: {}", jolt.at);
                mood.push = Vec2::ZERO;
                for _ in 0..15 {
                    jolt.go_on(&mood, &Own::default(), yaw, 0.0, 1.0 / 60.0);
                }
                assert!(jolt.at.length() < 0.1, "still turned: {}", jolt.at);
            }
        }
    }
}
