//! What a blow does to the head. The flat picture is pushed and shaken by whole pixels. Moving the camera by as
//! much shows on nothing but what is right before it, so here the head is thrown over and the lens gives way.

use bevy::prelude::*;

use super::neck::seen_from;
use crate::{own::Own, view::Mood};

/// Swings back like a head on a neck, a little too far and then not again.
#[derive(Default)]
pub struct Jolt {
    /// How far it is thrown to the right and ahead, in pixels of the flat picture.
    at: Vec2,
    speed: Vec2,
    /// How hard the player had been hit in the last frame, how far the picture was pushed, and whether the
    /// one comes from the other.
    blow: f32,
    push: f32,
    is_hurt: bool,
    /// Of the bar, in the last frame.
    swing: f32,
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
/// And of a blow that the player gets. The neck does the rest of that.
const IS_HURT: f32 = 0.35;
/// The bar takes the head along to its side by this share of its blow.
const FOLLOWS: f32 = 0.7;

/// Large ones count for less and less, so that nobody gets sick.
fn soft(pixels: f32) -> f32 {
    pixels / (1.0 + pixels / FARTHEST)
}

impl Jolt {
    /// Goes on for so many seconds while the head looks this way.
    pub fn go_on(
        &mut self,
        mood: &Mood,
        own: &Own,
        bar_goes_back: bool,
        yaw: f32,
        seconds: f32,
        dt: f32,
    ) -> Felt {
        const PARTS: u16 = 4;
        let (blow, push) = (mood.blow.length(), mood.push.length());
        if blow > self.blow + 0.01 {
            self.is_hurt = true;
        } else if push > self.push + 0.01 {
            self.is_hurt = false;
        }
        (self.blow, self.push) = (blow, push);
        let mut thrown = seen_from(yaw, mood.push).normalize_or_zero();
        if self.is_hurt {
            thrown *= IS_HURT;
        }
        // In the first picture of a swing the hands do not know yet which way it goes.
        let swing = std::mem::replace(&mut self.swing, own.player.swing);
        let swings = own.player.swing > 0.0 && own.player.swing <= swing;
        if swings && thrown.y > 0.0 && !self.is_hurt {
            let to = if bar_goes_back { 1.0 } else { -1.0 };
            thrown.x += to * thrown.y * FOLLOWS;
        }
        if thrown.y < 0.0 && !self.is_hurt {
            thrown *= GOES_BACK;
        }
        let thrown = thrown * soft(push);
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
    use crate::{eyes::neck::Neck, iso::project, ride::Ride};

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
                    jolt.go_on(&mood, &Own::default(), false, yaw, 0.0, 1.0 / 60.0);
                }
                assert!(jolt.at.normalize().dot(thrown) > 0.99, "{yaw}: {}", jolt.at);
                assert!(jolt.at.length() > 3.0, "one feels it: {}", jolt.at);
                mood.push = Vec2::ZERO;
                for _ in 0..15 {
                    jolt.go_on(&mood, &Own::default(), false, yaw, 0.0, 1.0 / 60.0);
                }
                assert!(jolt.at.length() < 0.1, "still turned: {}", jolt.at);
            }
        }
    }

    /// Both the neck and this feel it when somebody is hit while they strike.
    #[test]
    fn nobody_gets_sick_from_a_blow_while_they_strike() {
        const DT: f32 = 1.0 / 60.0;
        for from in 0..8 {
            let way = Vec2::from_angle(from as f32 / 8.0 * std::f32::consts::TAU);
            let (mut own, mut neck, mut jolt) = (Own::default(), Neck::default(), Jolt::default());
            own.player.swing = 0.3;
            // The hardest blow there is, as `player::hurt` says it, and then one that kills.
            let mut mood = Mood {
                push: way * 14.0,
                blow: -way,
                ..default()
            };
            let mut farthest: f32 = 0.0;
            for frame in 0..40 {
                if frame == 4 {
                    mood.push = project(Vec2::NEG_Y, 0.0).normalize() * 5.0;
                }
                neck.feel(&own, &Ride::default(), 0.0, mood.blow, DT);
                let turn =
                    neck.held(100.0, 0.0).tilt * jolt.go_on(&mood, &own, false, 0.0, 0.0, DT).turn;
                farthest = farthest.max(turn.angle_between(Quat::IDENTITY));
                mood.push *= (-18.0 * DT).exp();
                let left = (mood.blow.length() - 2.0 * DT).max(0.0);
                mood.blow = mood.blow.clamp_length_max(left);
            }
            println!("{from}: {:.1} degrees", farthest.to_degrees());
            assert!(farthest < 0.1, "{from}: {farthest}");
        }
    }
}
