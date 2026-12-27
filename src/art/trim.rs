//! The colours a player takes with them, even onto a friend's train.

use super::{palette::PALE, raster::Ramp};
use crate::legacy::Progress;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trim {
    Copper,
    Glacier,
    Signal,
    Aurora,
    Sunrise,
}

impl Trim {
    const SETS: [Self; 5] = [
        Self::Copper,
        Self::Glacier,
        Self::Signal,
        Self::Aurora,
        Self::Sunrise,
    ];

    /// The first slot is free. Its braid comes with the first earned mark.
    pub fn worn(book: Progress) -> Option<Self> {
        if book.marks() > 0 {
            Self::SETS.get(book.slots() - 1).copied()
        } else {
            None
        }
    }

    pub fn next(self) -> Option<Self> {
        Self::SETS.get(self.stripes()).copied()
    }

    pub fn stripes(self) -> usize {
        self as usize + 1
    }

    /// Each stripe casts a one-pixel shadow so it reads even on pale finishes.
    pub fn inlay(self, x: i32) -> Option<u32> {
        let half = 2 * (self.stripes() as i32 - 1);
        let stripe = |at: i32| at.abs() <= half && (at + half) % 4 == 0;
        if stripe(x) {
            Some(PALE[4])
        } else if stripe(x - 1) {
            Some(self.colours()[0])
        } else {
            None
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Copper => "Copper",
            Self::Glacier => "Glacier",
            Self::Signal => "Signal",
            Self::Aurora => "Aurora",
            Self::Sunrise => "Sunrise",
        }
    }

    pub fn colours(self) -> Ramp {
        match self {
            Self::Copper => [0x482319, 0x8e4428, 0xc57245, 0xe7a46a, 0xffd39c],
            Self::Glacier => [0x142e48, 0x28577c, 0x528fb5, 0x94cde3, 0xdaf6ff],
            Self::Signal => [0x450f1d, 0x8f1c2c, 0xcc343a, 0xf06654, 0xffb17b],
            Self::Aurora => [0x143040, 0x146061, 0x2e9983, 0x6bdbad, 0xcdffd7],
            Self::Sunrise => [0x553213, 0xa66b17, 0xe0a12e, 0xffd465, 0xffefb8],
        }
    }
}
