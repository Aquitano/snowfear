//! The fire as a picture: how high it burns, how many pieces of coal are still in it, and a mark for
//! what it takes to the next stop.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{palette::*, raster::tone},
    fire::Notch,
    run::Run,
};

#[derive(Component)]
pub struct Hearth;

pub const SIZE: UVec2 = UVec2::new(92, 17);
/// Where the flame stands, and the row under it.
const FLAME_X: i32 = 7;
const FLAME_FOOT: i32 = 16;
/// The bar, with its frame.
const BAR_FROM: i32 = 18;
const BAR_TO: i32 = 77;
const BAR_TOP: i32 = 4;
const BAR_FOOT: i32 = 14;
const INSIDE: i32 = BAR_TO - BAR_FROM - 1;
/// Up to three of them behind the bar, like the notches of the wheel.
const ARROWS_FROM: i32 = 81;

/// `o` is the outside of the flame, `y` the inside and `w` where it is white.
const LOW: &[&[u8]] = &[
    b"...o...", b"...oo..", b"..oyo..", b".ooyoo.", b"ooywyoo", b"ooywyoo", b".ooyoo.", b"..ooo..",
];
const NORMAL: &[&[u8]] = &[
    b"....o....",
    b"....oo...",
    b"...ooo...",
    b"...oyoo..",
    b".o.oyyo..",
    b".ooyyyoo.",
    b"ooyywyyoo",
    b"ooywwwyoo",
    b"ooywwwyoo",
    b".ooywyoo.",
    b"..ooooo..",
];
const FULL: &[&[u8]] = &[
    b".....o.....",
    b".....oo....",
    b"....ooo....",
    b"....oooo...",
    b"..o.oyoo...",
    b"..ooyyoo.o.",
    b".oooyyyooo.",
    b".ooyyyyyoo.",
    b"ooyywyyyooo",
    b"ooyywwyyyoo",
    b"ooyywwwyyoo",
    b".ooywwwyoo.",
    b".oooywyooo.",
    b"...ooooo...",
];

#[derive(Clone, Copy, PartialEq, Default)]
pub struct Reading {
    notch: Notch,
    is_out: bool,
    is_short: bool,
    /// Pixels of the bar.
    fuel: i32,
    needs: i32,
    /// Sixteenths of a pixel that one piece of coal takes.
    coal: i32,
}

impl Reading {
    fn of(run: &Run) -> Self {
        let long = |fuel: f32| (fuel / run.most_fuel()).min(1.0) * INSIDE as f32;
        Self {
            notch: run.fire.notch,
            is_out: !run.is_burning(),
            is_short: is_short(run),
            fuel: long(run.fire.fuel).ceil() as i32,
            needs: long(run.fuel_to_the_next_stop()).ceil() as i32,
            coal: (long(run.fuel_in_a_coal()) * 16.0) as i32,
        }
    }

    fn flame(self, at: IVec2) -> u8 {
        let shape = match self.notch {
            _ if self.is_out => LOW,
            Notch::Low => LOW,
            Notch::Normal => NORMAL,
            Notch::Full => FULL,
        };
        let row = at.y - (FLAME_FOOT - shape.len() as i32);
        let Some(row) = usize::try_from(row).ok().and_then(|row| shape.get(row)) else {
            return b'.';
        };
        let column = usize::try_from(at.x - FLAME_X + row.len() as i32 / 2).ok();
        column.and_then(|x| row.get(x)).copied().unwrap_or(b'.')
    }

    fn draw(self) -> Image {
        draw(SIZE, |at| match at.x {
            ..BAR_FROM => self.fire(at),
            BAR_FROM..=BAR_TO => self.bar(at),
            _ => self.arrows(at),
        })
    }

    fn fire(self, at: IVec2) -> (u32, u8) {
        let ramp = if self.is_out { &STONE } else { &EMBER };
        match self.flame(at) {
            b'o' => (tone(ramp, 1.6), 255),
            b'y' => (tone(ramp, 2.7), 255),
            b'w' => (tone(ramp, 3.8), 255),
            _ => {
                let is_beside = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                    .into_iter()
                    .any(|step| self.flame(at + step) != b'.');
                (IRON[0], if is_beside { 255 } else { 0 })
            }
        }
    }

    fn bar(self, at: IVec2) -> (u32, u8) {
        let along = at.x - BAR_FROM - 1;
        // The mark stands out over the bar, so that it is seen before the fire and behind it.
        let from_mark = (along - self.needs.clamp(1, INSIDE - 2)).abs();
        let mark = tone(&LAMPLIGHT, if self.fuel >= self.needs { 3.4 } else { 1.0 });
        match at.y {
            0..=3 if from_mark + at.y <= 3 => return (mark, 255),
            0..=3 if from_mark + at.y == 4 => return (IRON[0], 255),
            BAR_TOP..BAR_FOOT if from_mark == 0 => return (mark, 255),
            BAR_TOP..BAR_FOOT if from_mark == 1 => return (IRON[0], 255),
            BAR_TOP..=BAR_FOOT => {}
            _ => return (0, 0),
        }
        if at.x == BAR_FROM || at.x == BAR_TO || at.y == BAR_TOP || at.y == BAR_FOOT {
            return (tone(&HULL, 2.6), 255);
        }
        // A gap after each piece of coal.
        let is_gap = self.coal > 0 && ((along + 1) * 16).rem_euclid(self.coal) < 16;
        if along >= self.fuel || self.is_out {
            return (tone(&COAL, if is_gap { 2.6 } else { 0.8 }), 255);
        }
        let ramp = if self.is_short { &FLARE } else { &EMBER };
        let light = match at.y - BAR_TOP {
            1 | 2 => 2.9,
            8.. => 1.2,
            _ => 2.0,
        };
        (tone(ramp, if is_gap { 0.0 } else { light }), 255)
    }

    fn arrows(self, at: IVec2) -> (u32, u8) {
        let nth = (at.x - ARROWS_FROM) / 4;
        let within = (at.x - ARROWS_FROM).rem_euclid(4);
        let aside = (at.y - (BAR_TOP + BAR_FOOT) / 2).abs();
        if at.x < ARROWS_FROM || nth > 2 || aside > 2 || within != 2 - aside {
            return (0, 0);
        }
        let color = match (nth <= self.notch as i32, self.notch) {
            _ if self.is_out => tone(&HULL, 2.4),
            (false, _) => tone(&HULL, 2.4),
            (true, Notch::Full) => tone(&EMBER, 2.6),
            (true, _) => tone(&PALE, 3.4),
        };
        (color, 255)
    }
}

/// So little is left that the seconds count, and it is not enough to get to the next stop.
pub fn is_short(run: &Run) -> bool {
    /// Seconds.
    const SHORT: f32 = 12.0;
    let reaches = run.fire.fuel >= run.fuel_to_the_next_stop();
    run.is_burning() && run.fire_lasts() < SHORT && !reaches
}

pub fn blank_hearth() -> Image {
    Reading::default().draw()
}

pub fn draw_hearth(
    run: Res<Run>,
    picture: Single<&ImageNode, With<Hearth>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<Reading>>,
) {
    let reading = Reading::of(&run);
    if *drawn != Some(reading) {
        *drawn = Some(reading);
        let _ = images.insert(picture.image.id(), reading.draw());
    }
}
