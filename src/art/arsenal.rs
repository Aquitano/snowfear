//! What this train builds, what the other one carries, and what falls out of both.

use bevy::prelude::*;

use super::{
    models::{CAR, FLOOR},
    palette::*,
    raster::{self, Material, Model, Texture, cut, plain, textured},
};
use crate::arms::Gun;

const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.35);
const RUSTED: Material = plain(RUST).grimy(0.9).rusty(0.5);
const EMBERS: Material = textured(EMBER, Texture::Glowing);
const DANGER: Material = textured(
    [0x8a0c0c, 0xc81a14, 0xf23a24, 0xff7a4e, 0xffd0a0],
    Texture::Glowing,
);

pub fn press() -> Model {
    Model::new()
        .cuboid([-7.0, -8.0, 0.0], [7.0, 8.0, 12.0], STEEL)
        .cuboid(
            [-8.0, -9.0, 12.0],
            [8.0, 9.0, 14.0],
            plain(BRASS).grimy(0.8),
        )
        .cuboid([-5.0, -7.0, 14.0], [-1.0, -4.0, 32.0], STEEL)
        .cuboid([-5.0, 4.0, 14.0], [-1.0, 7.0, 32.0], STEEL)
        .cuboid([-6.0, -8.0, 30.0], [2.0, 8.0, 35.0], plain(RED).grimy(0.8))
        .cylinder([-1.0, 0.0, 20.0], 2, 2.6, 11.0, plain(IRON))
        .cylinder([-1.0, 0.0, 14.0], 2, 3.4, 3.0, plain(COAL))
        .cylinder([2.0, 0.0, 33.0], 0, 7.0, 2.0, plain(IRON))
        .cylinder([4.0, 0.0, 33.0], 0, 2.0, 1.0, plain(BRASS))
        .cuboid([3.0, -7.0, 14.0], [7.0, 7.0, 16.0], plain(BRASS))
        .shadow([0.0, 0.0], [11.0, 12.0])
        .outlined()
}

pub fn gun_stand() -> Model {
    let mut model = Model::new()
        .cuboid(
            [-7.0, -15.0, 0.0],
            [6.0, 15.0, 13.0],
            plain(DARK_WOOD).grimy(0.8),
        )
        .cuboid(
            [-8.0, -16.0, 13.0],
            [7.0, 16.0, 16.0],
            plain(WOOD).grimy(0.6),
        )
        .cuboid([-7.0, -15.0, 16.0], [-5.0, 15.0, 42.0], plain(DARK_WOOD))
        .cuboid([-7.0, -16.0, 40.0], [-4.0, 16.0, 43.0], STEEL);
    for (y, length) in [(-10.0, 18.0), (-3.0, 21.0), (4.0, 15.0), (11.0, 19.0)] {
        model = model
            .cuboid(
                [-5.0, y - 1.0, 19.0],
                [-3.0, y + 1.0, 19.0 + length],
                plain(IRON),
            )
            .cuboid([-5.0, y - 1.5, 17.0], [-2.0, y + 1.5, 23.0], plain(LEATHER));
    }
    model
        .cuboid(
            [-1.0, -12.0, 16.0],
            [5.0, -5.0, 20.0],
            plain(GREEN).grimy(0.7),
        )
        .capsule([2.0, 2.0, 17.0], [4.0, 11.0, 17.0], 1.0, plain(BRASS))
        .shadow([0.0, 0.0], [11.0, 18.0])
        .outlined()
}

