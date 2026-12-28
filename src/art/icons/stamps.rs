//! Two-colour prints kept at the ticket counter. Each little block is cut
//! at sixteen by ten. The blank version is the faint outline in the album.
use super::{Icon, Image, Land, raster};
use crate::{expedition::album::STAMPS, stops::Stop};

pub(super) fn pictures() -> impl Iterator<Item = (Icon, Image)> {
    STAMPS.iter().flat_map(|stamp| {
        [false, true].map(|saved| (Icon::Stamp(stamp.stop, saved), print(stamp.stop, saved)))
    })
}

fn print(stop: Stop, saved: bool) -> Image {
    let rows = block(stop);
    let [ink, paper, shine] = if !saved {
        [0x1b2530, 0x40505a, 0x69767b]
    } else {
        match stop.land() {
            Land::Works => [0x58241d, 0xf5b858, 0xfffcce],
            Land::Woods => [0x173b38, 0x7ad5a3, 0xfffbc1],
            Land::Waste => [0x513824, 0xe3ce94, 0xfffdea],
            Land::City => [0x54223d, 0xef8d94, 0xffefcd],
            Land::Ice => [0x183656, 0x83ccde, 0xfffee4],
            Land::Institute => [0x342551, 0xb5a6e2, 0xffffee],
        }
    };
    let edge = if saved { 0xf6e6c1 } else { 0x55616a };
    let mut dots = Vec::with_capacity(36 * 26 * 4);
    for y in 0..26usize {
        for x in 0..36usize {
            let outer = x.min(35 - x).min(y).min(25 - y);
            if outer == 0 && ((x + 1) % 3 == 0 || y % 3 == 1) {
                dots.extend([0; 4]);
                continue;
            }
            let tone: u32 = if outer < 2 {
                edge
            } else if y == 2 || y == 23 {
                ink
            } else {
                let mark = rows[(y - 3) / 2].as_bytes().get((x - 2) / 2);
                match mark {
                    Some(b'#') => ink,
                    Some(b'o') => shine,
                    _ => paper,
                }
            };
            let [_, r, g, b] = tone.to_be_bytes();
            dots.extend([r, g, b, 255]);
        }
    }
    raster::image(36, 26, dots)
}

