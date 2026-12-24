//! The strip under the name of the next stop, and the one that shows how close the other train is.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{
        palette::*,
        raster::{mix, tone},
    },
    journey::{TUNNEL, TUNNEL_SECONDS},
    run::{Journey, LEG_SECONDS, Run},
    sky::daylight,
    stops::Stop,
};

#[derive(Component)]
pub struct Strip;

const SIZE: UVec2 = UVec2::new(120, 9);
const NIGHT: u32 = 0x1a2c48;
const DAY: u32 = 0xc9d2c8;

pub fn blank_strip() -> Image {
    draw(SIZE, |_| (0, 0))
}

#[derive(Component)]
pub struct Chase;

const CHASE: UVec2 = UVec2::new(96, 9);
/// A gap of this many seconds fills the strip.
const SHOWN: f32 = 120.0;
const CAR: i32 = 7;

pub fn blank_chase() -> Image {
    draw(CHASE, |_| (0, 0))
}

/// This train on the right, and the other one with as many cars as it still has.
pub fn draw_chase(
    run: Res<Run>,
    strip: Single<&ImageNode, With<Chase>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(i32, usize)>>,
) {
    const OWN: i32 = 5 * CAR;
    let is_close = run.rival.phase.is_some() || run.rival.is_here;
    let gap = if is_close { 0.0 } else { run.rival.gap };
    let room = (CHASE.x as i32 - OWN - 2) as f32;
    let nose = (room * (1.0 - (gap / SHOWN).min(1.0).sqrt())) as i32 + 3;
    let cars = run.rival.cars;
    if *drawn == Some((nose, cars)) {
        return;
    }
    *drawn = Some((nose, cars));
    // The lamps at the front end of each car, counted from the nose backwards.
    let train = |back: i32, y: i32, cars: i32, ramp: &[u32; 5]| {
        let car = back.div_euclid(CAR);
        let within = back.rem_euclid(CAR);
        let is_there = back >= 0 && car < cars && within < CAR - 1 && (2..7).contains(&y);
        is_there.then(|| match (back, y) {
            (0, 4 | 5) => tone(&LAMPLIGHT, 3.0),
            (_, 2) => tone(ramp, 3.2),
            (_, 4) if within % 2 == 1 => tone(ramp, 3.8),
            _ => tone(ramp, 1.9),
        })
    };
    let image = draw(CHASE, |at| {
        let own = train(CHASE.x as i32 - 1 - at.x, at.y, 3, &OCHRE);
        let other = train(nose - at.x, at.y, cars as i32 + 1, &FLARE);
        match own.or(other) {
            Some(color) => (color, 255),
            None if at.y == 7 => (tone(&IRON, 3.0), 255),
            None if at.y == 8 && at.x % 3 == 0 => (tone(&IRON, 2.0), 255),
            None => (0, 0),
        }
    });
    let _ = images.insert(strip.image.id(), image);
}

pub fn draw_course(
    run: Res<Run>,
    strip: Single<&ImageNode, With<Strip>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(Stop, i32)>>,
) {
    let Journey::Leg { to, left } = run.journey else {
        *drawn = None;
        return;
    };
    let share_done = 1.0 - left / LEG_SECONDS;
    let train = (share_done * (SIZE.x - 5) as f32) as i32 + 2;
    if *drawn == Some((to, train)) {
        return;
    }
    *drawn = Some((to, train));
    let image = draw(SIZE, |at| {
        let from_train = (at.x - train).abs();
        if at.y < 5 && from_train + at.y <= 4 {
            let is_rim = from_train + at.y == 4 || at.y == 0;
            return (if is_rim { IRON[0] } else { LAMPLIGHT[1] }, 255);
        }
        let share = at.x as f32 / (SIZE.x - 1) as f32;
        let seconds_left = LEG_SECONDS * (1.0 - share);
        let in_tunnel = (seconds_left - TUNNEL).abs() < TUNNEL_SECONDS / 2.0;
        match at.y {
            2 | 3 if in_tunnel => (tone(&STONE, 2.0), 255),
            4 | 8 => (IRON[0], 255),
            5..=7 if at.x == 0 || at.x == SIZE.x as i32 - 1 => (IRON[0], 255),
            5..=7 if in_tunnel => (0x020305, 255),
            5..=7 => {
                let hour = run.hour + (share - share_done) * to.hours();
                let light = (daylight(hour) * 6.0).round() / 6.0;
                let is_behind = at.x < train;
                let color = mix(NIGHT, DAY, light);
                (
                    if is_behind {
                        mix(color, IRON[1], 0.55)
                    } else {
                        color
                    },
                    255,
                )
            }
            _ => (0, 0),
        }
    });
    let _ = images.insert(strip.image.id(), image);
}