pub fn watchdog() -> Model {
    Model::new()
        .capsule([0.0, 0.0, 14.0], [6.0, 5.0, 0.0], 1.1, plain(IRON))
        .capsule([0.0, 0.0, 14.0], [6.0, -5.0, 0.0], 1.1, plain(IRON))
        .capsule([0.0, 0.0, 14.0], [-7.0, 0.0, 0.0], 1.1, plain(IRON))
        .cylinder([0.0, 0.0, 13.0], 2, 3.5, 4.0, STEEL)
        .cuboid(
            [-6.0, -4.0, 17.0],
            [4.0, 4.0, 24.0],
            plain(OCHRE).grimy(0.8),
        )
        .cylinder([4.0, -1.6, 20.5], 0, 1.3, 8.0, plain(COAL))
        .cylinder([4.0, 1.6, 20.5], 0, 1.3, 8.0, plain(COAL))
        .cuboid([1.0, -1.5, 24.0], [4.5, 1.5, 27.0], plain(COAL))
        .cuboid(
            [4.5, -1.0, 24.6],
            [5.0, 1.0, 26.4],
            textured(COLD_LIGHT, Texture::Glowing),
        )
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

/// An open car: a floor, chains, and what is nailed to it.
pub fn deck_car() -> Model {
    let floor = textured(IRON, Texture::Plates(32.0, 18.0))
        .grimy(1.0)
        .rusty(0.8);
    let edge = textured(RED, Texture::Flaking(IRON)).grimy(0.9);
    let top = FLOOR + 4.0;
    let mut model = Model::new()
        .cuboid(
            [2.0, 2.0, 1.0],
            [58.0, CAR - 2.0, 9.0],
            plain(COAL).snowed(0.25),
        )
        .cuboid([0.0, 0.0, 9.0], [64.0, CAR, FLOOR], floor)
        .cuboid([-3.0, 0.0, 5.0], [0.0, CAR, top], edge)
        .cuboid([64.0, 0.0, 5.0], [67.0, CAR, top], edge)
        .cuboid([24.0, CAR, 5.0], [40.0, CAR + 16.0, FLOOR], floor);
    for (index, y) in [3.0, 27.0, 51.0, 75.0, CAR - 4.0].into_iter().enumerate() {
        let lean = [2.0, -1.5, 3.0, -3.0, 1.0][index];
        for x in [-1.5, 65.5] {
            model = model.capsule(
                [x, y, top],
                [x + if x > 0.0 { 3.0 } else { -3.0 }, y + lean, top + 13.0],
                1.0,
                RUSTED,
            );
        }
    }
    for y in [26.0, CAR - 26.0] {
        model = model
            .cylinder([58.0, y - 11.0, 6.0], 0, 7.0, 6.0, STEEL)
            .cylinder([58.0, y + 11.0, 6.0], 0, 7.0, 6.0, STEEL);
    }
    // Old blood on the boards.
    for (x, y, wide) in [
        (20.0, 40.0, 9.0),
        (28.0, 52.0, 6.0),
        (14.0, 98.0, 11.0),
        (40.0, 118.0, 7.0),
    ] {
        model = model.ellipsoid([x, y, FLOOR - 0.4], [wide, wide * 0.7, 0.9], plain(GORE));
    }
    model
}

pub fn red_lamp() -> Model {
    Model::new()
        .cuboid([-2.5, -2.5, 0.0], [2.5, 2.5, 3.0], STEEL)
        .cylinder([0.0, 0.0, 3.0], 2, 0.9, 19.0, STEEL)
        .cylinder([0.0, 0.0, 21.0], 2, 2.6, 5.5, DANGER)
        .cylinder([0.0, 0.0, 26.5], 2, 3.4, 1.5, plain(COAL))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

pub fn chest(open: bool) -> Model {
    let tin = plain(OCHRE).grimy(0.8).rusty(0.6);
    let mut model = Model::new()
        .cuboid([-6.0, -9.0, 0.0], [6.0, 9.0, 10.0], tin)
        .cuboid([-6.4, -7.0, 0.0], [6.4, -5.0, 10.4], STEEL)
        .cuboid([-6.4, 5.0, 0.0], [6.4, 7.0, 10.4], STEEL);
    model = if open {
        model
            .cuboid([-5.0, -8.0, 9.6], [5.0, 8.0, 10.2], plain(COAL))
            .cuboid([-8.0, -9.0, 9.0], [-6.0, 9.0, 21.0], tin)
    } else {
        model
            .cuboid([-6.6, -9.4, 10.0], [6.6, 9.4, 13.0], tin)
            .cuboid([6.4, -2.0, 6.0], [7.6, 2.0, 11.0], plain(BRASS))
    };
    model.shadow([0.0, 0.0], [10.0, 12.0]).outlined()
}

pub fn coupling_lever() -> Model {
    Model::new()
        .cuboid([-6.0, -4.0, 0.0], [6.0, 4.0, 5.0], STEEL)
        .cuboid([-6.2, -1.5, 1.0], [6.2, 1.5, 5.4], plain(OCHRE))
        .capsule([0.0, 0.0, 5.0], [3.0, 5.0, 25.0], 1.3, plain(IRON))
        .ellipsoid([3.0, 5.0, 26.0], [3.0, 3.0, 3.0], DANGER)
        .shadow([0.0, 0.0], [9.0, 7.0])
        .outlined()
}

pub fn lump() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 3.0], [3.8, 3.2, 3.2], plain(COAL).grimy(0.0))
        .ellipsoid([1.6, 1.6, 4.4], [1.7, 1.7, 1.5], plain(IRON))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