fn block(stop: Stop) -> [&'static str; 10] {
    use Stop::*;
    match stop {
        Halt => [
            "..oo...ooo",
            "...o....o",
            "..##...##....oo",
            "..##...##....o",
            ".#########..##",
            ".###ooo###..##",
            ".##o.o.o##..###",
            ".##.ooo.#######",
            ".##ooooo##...##",
            "################",
        ],
        ColdStore => [
            ".ooo........ooo",
            "..o..######..o",
            "...###.oo.###",
            "..##.##..##.##",
            "..#...####...#",
            "..#ooo#oo#ooo#",
            "..##..####..##",
            "...####..####",
            "..oo.######.oo",
            ".ooo..####..ooo",
        ],
        Yard => [
            "....ooo.......o",
            ".#####...#####",
            "##ooo##.##ooo##",
            "#oo#oo#.#oo#oo#",
            "##ooo##.##ooo##",
            ".#####...#####",
            "oooooo###oooooo",
            "###############",
            ".#ooo#...#ooo#",
            "###.###.###.###",
        ],
        Signals => [
            ".o.....#....ooo",
            "......###..##o#",
            "....#######oo##",
            "..##ooo###.##",
            ".###o####",
            ".######.#..###",
            "......#o####o##",
            "..oo..#.#..###",
            "......###....oo",
            "....#######",
        ],
        Pit => [
            ".......###",
            "....###o###",
            "...##..###.#",
            "..##...#.#..#",
            "..#.#####.#.#",
            ".##.#ooo#.###",
            ".##.#####.###",
            ".#..ooooo..##",
            "##..#####...##",
            "###############",
        ],
        Village => [
            ".......o#o",
            ".....oo###o..oo",
            "....####oo##",
            "...oo######oo",
            "..############",
            "....##o##oo#",
            ".oo.#######..oo",
            "...o##.##.##",
            "..####.##.####",
            ".oooooooooooooo",
        ],
        Glasshouse => [
            "..o....oo....o",
            "...##########",
            "..##..####..##",
            ".##..#....#..##",
            "##..#..oo..#..##",
            "################",
            ".#.oo..##..oo.#",
            ".#..##.##.##..#",
            ".#...######...#",
            "################",
        ],
        Timber => [
            "..ooo..###...oo",
            "..oo..#####..o",
            ".#######oo##",
            "#..o#.#o#o#.#",
            "#.o.##..#..##",
            "####o##o#o##o#",
            "#...#..###..#",
            "#oo.#o#o#o#o#",
            "######.###.###",
            ".oo..#######ooo",
        ],
        Lake => [
            "...o.......oo",
            "....#oo....o",
            "....#...##",
            "...#########",
            "..##oo#oo#o##",
            "...#########",
            "###############",
            ".##o###o###o##",
            "..###########.o",
            "ooo..ooo..ooooo",
        ],
        Camp => [
            "..ooo......ooo",
            "....########",
            "..###oooooo###",
            "###oooooooooo##",
            ".##.##.##.##.##",
            "...##########",
            "....#......#",
            ".....##oo##",
            "......####",
            "oooo........ooo",
        ],
        Post => [
            "...ooo....##",
            "...o....##o###",
            ".....###oo##o##",
            "....###o##o##",
            "....#.####",
            ".ooo#..#..#..oo",
            "....#..#...#",
            "...##..#....#",
            "..####.#.....##",
            "################",
        ],
        Express => [
            ".........##...o",
            "........##..oo",
            "..o....###",
            ".##...###..###",
            ".##############",
            "..####oo#######",
            ".....###.",
            "....###....ooo",
            "...###.....oo",
            "oo.............o",
        ],

        Parking => [
            ".......##",
            "......####",
            "..o..##oo##..o",
            "..#..#oooo#..#",
            "###..##oo##..###",
            ".#####.##.#####",
            "...##########",
            ".....######",
            "....##.oo.##",
            "..############",
        ],
        Boulevard => [
            ".....######",
            "...##oooooo#",
            ".o.#o#ooo#o#..o",
            "...#o#o#o#o#",
            "...#o#o#o#o#",
            ".o.#o###o#o#..o",
            ".##############",
            "##o#o#o#o#o#o###",
            ".#ooo#o##o#ooo#",
            ".#####.##.#####",
        ],
        TowerBlock => [
            "..........####",
            "..###....##o##",
            "..#o#...###o###",
            ".####..##o#o#o#",
            ".#o######o#o###",
            ".###oooooo#####",
            "..##o#oo#o##o##",
            "ooo########ooooo",
            ".###.o..o.###",
            "..##.####.##",
        ],
        IceShelf => [
            ".#...........#",
            ".#....ooo....#",
            ".##.........##",
            "..#..#####..#",
            "..###ooooo###",
            "...#oo#o#oo#",
            "..##o##o##o##",
            ".#..#ooooo#..#",
            ".#...##o##...#",
            "oo...o###o...oo",
        ],
        Caravan => [
            "...##..#.##",
            "..#...#.#..###",
            ".#..#..#..#...#",
            "#..#..#..#..#..#",
            "#..#..#..#..#..#",
            "#..#..#..#..#..#",
            ".#..#....o.#..#",
            ".#..#...#o#...#",
            "oooooo.#####.ooo",
            "...ooo.#.#.#.o",
        ],
        DrillCamp => [
            "..############",
            "..#...####...#",
            "..#..#oo.#...#",
            "..#..#..o##..#",
            "..#...##...#.#",
            "..#..#..##...#",
            "..#...##..#..#",
            ".###oo..##oo###",
            "oo..##..#..##.oo",
            "##oo..o##o..oo##",
        ],
        Laboratory => [
            "..oo....oo",
            ".o..##...#..##",
            "...#..###..##..o",
            "..#..#ooo##..#",
            "..#.#ooooo#..#",
            ".###.ooooo#.#",
            "..#..#ooo###..o",
            "..o##.###..###",
            ".....#.o###",
            "..oo..##....oo",
        ],
        Array => [
            "..........o....#",
            "..o.....ooo..##",
            "......#..#..##",
            "...##..##..##",
            "...o###...###",
            ".o...#######",
            "....##.####..o",
            "...###.o.#..ooo",
            "..###....##",
            ".############",
        ],
        Ward => [
            "....o...#..o",
            "...######..oo",
            "..##oooo##..o",
            "..#o.##.o#",
            "..#o.##.o#..oo",
            "..#o....o#.#..#",
            "..#o.##.o#.#..#",
            "..#o.##.o###..#",
            "o.########...##",
            "##############",
        ],
        _ => unreachable!("no district case"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn both_impressions_of_every_stamp_are_distinct() {
        let mut seen = HashSet::new();
        for (icon, image) in pictures() {
            let Icon::Stamp(stop, _) = icon else {
                unreachable!()
            };
            assert!(block(stop).iter().all(|row| row.len() <= 16), "{stop:?}");
            let data = image.data.unwrap();
            assert_eq!(data.len(), 36 * 26 * 4);
            assert!(seen.insert(data), "{stop:?}");
        }
        assert_eq!(seen.len(), 42);
    }
}
