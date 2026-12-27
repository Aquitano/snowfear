//! What this train builds, what the other one carries, and what falls out of both.

use bevy::prelude::*;

use super::{
    models::{CAR, FLOOR},
    palette::*,
    raster::{self, Material, Model, Ramp, Texture, cut, plain, textured},
};
use crate::arms::{Gun, Part};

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
        Gun::Slag => (
            &[
                "....ooooo............",
                "...obbbbbo...ooooooo.",
                "..obrrrrrbooosssssddo",
                "..obrrrrrbsssddddddro",
                "..obbbbbbbdddddddddro",
                "...oooooooooooossddo.",
                "...owwo.obo....ooooo.",
                "...owwo..o...........",
                "...oooo..............",
            ],
            [5.0, 6.0],
        ),
        Gun::Saw => (
            &[
                "............o.o.o....",
                "...........osssso.o..",
                "....oooooosssddssso..",
                "..ooddddddssdoodsssoo",
                "owwwsssssssdoooodssdo",
                "owwwwwddddddddddddddo",
                "owwwooooooooooooooooo",
                ".ooo..owo............",
            ],
            [7.0, 5.0],
        ),
        Gun::Lance => (
            &[
                "..........oooooo...........",
                ".........oiiiiiioo.........",
                "....ooooossssssssssoooo....",
                "ooowwssssddddddddddiiiiiioo",
                "owwwwwwwwwwwwoooooooiiiiiii",
                "owwwooobooooo.......oooooo.",
                ".ooo..ooo..................",
            ],
            [8.0, 4.0],
        ),
        Gun::Arc => (
            &[
                "..............o...o..",
                "...oooooooo..obo.obo.",
                "..osssssssdoobiobbio.",
                "..odiidiidbbbbibbbiio",
                "..odiidiidbbbbibbbiio",
                "..oddddddddoobiobbio.",
                "...owwooooo..obo.obo.",
                "...owwo.......o...o..",
                "...oooo..............",
            ],
            [5.0, 6.0],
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
                b'i' => 0x8fd0e0,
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

// The colours of the icons, each from dark to light. The steel is bluer, since the lamps aboard are yellow.
const BLADE: Ramp = [0x141b22, 0x242f39, 0x3b4956, 0x5c6c7a, 0x8a9ba8];
const TIMBER: Ramp = [0x2a1d17, 0x3a2a20, 0x553e2f, 0x7a5f47, 0x9a7d5e];
const GOLD: Ramp = [0x4b3c2f, 0x6b573f, 0x8d7552, 0xae8547, 0xd9b877];
const BLACK: Ramp = [0x0b0b0d, 0x121114, 0x1d1c20, 0x2b2a2e, 0x3d3b41];
const RUDDY: Ramp = [0x2c1a14, 0x4d2c1e, 0x74432a, 0x9a6238, 0xb57a4c];

const GREY: Material = plain(BLADE).grimy(0.3).rusty(0.08);
const BRIGHT: Material = plain([0x1e2832, 0x384652, 0x586977, 0x8496a4, 0xb6c6d0]).grimy(0.15);
const HANDLE: Material = plain(TIMBER).grimy(0.3);
const GILT: Material = plain(GOLD).grimy(0.2);
const FROST: Material = plain([0x24414e, 0x3f6b7c, 0x6da0b0, 0xa2ccd6, 0xe2f4f6]).grimy(0.0);
const HOLE: Material = plain(BLACK).grimy(0.0);

/// Where one holds a gun that `whole_gun` makes, and where its shots come out: ahead, to the right and up from
/// the hand at the trigger.
pub struct Reach {
    pub fore: [f32; 3],
    pub muzzle: [f32; 3],
    /// How far its grip leans back, in radians.
    pub leans: f32,
    /// Around this its moving part turns, or it is where one takes hold of it.
    pub joint: [f32; 3],
}

pub fn reach_of(gun: Gun) -> Reach {
    let (fore, muzzle, leans, joint) = match gun {
        Gun::Nailer => ([13.0, 0.0, -5.0], [30.0, 0.0, 7.0], 0.3, [8.0, 0.0, -9.0]),
        Gun::Scattergun => ([20.0, 0.0, 0.4], [38.0, 0.0, 6.0], 0.75, [10.0, 0.0, 1.0]),
        Gun::Longarm => ([22.0, 0.0, 0.6], [56.0, 0.0, 6.0], 0.85, [1.0, 7.4, 4.2]),
        Gun::Organ => ([26.0, 0.0, -5.0], [40.0, 0.0, 6.5], 0.3, [12.0, 0.0, -5.0]),
        Gun::Slag => ([20.0, 0.0, -1.0], [36.0, 0.0, 6.0], 0.3, [9.0, 0.0, -6.0]),
        Gun::Saw => ([18.0, 0.0, -1.0], [38.0, 0.0, 6.0], 0.3, [9.0, 0.0, -5.0]),
        Gun::Lance => ([22.0, 0.0, -0.6], [54.0, 0.0, 6.0], 0.3, [10.0, 0.0, -5.0]),
        Gun::Arc => ([18.0, 0.0, -1.0], [42.0, 0.0, 6.0], 0.3, [9.0, 0.0, -5.0]),
    };
    Reach {
        fore,
        muzzle,
        leans,
        joint,
    }
}

impl Model {
    /// A block along x without its four long edges.
    fn beam(self, min: [f32; 3], max: [f32; 3], off: f32, material: Material) -> Self {
        let ([_, left, low], [_, right, high]) = (min, max);
        let edges = [
            cut([0.0, 1.0, 1.0], [0.0, right, high - off]),
            cut([0.0, -1.0, 1.0], [0.0, left, high - off]),
            cut([0.0, 1.0, -1.0], [0.0, right, low + off]),
            cut([0.0, -1.0, -1.0], [0.0, left, low + off]),
        ];
        self.carved(min, max, &edges, material)
    }

    /// A barrel along x with a dark hole at its end.
    fn barrel(self, from: [f32; 3], radius: f32, long: f32) -> Self {
        let [x, y, z] = from;
        self.cylinder(from, 0, radius, long, BRIGHT).cylinder(
            [x + long - 0.4, y, z],
            0,
            radius * 0.62,
            0.8,
            HOLE,
        )
    }
}

/// A wooden grip that leans back, with the trigger before it.
fn pistol_grip() -> Model {
    Model::new()
        .carved(
            [-7.0, -2.3, -13.0],
            [4.0, 2.3, 2.0],
            &[
                cut([1.0, 0.0, -0.35], [2.8, 0.0, 0.0]),
                cut([-1.0, 0.0, 0.35], [-2.6, 0.0, 0.0]),
                cut([0.7, 1.0, -0.25], [2.2, 2.0, 0.0]),
                cut([0.7, -1.0, -0.25], [2.2, -2.0, 0.0]),
                cut([-0.7, 1.0, 0.25], [-2.0, 2.0, 0.0]),
                cut([-0.7, -1.0, 0.25], [-2.0, -2.0, 0.0]),
            ],
            HANDLE,
        )
        .cuboid([3.0, -0.7, -5.0], [9.0, 0.7, -4.0], HOLE)
        .cuboid([8.0, -0.7, -5.0], [9.0, 0.7, 1.0], HOLE)
        .cuboid([4.8, -0.5, -3.4], [5.8, 0.5, 1.0], GREY)
}

/// All of a gun that does not move against the hand. It points along x, with the hand at the origin.
pub fn gun_frame(gun: Gun) -> Model {
    match gun {
        Gun::Nailer => {
            let mut model = pistol_grip()
                .beam([-9.0, -3.4, 1.0], [19.0, 3.4, 5.2], 0.8, GILT)
                .cuboid([-8.6, -3.5, 5.0], [19.4, 3.5, 6.0], HOLE)
                .beam([-9.0, -3.4, 5.8], [17.0, 3.4, 13.4], 2.4, GREY)
                .beam([-5.0, -1.6, 13.0], [13.0, 1.6, 14.4], 0.6, BRIGHT)
                .carved(
                    [16.0, -3.2, 1.6],
                    [27.0, 3.2, 12.6],
                    &[
                        cut([0.5, 0.0, 1.0], [17.0, 0.0, 12.6]),
                        cut([0.4, 1.0, 0.0], [18.0, 3.2, 0.0]),
                        cut([0.4, -1.0, 0.0], [18.0, -3.2, 0.0]),
                        cut([0.35, 0.0, -1.0], [19.0, 0.0, 1.6]),
                    ],
                    BRIGHT,
                )
                .cylinder([26.0, 0.0, 6.4], 0, 1.7, 3.0, GREY)
                .cylinder([28.6, 0.0, 6.4], 0, 0.9, 1.0, EMBERS)
                // What drives the nails sits in the back.
                .cylinder([-10.0, 0.0, 9.0], 0, 2.2, 1.4, GILT)
                .cuboid([20.0, -0.5, 10.0], [21.4, 0.5, 13.4], HOLE);
            for hole in 0..4 {
                let from = hole as f32 * 5.0 - 5.0;
                model = model.cuboid([from, -3.7, 8.0], [from + 2.0, 3.7, 9.6], HOLE);
            }
            model
        }
        Gun::Scattergun => Model::new()
            .capsule([1.0, 0.0, 2.4], [-7.0, 0.0, -4.4], 2.9, HANDLE)
            .capsule([-7.0, 0.0, -4.4], [-12.0, 0.0, -11.0], 3.2, HANDLE)
            .beam([-5.0, -3.4, 0.0], [10.0, 3.4, 9.0], 1.4, GREY)
            .cuboid([1.0, -3.7, 2.6], [5.6, 3.7, 6.4], GILT)
            .cuboid([2.4, -3.9, 3.8], [4.2, 3.9, 5.2], HOLE)
            .carved(
                [-7.4, -2.4, 7.4],
                [-3.4, -0.9, 12.0],
                &[cut([0.8, 0.0, 1.0], [-6.4, 0.0, 12.0])],
                BRIGHT,
            )
            .carved(
                [-7.4, 0.9, 7.4],
                [-3.4, 2.4, 12.0],
                &[cut([0.8, 0.0, 1.0], [-6.4, 0.0, 12.0])],
                BRIGHT,
            )
            .cuboid([0.0, -0.7, -4.6], [8.0, 0.7, -3.6], HOLE)
            .cuboid([7.2, -0.7, -4.6], [8.2, 0.7, 0.6], HOLE)
            .cuboid([3.4, -0.5, -3.2], [4.4, 0.5, 0.6], GREY),
        Gun::Longarm => Model::new()
            .capsule([2.0, 0.0, 1.6], [-7.0, 0.0, -3.4], 2.7, HANDLE)
            .carved(
                [-30.0, -2.4, -12.0],
                [-5.0, 2.4, 3.0],
                &[
                    cut([0.42, 0.0, -1.0], [-6.0, 0.0, -5.4]),
                    cut([-0.16, 0.0, 1.0], [-5.0, 0.0, -0.6]),
                ],
                HANDLE,
            )
            .cuboid([-31.0, -2.4, -12.0], [-30.0, 2.4, 2.0], HOLE)
            .beam([-6.0, -2.8, 0.6], [14.0, 2.8, 7.0], 1.0, GREY)
            .beam([13.0, -2.7, -1.0], [37.0, 2.7, 4.4], 1.2, HANDLE)
            .beam([33.0, -2.9, -1.2], [35.0, 2.9, 7.4], 1.0, GILT)
            .barrel([12.0, 0.0, 5.8], 1.8, 44.0)
            .cuboid([52.6, -0.6, 7.0], [54.4, 0.6, 9.8], HOLE)
            // Low enough to look over it.
            .cuboid([0.0, -0.8, 6.0], [1.8, 0.8, 9.0], HOLE)
            .cuboid([10.0, -0.8, 6.0], [11.8, 0.8, 9.0], HOLE)
            .cylinder([-2.0, 0.0, 10.4], 0, 1.8, 15.0, BRIGHT)
            .cylinder([-4.6, 0.0, 10.4], 0, 2.4, 3.6, GREY)
            .cylinder([12.4, 0.0, 10.4], 0, 2.6, 4.6, GREY)
            .cylinder([-5.0, 0.0, 10.4], 0, 1.7, 0.8, HOLE)
            .cylinder([5.0, 0.0, 12.0], 2, 1.0, 1.4, HOLE)
            .cuboid([1.0, -0.7, -5.2], [9.0, 0.7, -4.2], HOLE)
            .cuboid([8.2, -0.7, -5.2], [9.2, 0.7, 1.0], HOLE)
            .cuboid([4.4, -0.5, -3.8], [5.4, 0.5, 1.0], GREY),
        Gun::Organ => {
            let mut model = pistol_grip()
                .beam([-12.0, -6.0, -0.4], [12.0, 6.0, 14.4], 1.8, GREY)
                .beam([11.0, -6.2, -0.6], [14.0, 6.2, 14.6], 1.8, HOLE)
                // Something burns in there, behind a black frame on both sides and at the back.
                .cuboid([-8.6, -6.3, 3.0], [7.0, 6.3, 11.0], HOLE)
                .cuboid([-7.0, -6.6, 4.4], [5.4, 6.6, 9.6], EMBERS)
                .cuboid([-12.3, -3.6, 4.0], [-11.0, 3.6, 10.6], HOLE)
                .cuboid([-12.6, -2.6, 5.0], [-11.0, 2.6, 6.4], EMBERS)
                .cuboid([-12.6, -2.6, 8.2], [-11.0, 2.6, 9.6], EMBERS)
                .capsule([25.6, 0.0, 0.0], [25.6, 0.0, -9.0], 2.0, plain(RUDDY));
            for (y, z) in [-2.6, 2.6]
                .into_iter()
                .flat_map(|y| [2.0, 6.8, 11.6].map(|z| (y, z)))
            {
                model = model.barrel([13.0, y, z], 2.1, 27.0);
            }
            for band in [20.0, 32.0] {
                model = model.beam([band, -5.2, -0.6], [band + 2.0, 5.2, 14.2], 1.4, HOLE);
            }
            model
        }
        // A ladle with a lid, and a spout that glows.
        Gun::Slag => pistol_grip()
            .beam([-6.0, -4.2, 1.0], [20.0, 4.2, 9.0], 1.4, GREY)
            .cylinder([-11.0, 0.0, 9.0], 0, 7.0, 15.0, plain(RUDDY))
            .cylinder([-12.0, 0.0, 9.0], 0, 5.0, 1.2, HOLE)
            .cuboid([-8.0, -7.3, 7.4], [1.0, 7.3, 10.6], EMBERS)
            .cylinder([-6.0, 0.0, 9.0], 0, 7.4, 1.6, GILT)
            .cylinder([2.0, 0.0, 9.0], 0, 7.4, 1.6, GILT)
            .cylinder([18.0, 0.0, 6.0], 0, 4.2, 12.0, GREY)
            .cylinder([28.0, 0.0, 6.0], 0, 5.4, 7.0, BRIGHT)
            .cylinder([34.4, 0.0, 6.0], 0, 4.0, 0.9, EMBERS),
        // The blade lies flat in a fork and looks out at the front.
        Gun::Saw => pistol_grip()
            .beam([-10.0, -3.6, 1.0], [16.0, 3.6, 8.0], 1.4, GREY)
            .capsule([-9.0, 0.0, 3.0], [-22.0, 0.0, -3.0], 3.0, HANDLE)
            .beam([14.0, -8.4, 2.6], [32.0, -6.0, 6.6], 0.8, GILT)
            .beam([14.0, 6.0, 2.6], [32.0, 8.4, 6.6], 0.8, GILT)
            .beam([12.0, -8.4, 2.0], [16.0, 8.4, 7.4], 1.0, HOLE)
            .cylinder([27.0, 0.0, 5.0], 2, 7.6, 1.2, BRIGHT)
            .cuboid([25.8, -9.6, 5.1], [28.2, 9.6, 6.1], BRIGHT)
            .cuboid([17.4, -1.2, 5.1], [36.6, 1.2, 6.1], BRIGHT)
            .cylinder([27.0, 0.0, 4.4], 2, 2.0, 2.6, HOLE),
        // Frost has grown over the barrel, and what it shoots looks out of it.
        Gun::Lance => pistol_grip()
            .beam([-8.0, -3.0, 1.0], [18.0, 3.0, 8.0], 1.4, GREY)
            .capsule([-8.0, 0.0, 3.0], [-24.0, 0.0, -4.0], 2.8, HANDLE)
            .beam([14.0, -2.8, -0.6], [34.0, 2.8, 4.0], 1.2, HANDLE)
            .barrel([16.0, 0.0, 6.0], 2.4, 26.0)
            .cylinder([-4.0, 0.0, 11.0], 0, 3.0, 18.0, FROST)
            .beam([22.0, -3.4, 2.4], [24.0, 3.4, 9.4], 1.0, GILT)
            .capsule([28.0, 0.0, 8.0], [38.0, 0.0, 8.6], 1.8, FROST)
            .capsule([40.0, 0.0, 6.0], [47.0, 0.0, 6.0], 1.5, FROST)
            .capsule([47.0, 0.0, 6.0], [53.0, 0.0, 6.0], 0.8, FROST),
        // Three coils around a rod, and a fork at its end.
        Gun::Arc => {
            let mut model = pistol_grip()
                .beam([-10.0, -4.4, 1.0], [14.0, 4.4, 11.0], 1.6, GREY)
                .cuboid([-7.0, -4.7, 4.0], [8.0, 4.7, 8.0], FROST)
                .cylinder([13.0, 0.0, 6.0], 0, 1.8, 24.0, BRIGHT)
                .capsule([36.0, -3.4, 6.0], [42.0, -2.0, 6.0], 0.9, BRIGHT)
                .capsule([36.0, 3.4, 6.0], [42.0, 2.0, 6.0], 0.9, BRIGHT)
                .cylinder([35.0, 0.0, 6.0], 0, 4.4, 1.6, HOLE);
            for coil in [16.0, 22.0, 28.0] {
                model = model
                    .cylinder([coil, 0.0, 6.0], 0, 5.0, 3.0, plain(RUDDY))
                    .cylinder([coil + 3.0, 0.0, 6.0], 0, 3.0, 1.0, FROST);
            }
            model
        }
    }
}

/// The part of it that moves when it is loaded: what holds the nails, the barrels, the bolt, the box.
pub fn gun_slide(gun: Gun) -> Model {
    with_slide(Model::new(), gun)
}

fn with_slide(model: Model, gun: Gun) -> Model {
    match gun {
        Gun::Nailer => model
            .capsule([22.0, 0.0, 1.0], [4.0, 0.0, -13.6], 1.7, BRIGHT)
            .capsule([19.6, 0.0, -2.6], [6.6, 0.0, -13.2], 1.0, GILT)
            .cuboid([-5.0, -2.0, -15.0], [6.0, 2.0, -12.6], GREY),
        Gun::Scattergun => model
            .barrel([9.0, -2.5, 6.0], 2.5, 29.0)
            .barrel([9.0, 2.5, 6.0], 2.5, 29.0)
            .cuboid([9.0, -0.9, 6.4], [37.0, 0.9, 8.6], GREY)
            .beam([10.0, -5.2, 2.4], [12.0, 5.2, 8.6], 1.6, HOLE)
            .beam([27.0, -5.2, 2.6], [29.0, 5.2, 8.6], 1.6, HOLE)
            .cylinder([35.6, 0.0, 9.0], 0, 0.9, 1.4, GILT)
            .carved(
                [12.0, -4.0, -1.4],
                [27.0, 4.0, 4.6],
                &[
                    cut([1.0, 0.0, -0.8], [27.0, 0.0, 2.6]),
                    cut([0.0, 1.0, -1.0], [0.0, 4.0, 0.6]),
                    cut([0.0, -1.0, -1.0], [0.0, -4.0, 0.6]),
                ],
                HANDLE,
            ),
        Gun::Longarm => model
            .cylinder([-6.4, 0.0, 5.6], 0, 1.5, 9.0, BRIGHT)
            .capsule([1.0, 2.0, 5.0], [1.0, 6.0, 4.4], 0.9, BRIGHT)
            .ellipsoid([1.0, 7.4, 4.2], [1.7, 1.7, 1.7], BRIGHT),
        Gun::Organ => {
            let mut model = model.beam([7.0, -4.6, -10.0], [17.0, 4.6, 0.4], 0.8, GILT);
            for slot in [8.6, 11.4, 14.2] {
                model = model.cuboid([slot, -4.9, -7.0], [slot + 1.4, 4.9, -2.4], HOLE);
            }
            model
        }
        Gun::Slag => model
            .cylinder([9.0, 0.0, -10.0], 2, 4.4, 10.0, plain(RUDDY))
            .cylinder([9.0, 0.0, -7.0], 2, 4.7, 2.4, EMBERS),
        // Three more blades in a flat box.
        Gun::Saw => [-7.0, -4.6, -2.2].into_iter().fold(
            model.beam([5.0, -4.0, -8.4], [13.0, 4.0, 1.0], 0.8, GREY),
            |model, up| model.cylinder([9.0, 0.0, up], 2, 5.6, 0.8, BRIGHT),
        ),
        Gun::Lance => model
            .beam([6.0, -2.6, -9.0], [14.0, 2.6, 1.0], 0.8, GILT)
            .cuboid([7.6, -2.9, -7.0], [12.4, 2.9, -2.0], FROST),
        Gun::Arc => model
            .cylinder([9.0, 0.0, -9.0], 2, 3.6, 10.0, GILT)
            .cylinder([9.0, 0.0, -6.6], 2, 3.9, 1.4, FROST)
            .cylinder([9.0, 0.0, -3.2], 2, 3.9, 1.4, FROST),
    }
}

/// The same gun as a whole, to be held and turned around.
pub fn whole_gun(gun: Gun) -> Model {
    with_slide(gun_frame(gun), gun)
}

/// What has been fitted to a gun, where it sits on it.
pub fn on_the_gun(gun: Gun, part: Part) -> Model {
    let model = Model::new();
    let [x, _, z] = reach_of(gun).muzzle;
    match part {
        Part::Drum => {
            let ([x, y, z], radius) = match gun {
                Gun::Nailer => ([8.0, -8.0, 1.0], 6.4),
                Gun::Scattergun => ([2.0, -8.4, 4.4], 5.4),
                Gun::Longarm => ([13.0, -7.4, 0.6], 5.0),
                Gun::Organ => ([12.0, -9.6, -3.0], 7.4),
                _ => ([10.0, -8.4, -1.0], 5.4),
            };
            let mut model = model
                .cylinder([x, y - 0.6, z], 1, radius, 6.0, GREY)
                .cylinder([x, y + 1.2, z], 1, radius + 0.5, 1.6, GILT)
                .cylinder([x, y - 1.2, z], 1, 1.8, 7.2, BRIGHT);
            for turn in 0..6 {
                let way = Vec2::from_angle(turn as f32 * std::f32::consts::TAU / 6.0);
                let at = Vec2::new(x, z) + way * radius * 0.64;
                model = model.cylinder([at.x, y - 1.0, at.y], 1, 1.0, 6.8, GILT);
            }
            model
        }
        Part::Hot => {
            let [x, y, z] = match gun {
                Gun::Nailer => [2.0, -4.6, 3.0],
                Gun::Scattergun => [-3.0, -4.6, 5.0],
                Gun::Longarm => [-1.0, -4.0, 3.4],
                Gun::Organ => [8.0, -6.0, -4.6],
                _ => [6.0, -5.2, 0.0],
            };
            [0.0, 2.8, 5.6].into_iter().fold(model, |model, along| {
                model
                    .cylinder([x + along, y, z - 2.4], 2, 1.1, 4.0, GILT)
                    .cylinder([x + along, y, z + 1.6], 2, 0.9, 1.8, EMBERS)
            })
        }
        Part::Barrel => {
            let wide: f32 = match gun {
                Gun::Nailer => 2.4,
                Gun::Longarm => 2.6,
                Gun::Scattergun => 5.4,
                Gun::Organ | Gun::Slag => 6.0,
                Gun::Saw | Gun::Lance | Gun::Arc => 3.0,
            };
            let high = wide.min(3.6);
            model
                .beam(
                    [x - 3.0, -wide, z - high],
                    [x + 1.0, wide, z + high],
                    1.0,
                    GILT,
                )
                .beam(
                    [x + 1.0, -wide + 0.7, z - high + 0.7],
                    [x + 11.0, wide - 0.7, z + high - 0.7],
                    1.2,
                    BRIGHT,
                )
                .cuboid(
                    [x + 10.6, -wide + 1.8, z - high + 1.8],
                    [x + 11.3, wide - 1.8, z + high - 1.8],
                    HOLE,
                )
        }
        Part::Spike => {
            // On the left, where the one who holds the gun sees it past the barrel.
            let aside = match gun {
                Gun::Nailer | Gun::Longarm | Gun::Lance => -3.6,
                Gun::Saw => -9.8,
                _ => -6.6,
            };
            model
                .cuboid(
                    [x - 9.0, aside - 1.3, z - 1.6],
                    [x + 1.0, aside + 1.3, z + 1.2],
                    HANDLE,
                )
                .cuboid(
                    [x + 0.6, aside - 2.4, z - 2.4],
                    [x + 2.0, aside + 2.4, z + 2.6],
                    GILT,
                )
                .carved(
                    [x + 2.0, aside - 0.9, z - 1.8],
                    [x + 19.0, aside + 0.9, z + 1.8],
                    &[
                        cut([0.28, 0.0, 1.0], [x + 8.0, 0.0, z + 1.8]),
                        cut([0.0, 1.0, -0.7], [0.0, aside + 0.9, z - 0.4]),
                        cut([0.0, -1.0, -0.7], [0.0, aside - 0.9, z - 0.4]),
                    ],
                    BRIGHT,
                )
        }
    }
}

/// Whether something that has been fitted goes along with the moving part.
pub fn is_on_the_slide(gun: Gun, part: Part) -> bool {
    match part.place() {
        0 => !matches!(gun, Gun::Scattergun | Gun::Longarm),
        _ => gun == Gun::Scattergun,
    }
}

/// What the other hand puts into a gun that keeps its magazine.
pub fn fresh_rounds(gun: Gun) -> Model {
    let shells = Model::new();
    match gun {
        Gun::Scattergun => [-2.5, 2.5].into_iter().fold(shells, |model, y| {
            model.cylinder([-4.0, y, 0.0], 0, 1.9, 2.4, GILT).cylinder(
                [-1.6, y, 0.0],
                0,
                1.8,
                6.4,
                plain(RED).grimy(0.1),
            )
        }),
        _ => [-3.0, -1.0, 1.0, 3.0]
            .into_iter()
            .fold(shells, |model, z| {
                model.cylinder([-5.0, 0.0, z], 0, 0.95, 7.0, GILT).cylinder(
                    [2.0, 0.0, z],
                    0,
                    0.7,
                    2.2,
                    BRIGHT,
                )
            })
            .cuboid([-5.6, -1.2, -4.2], [-4.2, 1.2, 4.2], GREY),
    }
}

/// The bar, held at the origin and pointing along x, with its claw upwards.
pub fn whole_bar() -> Model {
    let paint = textured(RED_PAINT, Texture::Flaking(BLADE)).grimy(0.2);
    Model::new()
        .capsule([-8.0, 0.0, 0.0], [38.0, 0.0, 0.0], 1.9, GREY)
        .capsule([-6.0, 0.0, 0.0], [32.0, 0.0, 0.0], 2.2, paint)
        // The neck, and two teeth with a gap between them.
        .capsule([38.0, 0.0, 0.0], [43.0, 0.0, 2.8], 2.1, BRIGHT)
        .capsule([43.0, 0.0, 2.8], [44.4, 0.0, 7.6], 2.0, BRIGHT)
        .carved(
            [40.6, -3.0, 6.4],
            [46.4, -0.6, 15.0],
            &[
                cut([-1.0, 0.0, 0.62], [41.0, 0.0, 9.0]),
                cut([0.2, -1.0, 0.3], [44.0, -3.0, 8.0]),
            ],
            BRIGHT,
        )
        .carved(
            [40.6, 0.6, 6.4],
            [46.4, 3.0, 15.0],
            &[
                cut([-1.0, 0.0, 0.62], [41.0, 0.0, 9.0]),
                cut([0.2, 1.0, 0.3], [44.0, 3.0, 8.0]),
            ],
            BRIGHT,
        )
        // The flat end.
        .carved(
            [-14.0, -2.6, -1.2],
            [-7.4, 2.6, 1.2],
            &[
                cut([-0.3, 0.0, 1.0], [-13.0, 0.0, -0.6]),
                cut([-1.0, 0.0, 0.0], [-13.6, 0.0, 0.0]),
            ],
            GREY,
        )
}

/// Red that has been in the cold for years, as light as on the icon.
const RED_PAINT: Ramp = [0x2f1512, 0x4a2522, 0x723c33, 0x96503f, 0xb87058];

/// The drawing of what somebody is about to build, spread out along x.
pub fn spread_drawing() -> Model {
    let paper = textured(
        [0x14323e, 0x1f4a58, 0x2f6a78, 0x4a8d96, 0x86c0be],
        Texture::Plates(6.0, 6.0),
    )
    .grimy(0.1);
    Model::new()
        .cuboid([-9.0, -13.0, 0.0], [9.0, 13.0, 0.8], paper)
        .cylinder([-9.6, -13.0, 0.8], 1, 1.5, 26.0, paper)
        .cylinder([9.6, -13.0, 0.8], 1, 1.5, 26.0, paper)
        .cuboid([-3.0, -7.0, 0.8], [4.0, -6.2, 1.1], plain(PAPER))
        .cuboid([-3.0, 6.0, 0.8], [4.0, 6.8, 1.1], plain(PAPER))
        .cuboid([3.2, -7.0, 0.8], [4.0, 6.8, 1.1], plain(PAPER))
        .cuboid([-3.0, -7.0, 0.8], [-2.2, 6.8, 1.1], plain(PAPER))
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