pub fn cog() -> Model {
    let mut model = Model::new().cylinder([0.0, 0.0, 4.0], 0, 3.2, 1.8, plain(BRASS));
    for tooth in 0..6 {
        let way = Vec2::from_angle(tooth as f32 * std::f32::consts::TAU / 6.0) * 3.8;
        model = model.ellipsoid([0.9, way.x, 4.0 + way.y], [1.0, 1.2, 1.2], plain(BRASS));
    }
    model
        .cylinder([1.8, 0.0, 4.0], 0, 1.2, 0.3, plain(COAL))
        .shadow([0.0, 0.0], [5.0, 5.0])
        .outlined()
}

pub fn board() -> Model {
    Model::new()
        .cuboid([-2.0, -6.0, 1.0], [2.0, 6.0, 3.0], plain(WOOD))
        .cuboid([-1.6, -4.0, 3.0], [2.4, 7.0, 5.0], plain(WOOD))
        .shadow([0.0, 0.0], [5.0, 8.0])
        .outlined()
}

pub fn ember() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 3.0], [2.2, 2.2, 2.6], EMBERS)
        .ellipsoid(
            [0.0, 0.0, 6.0],
            [1.0, 1.0, 1.8],
            textured(LAMPLIGHT, Texture::Glowing),
        )
}

pub fn rounds_box() -> Model {
    let mut model = Model::new()
        .cuboid([-3.5, -4.5, 0.0], [3.5, 4.5, 4.5], plain(GREEN))
        .cuboid([-3.7, -4.7, 3.0], [3.7, 4.7, 3.8], plain(OCHRE));
    for y in [-3.0, -1.0, 1.0, 3.0] {
        model = model.cylinder([1.5, y, 4.5], 2, 0.8, 3.0, plain(BRASS));
    }
    model.shadow([0.0, 0.0], [6.0, 7.0]).outlined()
}

pub fn drawing() -> Model {
    let line = textured(MAP_LIGHT, Texture::Glowing);
    Model::new()
        .cylinder([0.0, -6.0, 3.0], 1, 2.2, 12.0, line)
        .cylinder([0.0, -1.0, 3.0], 1, 2.6, 2.0, plain(RED))
        .shadow([0.0, 0.0], [5.0, 8.0])
        .outlined()
}

pub fn stump() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 3.6, 6.0, plain(DARK_WOOD))
        .cylinder([0.0, 0.0, 6.0], 2, 3.0, 0.6, plain(WOOD))
        .ellipsoid(
            [0.0, 0.0, -1.0],
            [7.0, 7.0, 3.0],
            textured(SNOW, Texture::Snow),
        )
}

