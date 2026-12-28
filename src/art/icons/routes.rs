//! Little enamel badges stamped on the route board. Draw them at sign size to keep
//! the stove pipes, snow caps and orbital tracks exactly one pixel across.

use super::{Icon, Image, Land, raster};

fn plate(rows: [&str; 14], paint: u32, shade: u32, trim: u32) -> Image {
    let mut pixels = Vec::with_capacity(14 * 14 * 4);
    for row in rows {
        assert_eq!(row.len(), 14);
        for mark in row.bytes() {
            let color = match mark {
                b'.' => {
                    pixels.extend([0; 4]);
                    continue;
                }
                b'o' => 0xfff7db,
                b'_' => 0x3e4959,
                b'+' => 0xb7c7d7,
                b'#' => paint,
                b'=' => shade,
                b'x' => trim,
                _ => unreachable!("missing sign paint"),
            };
            let [_, r, g, b] = color.to_be_bytes();
            pixels.extend([r, g, b, 255]);
        }
    }
    raster::image(14, 14, pixels)
}

pub(super) fn badges() -> impl Iterator<Item = (Icon, Image)> {
    [
        (
            Icon::Reactor,
            plate(
                [
                    "..............",
                    "...._._._.....",
                    "....o.#.o.....",
                    "..._o_#_o_....",
                    "...#=====#....",
                    "..+#xxxxx#+...",
                    ".+x.#####.x+..",
                    ".+x.#o#o#.x+..",
                    "+#x.#o#o#.x#+.",
                    "x#x.#o#o#.x#x.",
                    "x#x##o#o##x#x.",
                    "x#x=#####=x#x.",
                    "..#=======#...",
                    "...#######....",
                ],
                0x68d8f6,
                0x326896,
                0xf5844e,
            ),
        ),
        (
            Icon::District(Land::Works),
            plate(
                [
                    ".......o...o..",
                    "....o.=...=...",
                    ".....=...=....",
                    "....##..##....",
                    "....xo..xo....",
                    "....x=..x=....",
                    "....x=..x=....",
                    "..._#=__#=_...",
                    "..x#x#x#x#x...",
                    "._#=#=#=#=#_..",
                    ".o###ooo###o..",
                    ".=x=x._.x=x=..",
                    ".=x=x...x=x=..",
                    "=============.",
                ],
                0xffae52,
                0xbc5939,
                0xff6643,
            ),
        ),
        (
            Icon::District(Land::Woods),
            plate(
                [
                    ".....o........",
                    "....ooo.......",
                    "...ooo#..o....",
                    "....##..oo#...",
                    "...o###..##...",
                    "..o####.o##=..",
                    "...###=o###==.",
                    "..o####.##==..",
                    ".o####=##.#==.",
                    "...##==.o##==.",
                    "..o##==..x....",
                    ".o###===.x.oo.",
                    "....x..oooo#..",
                    ".oooooo###=...",
                ],
                0x76dcab,
                0x33827b,
                0xf7ac69,
            ),
        ),
        (
            Icon::District(Land::Waste),
            plate(
                [
                    "..............",
                    "...........o..",
                    "..........=o..",
                    "...ooooooo....",
                    "..oo#xx#ooo...",
                    ".o##xx####x#=.",
                    "o###xx####=xx=",
                    "o###xx####=xx=",
                    ".#=##x####x#=.",
                    "..#==x####=...",
                    "...=======....",
                    "....=...=..#=.",
                    "....#ooo#=#o..",
                    ".....====..=..",
                ],
                0xf4be66,
                0xa5684c,
                0xfa6743,
            ),
        ),
        (
            Icon::District(Land::City),
            plate(
                [
                    "......o.......",
                    "......x.......",
                    ".....ox#......",
                    ".....#=#......",
                    "....o###=.....",
                    "....=#x#=.....",
                    "..#.o#x#=#....",
                    ".o#==#x#=##=..",
                    ".ox#=#x#=#x=..",
                    ".ox#=###=#x=..",
                    ".ox#xxxxx#x=..",
                    ".=##=oxo=##=..",
                    ".=##=.x.=##=..",
                    "=###########=.",
                ],
                0xfd8792,
                0x9b4979,
                0xfada84,
            ),
        ),
        (
            Icon::District(Land::Ice),
            plate(
                [
                    "...........x..",
                    "..........xox.",
                    ".....o.....x..",
                    "....oo#.......",
                    "....o##.......",
                    ".o.o###=..o...",
                    ".oooo##=.oo#..",
                    "o####o##oo##=.",
                    "o##==###o###=.",
                    "###==###=#===.",
                    "##==##===#===.",
                    ".===========..",
                    ".oo#####ooo...",
                    "...======.....",
                ],
                0x8ae0fb,
                0x4788ca,
                0xf2be78,
            ),
        ),
        (
            Icon::District(Land::Institute),
            plate(
                [
                    "..#...oo..#...",
                    "..=ooo##oo=...",
                    "..o#..=..o#...",
                    ".o..#.=.#.o#..",
                    ".o...#.#...o..",
                    "o==.oxxx...o#.",
                    "#..#xoxx#..o#.",
                    "o...xxx#.==o#.",
                    ".o..#.#...o#..",
                    ".oo#..=#.o#...",
                    "..=#oo##o#=...",
                    ".#...oo....#..",
                    "....####=.....",
                    "...#=====#....",
                ],
                0xcc9bfd,
                0x7957cb,
                0xfdb157,
            ),
        ),
    ]
    .into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::UVec2;

    #[test]
    fn one_enamel_badge_per_destination() {
        let board: Vec<_> = badges().collect();
        for route in Land::ALL
            .map(Icon::District)
            .into_iter()
            .chain([Icon::Reactor])
        {
            let matches: Vec<_> = board.iter().filter(|(icon, _)| *icon == route).collect();
            assert_eq!(matches.len(), 1);
            assert_eq!(matches[0].1.size(), UVec2::splat(14));
        }
    }
}
