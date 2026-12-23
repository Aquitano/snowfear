//! Small pictures of what comes home in the bag. The sacks of the world look too much alike here.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{Art, palette::*, raster::tone},
    player::loot_look,
    run::Loot,
};

/// The coal, wood and scrap icons.
#[derive(Resource)]
pub struct Goods([Handle<Image>; 3]);

const SIDE: u32 = 13;

/// 0 to 4 are tones from shadow to highlight, `#` is the rim.
const COAL_LUMPS: &str = "\
.............
....####.....
...#3421#....
..#342211#...
..#322110###.
..#221100#43#
.####1000#321
#4432###00#11
#43221043#100
#32211#421#00
#2211#422110#
.#110#321100#
..###########";

const SCRAP_WHEEL: &str = "\
.....###.....
..##.#4#.##..
.#43##3##32#.
.#334333321#.
..#33###22#..
###3#...#2###
#433#...#211#
###3#...#1###
..#33###11#..
.#332221110#.
.#22##1##10#.
..##.#1#.##..
.....###.....";

const BOARDS: &str = "\
.............
.........###.
.......##34#.
.....##3322#.
...##3322##..
.##3322##34#.
#3322##3322#.
#22##3322##..
.##3322##34#.
#3322##3322#.
#22##3322##..
.#.#22##.....
....##.......";

impl Goods {
    pub fn draw(images: &mut Assets<Image>) -> Self {
        Self(
            [
                (
                    COAL_LUMPS,
                    [0x0b0d12, 0x171c24, 0x2b333e, 0x56626e, 0x9fb0ba],
                ),
                (BOARDS, WOOD),
                (SCRAP_WHEEL, RUST),
            ]
            .map(|(rows, ramp)| {
                let rows: Vec<&[u8]> = rows.lines().map(str::as_bytes).collect();
                images.add(draw(UVec2::splat(SIDE), |at| {
                    match rows[at.y as usize][at.x as usize] {
                        b'#' => (0x05070a, 255),
                        level @ b'0'..=b'4' => (tone(&ramp, (level - b'0') as f32), 255),
                        _ => (0, 0),
                    }
                }))
            }),
        )
    }

    pub fn icon(&self, loot: Loot, art: &Art) -> Handle<Image> {
        let [coal, wood, scrap] = &self.0;
        match loot {
            Loot::Coal => coal.clone(),
            Loot::Scrap => scrap.clone(),
            Loot::Wood => wood.clone(),
            gear => art.image(loot_look(gear)),
        }
    }
}