/// Something small that is being made.
pub fn part() -> Model {
    Model::new()
        .cylinder([-1.5, 0.0, 4.0], 0, 4.0, 3.0, plain(IRON))
        .cylinder([1.5, 0.0, 4.0], 0, 1.6, 4.0, plain(BRASS))
        .outlined()
}

/// Seen from the side with the muzzle to the right, since it turns with the hand that holds it.
/// Returns the place where the hand is.
pub fn gun(gun: Gun) -> (Image, Vec2) {
    let (rows, grip): (&[&str], [f32; 2]) = match gun {
        Gun::Nailer => (
            &[
                ".............ooo..",
                "...ooooooooooosso.",
                "..osssbbssssssddo.",
                "..oddddddddddddo..",
                "...owwoodoooooo...",
                "...owwo.o.........",
                "...owwo...........",
                "....oo............",
            ],
            [5.0, 4.0],
        ),
        Gun::Scattergun => (
            &[
                ".....ooooooooooooooooo",
                "..ooodssssssssssssssso",
                "owwwwdddddddddddddddo.",
                "owwwwwbowwwwwwoooooo..",
                "owwwoooooooooo........",
                ".ooo..................",
            ],
            [7.0, 3.0],
        ),
        Gun::Longarm => (
            &[
                ".........oooooo.............",
                "........obbbbbbo............",
                "....oooooooooooooooooooooooo",
                "ooowwsssssssssssssssssssssso",
                "owwwwwwwwwwwwwwwoooooooooooo",
                "owwwooobooooooooo...........",
                ".ooo..oo....................",
            ],
            [8.0, 4.0],
        ),
        Gun::Organ => (
            &[
                ".........oooooooooooooo",
                "..oooooooosssssssssssso",
                ".obbbbbbodddddddddddddo",
                ".obrrrrbosssssssssssso.",
                ".obbbbbbodddddddddddddo",
                "..owwoooosssssssssssso.",
                "..owwo...ooooooooooooo.",
                "..oooo...obbbo.........",
                ".........obbbo.........",
                "..........ooo..........",
            ],
            [5.0, 5.0],
        ),
    };
    let width = rows[0].len();
    let pixels = rows
        .iter()
        .flat_map(|row| row.bytes())
        .flat_map(|cell| {
            let color: u32 = match cell {
                b'o' => 0x080a10,
                b's' => 0x9aa4a8,
                b'd' => 0x4a545a,
                b'w' => 0x7b6047,
                b'b' => 0xb08a4a,
                b'r' => 0xd04a2a,
                _ => return [0; 4],
            };
            let [_, red, green, blue] = color.to_be_bytes();
            // As high as the hand that holds it.
            [red, green, blue, 249]
        })
        .collect();
    (
        raster::image(width as u32, rows.len() as u32, pixels),
        grip.into(),
    )
}

/// How much smaller than its model a thing is that is held before the eyes. So it has finer paint.
pub const HELD: f32 = 0.5;

