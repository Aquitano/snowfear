//! The strip under the name of the next stop, and the one that shows how close the other train is.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{
        palette::*,
        raster::{mix, tone},
    },
    journey::hours_to,
    run::{Journey, LEG_SECONDS, Run},
    sky::daylight,
    stops::Stop,
};

#[derive(Component)]
pub struct Strip;

pub const SIZE: UVec2 = UVec2::new(120, 13);
/// The upper edge of the band under the train, which shows how light it will be on the way.
const BAND: i32 = 8;
/// The train and the house it goes to. `w` is lit.
const TRAIN: [&[u8]; 6] = [
    b"................",
    b"..........oooo..",
    b"oooo.oooo.oowwo.",
    b"owwo.owwo.oowwoo",
    b"oooo.oooo.oooooo",
    b".oo...oo...oo.o.",
];
const HOUSE: [&[u8]; 7] = [
    b"....o....",
    b"..ooooo..",
    b"ooooooooo",
    b".ooooooo.",
    b".owwowwo.",
    b".owwowwo.",
    b".ooooooo.",
];
const NIGHT: u32 = 0x1a2c48;
const DAY: u32 = 0xc9d2c8;

pub fn blank_strip() -> Image {
    draw(SIZE, |_| (0, 0))
}

#[derive(Component)]
pub struct Chase;

pub const CHASE: UVec2 = UVec2::new(96, 9);
/// A gap of this many metres fills the strip.
const SHOWN: f32 = 400.0;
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
    let gap = run.rival.distance().unwrap_or(SHOWN);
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

/// A pixel of a small picture that stands on the band, with a dark line around it.
fn standing(picture: &[&[u8]], left: i32, at: IVec2) -> Option<(u32, u8)> {
    let pixel = |at: IVec2| {
        let row = usize::try_from(at.y - (BAND - picture.len() as i32)).ok()?;
        let column = usize::try_from(at.x - left).ok()?;
        let pixel = *picture.get(row)?.get(column)?;
        (pixel != b'.').then_some(pixel)
    };
    match pixel(at) {
        Some(b'w') => Some((LAMPLIGHT[2], 255)),
        Some(_) => Some((tone(&PALE, 2.6), 255)),
        None => [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .into_iter()
            .any(|step| pixel(at + step).is_some())
            .then_some((IRON[0], 255)),
    }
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
    let long = |picture: &[&[u8]]| picture[0].len() as i32;
    let house = SIZE.x as i32 - long(&HOUSE) - 1;
    let share_done = (1.0 - left / LEG_SECONDS).clamp(0.0, 1.0);
    // It arrives when its nose is at the house.
    let nose = long(&TRAIN) as f32;
    let nose = (nose + share_done * (house as f32 - 1.0 - nose)) as i32;
    if *drawn == Some((to, nose)) {
        return;
    }
    *drawn = Some((to, nose));
    let image = draw(SIZE, |at| {
        if at.y < BAND {
            return standing(&TRAIN, nose - long(&TRAIN), at)
                .or_else(|| standing(&HOUSE, house, at))
                .unwrap_or((0, 0));
        }
        let from_end = SIZE.as_ivec2() - 1 - at;
        if at.y == BAND || from_end.y == 0 || at.x == 0 || from_end.x == 0 {
            return (IRON[0], 255);
        }
        let share = (at.x - long(&TRAIN)) as f32 / (house - long(&TRAIN)) as f32;
        let hour = run.hour + (share.clamp(0.0, 1.0) - share_done) * hours_to(to, run.hour);
        let light = (daylight(hour) * 6.0).round() / 6.0;
        let color = mix(NIGHT, DAY, light);
        match at.x < nose {
            true => (mix(color, IRON[1], 0.55), 255),
            false => (color, 255),
        }
    });
    let _ = images.insert(strip.image.id(), image);
}
