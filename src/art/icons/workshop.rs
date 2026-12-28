//! Front elevations for the build page. The thin slats, sleeves and
//! cluster of flare caps need to read at the same size as the old tools.

use super::{Icon, Image, Land, raster};

const INK: u32 = 0x141421;
const IRON: u32 = 0x344452;
const EDGE: u32 = 0x718493;
const SNOW: u32 = 0xe9f7ef;
const IVORY: u32 = 0xffe6a3;
const BRONZE: u32 = 0x8c4c31;
const GOLD: u32 = 0xe89547;
const RED: u32 = 0xbc3e35;
const HOT: u32 = 0xff6853;
const ICE: u32 = 0x75dafa;
const JADE: u32 = 0x249081;
const LILAC: u32 = 0xd79cff;

pub(super) fn pictures() -> impl Iterator<Item = (Icon, Image)> {
    Land::ALL
        .into_iter()
        .map(|land| (Icon::Appliance(land), draw(land)))
}

fn draw(land: Land) -> Image {
    let mut px = vec![0; 24 * 24 * 4];
    let mut block = |x: usize, y: usize, w: usize, h: usize, colour: u32| {
        let [_, r, g, b] = colour.to_be_bytes();
        for row in y..y + h {
            for at in x..x + w {
                let i = (row * 24 + at) * 4;
                px[i..i + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    };
    match land {
        Land::Works => {
            block(3, 2, 17, 20, INK);
            block(5, 6, 13, 14, IRON);
            for x in [5, 16] {
                block(x, 6, 2, 14, EDGE);
                block(x, 6, 1, 13, IVORY);
            }
            block(10, 7, 3, 5, GOLD);
            block(10, 8, 1, 4, IVORY);
            block(8, 11, 7, 3, EDGE);
            block(8, 13, 7, 1, SNOW);
            block(8, 15, 7, 3, HOT);
            block(9, 15, 4, 2, IVORY);
            block(4, 3, 15, 4, RED);
            block(4, 3, 15, 1, HOT);
            block(4, 18, 15, 2, BRONZE);
            block(4, 18, 14, 1, GOLD);
            block(19, 6, 1, 6, EDGE);
            block(19, 11, 3, 4, HOT);
            for x in [7, 11, 15] {
                block(x, 5, 2, 1, IVORY);
            }
        }
        Land::Woods => {
            for x in [4, 9, 14, 18] {
                block(x, 5, 2, 14, BRONZE);
            }
            for y in [4, 17] {
                block(2, y, 20, 4, INK);
                block(3, y, 18, 2, BRONZE);
                block(3, y, 18, 1, GOLD);
            }
            for (x, y) in [(3, 6), (9, 5)] {
                block(x, y, 4, 9, INK);
                block(x, y, 4, 7, JADE);
                block(x + 3, y + 3, 2, 3, JADE);
                block(x, y, 4, 2, SNOW);
                block(x, y + 3, 1, 3, ICE);
            }
            block(15, 3, 5, 19, RED);
            block(14, 4, 7, 4, HOT);
            block(15, 8, 1, 13, HOT);
            for y in [15, 18] {
                block(15, y, 5, 1, IVORY);
            }
        }
        Land::Waste => {
            for (x, y) in [(3, 5), (10, 2), (17, 6)] {
                block(x - 1, y, 6, 21 - y, INK);
                block(x, y, 4, 19 - y, BRONZE);
                block(x, y, 2, 18 - y, GOLD);
                block(x, y, 4, 3, HOT);
                block(x, y + 3, 4, 2, IVORY);
                block(x + 1, y - 1, 2, 1, SNOW);
            }
            for y in [12, 18] {
                block(1, y, 22, 4, INK);
                block(2, y, 20, 2, IRON);
                block(2, y, 19, 1, EDGE);
            }
            block(10, 12, 4, 5, RED);
            block(11, 12, 2, 4, HOT);
        }
        Land::City => {
            block(4, 5, 16, 14, INK);
            block(5, 6, 14, 12, IRON);
            block(11, 5, 2, 13, HOT);
            for x in [5, 14] {
                block(x + 1, 3, 4, 18, BRONZE);
                block(x + 2, 1, 2, 4, HOT);
                block(x + 1, 19, 4, 2, SNOW);
                block(x, 5, 6, 2, EDGE);
                block(x, 17, 6, 2, EDGE);
                for y in [8, 11, 14] {
                    block(x, y, 6, 2, GOLD);
                    block(x + 1, y, 2, 1, IVORY);
                }
            }
            block(7, 2, 10, 1, HOT);
        }
        Land::Ice => {
            block(2, 3, 19, 17, INK);
            block(3, 4, 17, 15, IRON);
            for (i, y) in [4, 8, 12, 16].into_iter().enumerate() {
                let x = if i % 2 == 0 { 10 } else { 3 };
                block(x, y, 3, 5, EDGE);
                block(3, y, 10, 3, EDGE);
                block(3, y, 9, 2, ICE);
                block(4, y, 6, 1, SNOW);
            }
            block(6, 17, 2, 5, ICE);
            block(15, 2, 5, 19, BRONZE);
            block(15, 5, 5, 13, JADE);
            block(16, 6, 2, 10, SNOW);
            for y in [3, 18] {
                block(15, y, 5, 1, GOLD);
            }
        }
        Land::Institute => {
            block(2, 3, 20, 15, INK);
            block(3, 4, 18, 13, EDGE);
            block(3, 4, 18, 1, SNOW);
            block(4, 5, 16, 8, INK);
            block(5, 9, 14, 1, LILAC);
            block(8, 9, 2, 3, LILAC);
            block(11, 6, 2, 4, LILAC);
            block(12, 6, 1, 2, SNOW);
            block(5, 14, 3, 2, LILAC);
            block(14, 14, 5, 2, SNOW);
            block(5, 17, 2, 4, IRON);
            block(6, 20, 11, 2, IRON);
            block(15, 17, 2, 4, GOLD);
        }
    }
    raster::image(24, 24, px)
}