/// The same gun to be held and turned around. It points along x, with the hand at the origin.
pub fn whole_gun(gun: Gun) -> Model {
    let wood = plain(WOOD).grimy(0.4);
    let steel = plain(IRON).grimy(0.4).rusty(0.2);
    let bright = plain(HULL).grimy(0.2);
    let brass = plain(BRASS).grimy(0.3);
    let dark = plain(COAL).grimy(0.0);
    let grip = Model::new()
        .carved(
            [-6.0, -2.0, -11.0],
            [4.0, 2.0, 2.0],
            &[
                cut([1.0, 0.0, -0.35], [2.6, 0.0, 0.0]),
                cut([-1.0, 0.0, 0.35], [-2.4, 0.0, 0.0]),
            ],
            wood,
        )
        .cuboid([3.0, -0.6, -4.0], [8.0, 0.6, -3.0], steel)
        .cuboid([7.4, -0.6, -4.0], [8.2, 0.6, 1.0], steel);
    match gun {
        Gun::Nailer => {
            let mut model = grip
                .cuboid([-6.0, -2.6, 1.4], [20.0, 2.6, 6.0], steel)
                .carved(
                    [-5.0, -2.0, 6.0],
                    [21.0, 2.0, 9.4],
                    &[
                        cut([0.0, 1.0, 0.8], [0.0, 2.0, 7.8]),
                        cut([0.0, -1.0, 0.8], [0.0, -2.0, 7.8]),
                    ],
                    bright,
                )
                .cylinder([20.0, 0.0, 6.6], 0, 1.5, 4.0, brass)
                .cylinder([10.0, -2.6, -2.6], 1, 4.6, 5.2, brass)
                .cylinder([10.0, -3.0, -2.6], 1, 2.0, 6.0, steel)
                .cuboid([-4.4, -0.5, 9.2], [-3.0, 0.5, 10.6], steel)
                .cuboid([18.0, -0.4, 9.2], [19.4, 0.4, 10.4], brass);
            for hole in 0..5 {
                let from = hole as f32 * 4.0;
                model = model.cuboid([from, -2.8, 3.0], [from + 2.0, 2.8, 4.6], dark);
            }
            model
        }
        Gun::Scattergun => grip
            .cuboid([-5.0, -2.8, 0.0], [10.0, 2.8, 7.0], brass)
            .cuboid([-4.0, -3.0, 2.0], [6.0, 3.0, 5.0], steel)
            .cylinder([9.0, -2.1, 5.2], 0, 2.1, 28.0, bright)
            .cylinder([9.0, 2.1, 5.2], 0, 2.1, 28.0, bright)
            .cylinder([36.4, -2.1, 5.2], 0, 1.4, 0.8, dark)
            .cylinder([36.4, 2.1, 5.2], 0, 1.4, 0.8, dark)
            .carved(
                [11.0, -3.6, 0.0],
                [27.0, 3.6, 4.4],
                &[cut([1.0, 0.0, -0.8], [27.0, 0.0, 3.0])],
                wood,
            )
            .cuboid([-3.4, -1.8, 7.0], [-1.0, -0.6, 9.4], steel)
            .cuboid([-3.4, 0.6, 7.0], [-1.0, 1.8, 9.4], steel)
            .cuboid([34.0, -0.4, 6.6], [35.4, 0.4, 8.4], brass),
        Gun::Longarm => grip
            .carved(
                [-24.0, -2.0, -8.0],
                [-3.0, 2.0, 4.0],
                &[
                    cut([0.35, 0.0, -1.0], [-3.0, 0.0, -1.0]),
                    cut([-0.2, 0.0, 1.0], [-3.0, 0.0, 4.0]),
                ],
                wood,
            )
            .cuboid([-25.0, -2.0, -8.0], [-24.0, 2.0, 1.0], dark)
            .cuboid([-5.0, -2.2, 1.0], [14.0, 2.2, 6.0], steel)
            .cuboid([13.0, -2.0, 0.6], [36.0, 2.0, 4.6], wood)
            .cuboid([33.0, -2.2, 0.4], [35.0, 2.2, 7.0], brass)
            .cylinder([12.0, 0.0, 5.6], 0, 1.5, 44.0, bright)
            .cylinder([1.0, 2.0, 4.6], 1, 0.7, 5.0, bright)
            .ellipsoid([1.0, 7.4, 4.2], [1.4, 1.4, 1.4], bright)
            // Low enough to look over it.
            .cylinder([-1.0, 0.0, 9.4], 0, 1.5, 14.0, brass)
            .cylinder([-3.0, 0.0, 9.4], 0, 1.9, 3.0, steel)
            .cylinder([12.0, 0.0, 9.4], 0, 2.1, 4.0, steel)
            .cuboid([1.0, -0.6, 5.6], [2.4, 0.6, 9.0], steel)
            .cuboid([10.0, -0.6, 5.6], [11.4, 0.6, 9.0], steel)
            .cuboid([53.0, -0.4, 6.6], [54.4, 0.4, 9.0], brass),
        Gun::Organ => {
            let mut model = grip
                .cuboid([-10.0, -5.0, 0.0], [12.0, 5.0, 13.0], brass)
                .cuboid([-10.6, -3.0, 3.0], [-9.4, 3.0, 9.0], steel)
                .cuboid(
                    [-6.0, -5.3, 4.0],
                    [4.0, 5.3, 9.0],
                    textured(EMBER, Texture::Glowing),
                )
                .cylinder([16.0, 0.0, -8.0], 2, 4.2, 8.0, brass)
                .cuboid([11.0, -5.6, -0.4], [14.0, 5.6, 13.4], steel);
            for (y, z) in [
                (-2.9, 2.8),
                (2.9, 2.8),
                (-2.9, 10.2),
                (2.9, 10.2),
                (0.0, 6.5),
            ] {
                model = model.cylinder([12.0, y, z], 0, 2.0, 26.0, bright).cylinder(
                    [37.6, y, z],
                    0,
                    1.3,
                    0.8,
                    dark,
                );
            }
            model.cuboid([30.0, -5.6, 0.2], [32.0, 5.6, 12.8], steel)
        }
    }
}

/// The bar, held at the origin and pointing along x.
pub fn whole_bar() -> Model {
    let iron = plain(IRON).grimy(0.3).rusty(0.3);
    let paint = textured(RED, Texture::Flaking(IRON));
    let tip = plain(HULL).grimy(0.2);
    Model::new()
        .capsule([-9.0, 0.0, 0.0], [34.0, 0.0, 0.0], 1.8, iron)
        .capsule([6.0, 0.0, 0.0], [24.0, 0.0, 0.0], 1.95, paint)
        .capsule([34.0, 0.0, 0.0], [38.0, 0.0, 2.6], 1.8, iron)
        .capsule([38.0, 0.0, 2.6], [38.6, 0.0, 6.6], 1.7, iron)
        .carved(
            [36.8, -2.2, 6.0],
            [40.4, -0.5, 11.0],
            &[cut([-1.0, 0.0, 0.7], [36.8, 0.0, 8.0])],
            tip,
        )
        .carved(
            [36.8, 0.5, 6.0],
            [40.4, 2.2, 11.0],
            &[cut([-1.0, 0.0, 0.7], [36.8, 0.0, 8.0])],
            tip,
        )
        .carved(
            [-15.0, -2.4, -0.8],
            [-9.0, 2.4, 0.8],
            &[cut([-0.3, 0.0, 1.0], [-15.0, 0.0, 0.0])],
            tip,
        )
}

/// The trace of the bar through the air, an arc on the ground plane.
pub fn slash(direction: u8) -> (Image, Vec2) {
    const HALF: Vec2 = Vec2::new(46.0, 24.0);
    let middle = direction as f32 * std::f32::consts::FRAC_PI_4;
    let mut pixels = Vec::new();
    for row in 0..HALF.y as i32 * 2 {
        for column in 0..HALF.x as i32 * 2 {
            let at = Vec2::new(column as f32, row as f32) + 0.5 - HALF;
            let on_ground = Vec2::new(at.y / 16.0 + at.x / 32.0, at.y / 16.0 - at.x / 32.0);
            let turn = Vec2::from_angle(middle).angle_to(on_ground) / 1.15;
            let bow = 1.0 - turn * turn;
            let inner = 1.3 - 0.42 * bow;
            let inside = turn.abs() < 1.0 && (inner..1.3).contains(&on_ground.length());
            let alpha = if !inside {
                0
            } else if on_ground.length() > 1.18 {
                235
            } else {
                120
            };
            pixels.extend([255, 255, 255, alpha]);
        }
    }
    (
        raster::image(HALF.x as u32 * 2, HALF.y as u32 * 2, pixels),
        HALF,
    )
}
