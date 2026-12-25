//! What makes each car of the train a place of its own: its walls, its stations, what hangs and stands
//! there, and the ice over all of it.

use bevy::prelude::*;

use super::{
    models::{CAR, FLOOR},
    palette::*,
    raster::{self, Material, Model, Ramp, Texture, clouds, mix, plain, textured, tone},
};
use crate::{fire::Heat, train::Compartment};

const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.3);
/// Enamel that was white once.
const ENAMEL: Material = plain(PALE).grimy(0.7).rusty(0.15);
const HOT: Material = textured(EMBER, Texture::Glowing);

/// What the walls and the floor of a car are made of.
pub struct Lining {
    pub floor: Material,
    pub carpet: Material,
    /// Below the windows, and between and above them.
    pub lower: Material,
    pub upper: Material,
    pub frame: Material,
}

pub fn lining(car: Compartment) -> Lining {
    let frame = plain(IRON).grimy(0.8).rusty(0.35);
    match car {
        Compartment::Living => Lining {
            floor: textured(IRON, Texture::Plates(24.0, 16.0))
                .grimy(1.0)
                .rusty(0.4),
            carpet: textured(TEAL, Texture::Planks(1, 6.0)).grimy(1.0),
            lower: textured(LINING, Texture::Plates(17.0, 23.0))
                .grimy(1.0)
                .rusty(0.3),
            upper: textured(LINING, Texture::Plates(17.0, 23.0))
                .grimy(1.0)
                .rusty(0.3),
            frame,
        },
        // Tiles that can be washed down, green up to the sill.
        Compartment::Infirmary => Lining {
            floor: textured(PANEL, Texture::Plates(8.0, 8.0)).grimy(0.9),
            carpet: textured(LINEN, Texture::Plates(8.0, 8.0)).grimy(1.0),
            lower: textured(TEAL, Texture::Plates(8.0, 6.0)).grimy(0.7),
            upper: textured(PALE, Texture::Plates(17.0, 23.0))
                .grimy(0.9)
                .rusty(0.1),
            frame: plain(PALE).grimy(0.9).rusty(0.2),
        },
        Compartment::Armoury => Lining {
            floor: textured(HULL, Texture::Plates(16.0, 16.0))
                .grimy(0.9)
                .rusty(0.25),
            carpet: textured(RUBBER, Texture::Folds(4.0)).grimy(0.6),
            lower: textured(GREEN, Texture::Plates(17.0, 11.0))
                .grimy(0.9)
                .rusty(0.35),
            upper: textured(HULL, Texture::Plates(17.0, 23.0))
                .grimy(0.8)
                .rusty(0.35),
            frame,
        },
        Compartment::Foundry => Lining {
            floor: textured(STONE, Texture::Plates(16.0, 12.0)).grimy(1.0),
            carpet: textured(IRON, Texture::Folds(3.0)).grimy(1.0).rusty(0.7),
            lower: textured(BRICK, Texture::Bricks).grimy(1.0),
            upper: textured(IRON, Texture::Plates(17.0, 12.0))
                .grimy(1.0)
                .rusty(0.7),
            frame: plain(RUST).grimy(1.0).rusty(0.5),
        },
    }
}

/// What is painted on the walls of a car, or hangs there for good.
pub fn dress(model: Model, car: Compartment) -> Model {
    let sill = FLOOR + 22.0;
    match car {
        Compartment::Living => model,
        Compartment::Infirmary => {
            let curtain = textured(LINEN, Texture::Folds(3.0)).grimy(0.8);
            // A curtain in the window over the bed, and the cross above it.
            let model = model
                .cylinder(
                    [0.8, 8.0, FLOOR + 43.0],
                    1,
                    0.8,
                    60.0,
                    plain(BRASS).grimy(0.8),
                )
                .cuboid([0.2, 9.0, FLOOR + 15.0], [1.6, 20.0, FLOOR + 42.0], curtain)
                .cuboid(
                    [0.2, 58.0, FLOOR + 15.0],
                    [1.6, 66.0, FLOOR + 42.0],
                    curtain,
                );
            cross(model, [1.0, 38.0, FLOOR + 33.0], 5.0)
        }
        Compartment::Armoury => {
            let stripe = textured(OCHRE, Texture::Flaking(HULL)).grimy(0.8);
            let model = model
                .cuboid([0.0, 0.0, sill - 5.0], [0.4, CAR, sill - 1.0], stripe)
                .cuboid([14.0, 0.0, FLOOR], [16.0, CAR, FLOOR + 0.4], stripe)
                .cuboid([48.0, 0.0, FLOOR], [50.0, CAR, FLOOR + 0.4], stripe);
            // Shells on a shelf over the windows.
            (0..9).fold(
                model.cuboid([0.0, 58.0, FLOOR + 43.0], [4.0, 100.0, FLOOR + 44.2], STEEL),
                |model, shell| {
                    let y = 61.0 + shell as f32 * 4.4;
                    model
                        .cylinder([2.0, y, FLOOR + 44.0], 2, 1.5, 5.0, plain(BRASS))
                        .cylinder([2.0, y, FLOOR + 49.0], 2, 1.0, 1.8, plain(RUST))
                },
            )
        }
        Compartment::Foundry => {
            // A channel for what is poured, from the forge to the moulds.
            let mut model = model
                .cuboid(
                    [38.0, 14.0, FLOOR],
                    [43.0, CAR - 10.0, FLOOR + 0.8],
                    plain(COAL).grimy(1.0),
                )
                .cuboid(
                    [39.5, 16.0, FLOOR],
                    [41.5, CAR - 12.0, FLOOR + 1.0],
                    plain(RUST),
                );
            for (y, length) in [(52.0, 20.0), (60.0, 28.0), (96.0, 16.0)] {
                model = model
                    .capsule(
                        [3.0, y, FLOOR + 47.0],
                        [3.0, y, FLOOR + 47.0 - length],
                        0.7,
                        plain(IRON),
                    )
                    .ellipsoid(
                        [3.4, y + 0.6, FLOOR + 45.5 - length],
                        [1.4, 2.0, 2.0],
                        plain(RUST),
                    );
            }
            model
        }
    }
}

/// A red cross on a white field that faces the car from its far wall. `at` is its middle.
fn cross(model: Model, at: [f32; 3], half: f32) -> Model {
    let [x, y, z] = at;
    let thin = half * 0.34;
    model
        .cuboid(
            [x, y - half - 1.5, z - half - 1.5],
            [x + 0.4, y + half + 1.5, z + half + 1.5],
            ENAMEL,
        )
        .cuboid(
            [x + 0.4, y - thin, z - half],
            [x + 0.8, y + thin, z + half],
            plain(RED).grimy(0.0),
        )
        .cuboid(
            [x + 0.4, y - half, z - thin],
            [x + 0.8, y + half, z + thin],
            plain(RED).grimy(0.0),
        )
}

/// Ribs under the windows, with the pipe that feeds them. Lit up it is what a won car lives on.
pub fn radiator(is_hot: bool) -> Model {
    let rib = |index: usize| match (is_hot, index % 2) {
        (false, _) => STEEL,
        (true, 0) => textured(EMBER, Texture::Glowing),
        (true, _) => plain([EMBER[0], EMBER[0], EMBER[1], EMBER[2], EMBER[3]]),
    };
    let pipe = if is_hot {
        plain(RUST)
    } else {
        plain(IRON).grimy(0.6)
    };
    let mut model = Model::new()
        .cylinder([2.5, 15.0, 2.0], 2, 1.3, 46.0, pipe)
        .cylinder([2.5, -13.0, 4.0], 1, 1.3, 28.0, pipe)
        .cylinder([2.5, -13.0, 18.5], 1, 1.3, 26.0, pipe);
    for index in 0..8 {
        let y = -12.0 + index as f32 * 3.4;
        model = model
            .cylinder([2.8, y, 2.5], 2, 1.7, 17.5, rib(index))
            .ellipsoid([2.8, y, 20.0], [1.7, 1.7, 1.2], rib(index));
    }
    model
        .cylinder([3.0, 15.0, 22.0], 0, 3.2, 1.4, plain(RED))
        .cylinder([4.4, 15.0, 22.0], 0, 1.0, 0.8, plain(BRASS))
        .outlined()
}

/// The switch of one car: its sign, a lever, and a lamp that tells how the car stands.
pub fn car_switch(car: Compartment, heat: Heat) -> Model {
    let lamp = match heat {
        Heat::Sealed => plain(COAL),
        Heat::Frozen => textured(ICE, Texture::Glowing),
        Heat::Thawing => textured(OCHRE, Texture::Glowing),
        Heat::Warm => HOT,
    };
    let is_on = matches!(heat, Heat::Thawing | Heat::Warm);
    let lever = if is_on { 35.5 } else { 28.5 };
    let mut model = Model::new()
        .cuboid(
            [-3.0, 0.0, 21.0],
            [3.0, 1.6, 46.0],
            plain(HULL).grimy(0.7).rusty(0.2),
        )
        .cuboid([-1.0, 1.6, 27.5], [1.0, 2.0, 36.5], plain(COAL))
        .cuboid([-2.4, 2.0, lever - 1.3], [2.4, 4.4, lever + 1.3], {
            if is_on { plain(BRASS) } else { plain(IRON) }
        })
        .cuboid([-2.6, 1.6, 38.6], [2.6, 2.2, 44.4], plain(BRASS).grimy(0.4))
        .cuboid([-1.8, 2.2, 39.4], [1.8, 3.4, 43.6], lamp);
    let paint = |ramp: Ramp| plain(ramp).grimy(0.0);
    model = match car {
        Compartment::Living => model,
        Compartment::Infirmary => model
            .cuboid([-2.4, 1.6, 21.6], [2.4, 2.0, 26.6], paint(PALE))
            .cuboid([-0.7, 2.0, 22.0], [0.7, 2.4, 26.2], paint(RED))
            .cuboid([-2.0, 2.0, 23.4], [2.0, 2.4, 24.8], paint(RED)),
        Compartment::Armoury => model
            .cuboid([-2.4, 1.6, 21.6], [2.4, 2.0, 26.6], paint(GREEN))
            .cuboid([-1.0, 2.0, 22.0], [1.0, 2.6, 25.0], paint(BRASS))
            .cuboid([-0.6, 2.0, 25.0], [0.6, 2.6, 26.4], paint(RUST)),
        Compartment::Foundry => model
            .cuboid([-2.4, 1.6, 21.6], [2.4, 2.0, 26.6], paint(COAL))
            .cuboid([-1.6, 2.0, 22.0], [1.6, 2.4, 24.0], paint(EMBER))
            .cuboid([-0.7, 2.0, 24.0], [0.7, 2.4, 26.2], paint(EMBER)),
    };
    if heat == Heat::Sealed {
        model = model
            .ellipsoid([0.0, 1.6, 46.0], [3.6, 1.8, 1.8], plain(SNOW))
            .capsule([-1.8, 2.0, 45.0], [-1.8, 2.0, 39.0], 0.8, plain(SNOW))
            .capsule([1.6, 2.0, 45.0], [1.6, 2.0, 41.0], 0.7, plain(SNOW));
    }
    model.outlined()
}

/// An iron bed with clean sheets, the heat in a coil below it, and a bottle on a hook.
pub fn sickbed() -> Model {
    let blanket = textured(DENIM, Texture::Planks(1, 5.0)).grimy(0.4);
    let mut model = Model::new();
    for (x, y) in [(-6.5, -14.5), (6.5, -14.5), (-6.5, 14.5), (6.5, 14.5)] {
        model = model.cuboid([x - 1.0, y - 1.0, 0.0], [x + 1.0, y + 1.0, 13.0], ENAMEL);
    }
    for y in [-9.0, -4.0, 1.0, 6.0] {
        model = model.capsule([-5.0, y, 4.0], [5.0, y, 4.0], 1.1, plain(RUST));
    }
    model = model
        .cuboid([-7.5, -15.0, 7.0], [7.5, 15.0, 9.5], ENAMEL)
        .cuboid(
            [-7.0, -14.0, 9.5],
            [7.0, 14.0, 13.5],
            plain(LINEN).grimy(0.3),
        )
        .cuboid([-7.4, -3.0, 10.5], [7.4, 14.2, 14.5], blanket)
        .cuboid(
            [-7.5, -6.0, 11.0],
            [7.5, -3.0, 14.8],
            plain(PALE).grimy(0.2),
        )
        .cuboid(
            [-5.5, -13.5, 13.0],
            [5.5, -7.5, 16.5],
            plain(PALE).grimy(0.2),
        )
        // The headboard with its sign.
        .cuboid([-8.0, -16.0, 0.0], [8.0, -14.5, 27.0], ENAMEL)
        .cuboid(
            [-1.6, -14.5, 17.5],
            [1.6, -14.1, 26.0],
            plain(RED).grimy(0.0),
        )
        .cuboid(
            [-4.4, -14.5, 20.2],
            [4.4, -14.1, 23.3],
            plain(RED).grimy(0.0),
        )
        .cuboid([-8.0, 14.5, 0.0], [8.0, 16.0, 17.0], ENAMEL)
        .cuboid([-5.5, 16.0, 4.0], [5.5, 16.2, 14.0], plain(TEAL).grimy(0.6));
    model
        .capsule([-6.5, 12.0, 14.0], [-6.5, 12.0, 45.0], 0.7, STEEL)
        .capsule([-6.5, 12.0, 45.0], [-3.0, 12.0, 45.0], 0.7, STEEL)
        .cylinder([-3.0, 12.0, 35.0], 2, 2.0, 8.0, plain(RED).grimy(0.0))
        .cylinder([-3.0, 12.0, 43.0], 2, 0.9, 1.6, plain(BRASS))
        .outlined()
}

/// Two shelves on wheels.
pub fn trolley() -> Model {
    let mut model = Model::new();
    for (x, y) in [(-5.0, -6.0), (5.0, -6.0), (-5.0, 6.0), (5.0, 6.0)] {
        model = model
            .capsule([x, y, 2.0], [x, y, 18.0], 0.8, ENAMEL)
            .cylinder([x - 0.8, y, 1.5], 0, 1.5, 1.6, plain(COAL));
    }
    model
        .cuboid([-6.0, -7.0, 5.0], [6.0, 7.0, 6.5], ENAMEL)
        .cuboid([-6.0, -7.0, 14.0], [6.0, 7.0, 15.5], ENAMEL)
        .cylinder([-2.0, -4.0, 6.5], 2, 1.8, 4.0, plain(GREEN))
        .cylinder([2.0, 0.0, 6.5], 2, 1.5, 5.0, plain(BRASS))
        .cuboid([-3.0, 3.0, 6.5], [4.0, 6.0, 9.0], plain(LINEN).grimy(0.2))
        .cylinder([-3.5, 4.5, 15.5], 2, 1.2, 4.5, plain(TEAL))
        .cylinder([-3.5, 4.5, 20.0], 2, 0.6, 1.2, plain(LINEN))
        .shadow([0.0, 0.0], [9.0, 10.0])
        .outlined()
}

/// White, with glass doors, and rows of bottles behind them.
pub fn cabinet() -> Model {
    let mut model = Model::new()
        .cuboid([-7.5, -7.5, 0.0], [5.0, 7.5, 42.0], ENAMEL)
        .cuboid([5.0, -6.5, 14.0], [5.3, 6.5, 33.0], plain(COAL));
    let bottles = [GREEN, BRASS, TEAL, RED, GLASS, OCHRE, LINEN, GREEN];
    for (index, ramp) in bottles.into_iter().enumerate() {
        let (row, place) = (index / 4, index % 4);
        let (y, z) = (-4.8 + place as f32 * 3.2, 15.5 + row as f32 * 9.5);
        let high = 4.5 + ((index * 5) % 3) as f32;
        model = model.cuboid(
            [5.3, y - 1.1, z],
            [5.9, y + 1.1, z + high],
            plain(ramp).grimy(0.0),
        );
    }
    model
        .cuboid([5.0, -6.5, 14.0], [6.2, 6.5, 15.2], ENAMEL)
        .cuboid([5.0, -6.5, 23.4], [6.2, 6.5, 24.6], ENAMEL)
        .cuboid([5.0, -0.6, 14.0], [6.6, 0.6, 33.0], ENAMEL)
        .cuboid([5.0, -6.5, 2.0], [5.6, -0.5, 12.0], ENAMEL)
        .cuboid([5.0, 0.5, 2.0], [5.6, 6.5, 12.0], ENAMEL)
        .cuboid([5.6, -1.6, 6.0], [6.4, -0.9, 9.0], plain(BRASS))
        .cuboid([5.6, 0.9, 6.0], [6.4, 1.6, 9.0], plain(BRASS))
        .cuboid([5.0, -1.2, 34.0], [5.6, 1.2, 41.0], plain(RED).grimy(0.0))
        .cuboid([5.0, -3.6, 36.4], [5.6, 3.6, 38.6], plain(RED).grimy(0.0))
        .shadow([0.0, 0.0], [10.0, 10.0])
        .outlined()
}

pub fn coat_stand() -> Model {
    Model::new()
        .cuboid([-5.0, -1.2, 0.0], [5.0, 1.2, 2.0], plain(DARK_WOOD))
        .cuboid([-1.2, -5.0, 0.0], [1.2, 5.0, 2.0], plain(DARK_WOOD))
        .capsule([0.0, 0.0, 2.0], [0.0, 0.0, 34.0], 1.2, plain(DARK_WOOD))
        .capsule([0.0, -6.0, 28.0], [0.0, 6.0, 28.0], 1.0, plain(WOOD))
        .ellipsoid([0.0, 0.0, 35.0], [2.0, 2.0, 2.4], plain(WOOD))
        .shadow([0.0, 0.0], [7.0, 7.0])
        .outlined()
}

/// Quilted, with plates sewn into it. It hangs as high as on its stand.
pub fn padded_coat() -> Model {
    let quilt = textured(OCHRE, Texture::Planks(2, 4.0)).grimy(0.4);
    let mut model = Model::new()
        .cuboid([-3.6, -5.4, 9.0], [3.6, 5.4, 28.0], quilt)
        .cuboid([-4.0, -6.0, 8.0], [4.0, 6.0, 12.0], quilt)
        .capsule([0.0, -6.0, 26.0], [1.6, -8.0, 14.0], 2.3, quilt)
        .capsule([0.0, 6.0, 26.0], [1.6, 8.0, 14.0], 2.3, quilt)
        .ellipsoid([0.0, 0.0, 28.6], [4.2, 5.6, 2.6], plain(LINEN))
        .cuboid([-3.8, -5.6, 16.6], [3.9, 5.6, 18.6], plain(LEATHER))
        .cuboid([3.8, -1.2, 16.2], [4.4, 1.2, 19.0], plain(BRASS));
    // The plates over chest and belly.
    for (y, z) in [(-2.8, 20.0), (2.8, 20.0), (-2.8, 12.4), (2.8, 12.4)] {
        model = model.cuboid(
            [3.6, y - 2.1, z],
            [4.4, y + 2.1, z + if z > 15.0 { 6.0 } else { 3.6 }],
            plain(IRON).grimy(0.3).rusty(0.2),
        );
    }
    model.outlined()
}

/// Long guns on a board, one over the other, and boxes of rounds below.
pub fn gun_rack() -> Model {
    let board = textured(DARK_WOOD, Texture::Planks(2, 5.0)).grimy(0.6);
    let mut model = Model::new()
        .cuboid([-6.4, -15.5, 0.0], [-4.4, 15.5, 47.0], board)
        .cuboid([-6.4, -15.5, 0.0], [3.0, 15.5, 2.0], STEEL)
        .cuboid([-6.4, -15.5, 11.0], [3.0, 15.5, 12.4], STEEL);
    for (index, y) in [-11.0, -3.6, 3.8, 11.2].into_iter().enumerate() {
        let ramp = [GREEN, OCHRE, GREEN, RED][index];
        model = model
            .cuboid(
                [-3.6, y - 3.0, 2.0],
                [2.4, y + 3.0, 8.0],
                plain(ramp).grimy(0.7),
            )
            .cuboid([2.4, y - 1.4, 4.0], [2.8, y + 1.4, 6.0], plain(LINEN));
    }
    for (z, length, stock) in [(17.0, 22.0, WOOD), (24.0, 25.0, RUST), (31.0, 18.0, WOOD)] {
        model = model
            .capsule(
                [-2.6, 12.0, z],
                [-2.6, 12.0 - length, z + 2.0],
                1.0,
                plain(IRON).grimy(0.2),
            )
            .cuboid(
                [-3.6, 5.0, z - 1.8],
                [-1.4, 14.0, z + 1.2],
                plain(stock).grimy(0.3),
            )
            .cuboid(
                [-3.4, 0.0, z - 2.6],
                [-1.8, 3.4, z + 2.4],
                plain(BRASS).grimy(0.4),
            )
            .cuboid([-4.4, -9.0, z - 1.4], [-0.6, -7.8, z + 3.4], plain(LEATHER))
            .cuboid([-4.4, 9.4, z - 2.2], [-0.6, 10.6, z + 2.6], plain(LEATHER));
    }
    model
        .cuboid([-6.6, -15.5, 38.0], [0.0, 15.5, 39.4], STEEL)
        .cylinder([-2.6, -10.0, 39.4], 2, 2.6, 6.0, plain(GREEN))
        .cylinder([-2.6, -3.0, 39.4], 2, 2.6, 6.0, plain(GREEN))
        .cuboid(
            [-5.0, 3.0, 39.4],
            [0.0, 12.0, 44.0],
            plain(OCHRE).grimy(0.6),
        )
        .outlined()
}

/// A hearth of brick under a hood, bellows beside it, and a chimney through the roof.
pub fn forge(burns: bool) -> Model {
    let brick = textured(BRICK, Texture::Bricks).grimy(0.8);
    let hood = plain(IRON).grimy(0.9).rusty(0.6);
    let bed = if burns { HOT } else { plain(COAL) };
    let mut model = Model::new()
        .cuboid([-15.5, -14.0, 0.0], [9.0, 9.0, 16.0], brick)
        .cuboid(
            [-15.5, -15.0, 16.0],
            [10.0, 10.0, 18.0],
            plain(STONE).grimy(0.8),
        )
        .cuboid([-12.0, -11.0, 18.0], [6.5, 6.0, 19.0], plain(COAL))
        .ellipsoid([-3.0, -2.5, 18.0], [7.5, 6.5, 4.0], bed)
        .ellipsoid([2.6, 2.4, 18.0], [2.6, 2.6, 3.0], plain(COAL))
        .ellipsoid([-8.0, -7.0, 18.0], [3.0, 3.0, 3.4], plain(COAL))
        // An arch in front, where the ash comes out.
        .cuboid([9.0, -7.0, 3.0], [9.4, 3.0, 11.0], plain(COAL))
        .cuboid([9.4, -7.0, 3.0], [9.8, 3.0, 5.0], bed);
    for (x, y) in [(8.5, 8.5), (8.5, -13.5)] {
        model = model.cuboid([x - 1.0, y - 1.0, 18.0], [x + 1.0, y + 1.0, 36.0], hood);
    }
    model = model
        .carved(
            [-15.5, -15.0, 35.0],
            [10.0, 10.0, 50.0],
            &[
                raster::cut([1.0, 0.0, 1.1], [10.0, 0.0, 38.0]),
                raster::cut([0.0, 1.0, 1.1], [0.0, 10.0, 38.0]),
            ],
            hood,
        )
        .cuboid(
            [-15.5, 9.4, 35.0],
            [10.4, 10.6, 38.0],
            plain(BRASS).grimy(0.8),
        )
        .cuboid(
            [9.4, -15.0, 35.0],
            [10.6, 10.6, 38.0],
            plain(BRASS).grimy(0.8),
        )
        .cylinder([-9.0, -7.0, 44.0], 2, 5.0, 18.0, hood)
        .cylinder([-9.0, -7.0, 54.0], 2, 5.8, 2.0, plain(RUST));
    // Bellows, with the weight that presses them.
    model = model
        .carved(
            [-11.0, 10.0, 4.0],
            [5.0, 15.5, 17.0],
            &[],
            textured(LEATHER, Texture::Folds(3.0)),
        )
        .cuboid([-12.0, 9.6, 17.0], [6.0, 16.0, 19.0], plain(WOOD))
        .cuboid([-12.0, 9.6, 2.0], [6.0, 16.0, 4.0], plain(WOOD))
        .cuboid([-5.0, 11.0, 19.0], [1.0, 15.0, 23.0], plain(IRON));
    // Tongs and a hammer lean against the front.
    model
        .capsule([11.0, 6.0, 0.5], [9.6, 4.4, 24.0], 0.8, plain(IRON))
        .capsule([12.4, 4.4, 0.5], [9.8, 5.4, 24.0], 0.8, plain(IRON))
        .capsule([12.0, -10.0, 0.5], [10.4, -9.0, 15.0], 0.9, plain(WOOD))
        .cuboid([8.8, -12.0, 14.0], [12.0, -6.4, 18.4], plain(IRON))
        .outlined()
}

pub fn anvil() -> Model {
    Model::new()
        .cylinder(
            [0.0, 0.0, 0.0],
            2,
            6.0,
            7.0,
            textured(DARK_WOOD, Texture::Planks(1, 3.0)),
        )
        .cylinder([0.0, 0.0, 5.0], 2, 6.4, 1.2, plain(IRON).rusty(0.5))
        .cuboid([-4.0, -5.0, 7.0], [4.0, 5.0, 9.0], STEEL)
        .cuboid([-2.2, -3.0, 9.0], [2.2, 3.0, 11.5], STEEL)
        .cuboid([-3.4, -6.0, 11.5], [3.4, 6.0, 15.0], plain(IRON).grimy(0.2))
        .ellipsoid([0.0, 7.0, 13.6], [2.4, 5.0, 1.6], plain(IRON).grimy(0.2))
        .shadow([0.0, 0.0], [9.0, 10.0])
        .outlined()
}

/// Bars that have been poured, on a shelf over the sand boxes.
pub fn moulds() -> Model {
    let mut model = Model::new()
        .cuboid(
            [-7.5, -15.5, 0.0],
            [5.0, 15.5, 9.0],
            plain(DARK_WOOD).grimy(1.0),
        )
        .cuboid([-6.5, -14.0, 9.0], [4.0, 14.0, 9.6], plain(SOIL).grimy(1.0));
    for y in [-9.5, 0.0, 9.5] {
        model = model
            .cuboid([-4.6, y - 3.4, 9.6], [2.4, y + 3.4, 10.0], plain(COAL))
            .cuboid(
                [-3.6, y - 0.8, 9.8],
                [1.4, y + 0.8, 10.4],
                plain(RUST).grimy(0.2),
            );
    }
    for y in [-14.5, 14.5] {
        model = model.cuboid([-7.5, y - 1.0, 9.0], [-5.5, y + 1.0, 34.0], STEEL);
    }
    model = model
        .cuboid([-7.5, -15.5, 22.0], [1.0, 15.5, 23.6], STEEL)
        .cuboid([-7.5, -15.5, 33.0], [1.0, 15.5, 34.6], STEEL);
    for index in 0..10 {
        let (row, place) = (index / 5, index % 5);
        let ramp = if (index * 7) % 3 == 0 { BRASS } else { IRON };
        let (y, z) = (-11.6 + place as f32 * 5.8, 23.6 + row as f32 * 11.0);
        model = model.cuboid(
            [-6.0, y - 2.2, z],
            [0.4, y + 2.2, z + 3.4],
            plain(ramp).grimy(0.4),
        );
    }
    model.outlined()
}

/// Open, and one sees at once that it is coal.
pub fn coal_crate() -> Model {
    let boards = textured(WOOD, Texture::Planks(2, 4.5));
    Model::new()
        .cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 10.0], boards)
        .cuboid([-6.0, -6.0, 10.0], [6.0, 6.0, 10.4], plain(COAL))
        .cuboid([-7.5, -7.5, 9.0], [-5.8, 7.5, 12.0], plain(WOOD))
        .cuboid([-7.5, -7.5, 9.0], [7.5, -5.8, 12.0], plain(WOOD))
        .ellipsoid([-1.6, -1.6, 10.5], [4.0, 3.6, 3.8], plain(COAL).grimy(0.0))
        .ellipsoid([2.4, 1.0, 10.5], [3.2, 3.4, 3.2], plain(IRON).grimy(0.4))
        .ellipsoid([-1.0, 3.4, 10.5], [3.4, 2.6, 2.8], plain(COAL).grimy(0.0))
        .ellipsoid([1.6, -3.4, 10.5], [2.6, 2.4, 2.4], plain(COAL).grimy(0.0))
        .cuboid([5.8, -7.5, 9.0], [7.5, 7.5, 12.0], plain(WOOD))
        .cuboid([-7.5, 5.8, 9.0], [7.5, 7.5, 12.0], plain(WOOD))
        .shadow([0.0, 0.0], [11.0, 11.0])
        .outlined()
}

/// What has grown around the feet of somebody who stood there too long.
pub fn ice_mound() -> Model {
    let ice = plain(ICE).grimy(0.4);
    Model::new()
        .ellipsoid([0.0, 0.0, 0.0], [11.0, 11.0, 7.0], ice)
        .ellipsoid([5.0, -6.0, 0.0], [5.0, 5.0, 12.0], ice)
        .ellipsoid([-6.0, 6.0, 0.0], [5.0, 5.0, 15.0], ice)
        .ellipsoid([6.0, 6.0, 0.0], [5.0, 4.0, 8.0], plain(SNOW))
}

/// Pixels that the thickest ice reaches beyond what it covers.
const THICK: i32 = 3;

/// The same picture under the ice. `share` runs from 0 to 1. What stands alone gets a skin of ice around
/// it, and a room only the frost on its walls.
pub fn rimed((picture, origin): (&Image, Vec2), share: f32, stands_alone: bool) -> (Image, Vec2) {
    let size = picture.size().as_ivec2();
    let pad = if stands_alone { THICK } else { 0 };
    let texels = picture.data.as_deref().unwrap_or_default();
    let texel = |at: IVec2| -> Option<[u8; 4]> {
        let is_inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(size).all();
        let start = is_inside.then(|| ((at.y * size.x + at.x) * 4) as usize)?;
        let texel: [u8; 4] = texels.get(start..start + 4)?.try_into().ok()?;
        (texel[3] > 0).then_some(texel)
    };
    let whole = size + 2 * pad;
    let mut pixels = Vec::with_capacity((whole.x * whole.y * 4) as usize);
    for row in 0..whole.y {
        for column in 0..whole.x {
            let at = IVec2::new(column, row) - pad;
            let (x, y) = (at.x as f32, at.y as f32);
            let grain = clouds(x / 6.0 + 9.0, y / 9.0);
            let Some([red, green, blue, height]) = texel(at) else {
                // A skin of ice, thicker here and there, and longest where it hangs down.
                let reach = share * (0.6 + 1.6 * grain + 1.6 * raster::smooth_noise(x / 1.7, 5.0));
                let skin = (1..=pad)
                    .flat_map(|step| {
                        [IVec2::NEG_Y, IVec2::X, IVec2::NEG_X, IVec2::Y]
                            .map(|way| (step, way * step))
                    })
                    .find_map(|(step, way)| Some((step, way.y, texel(at + way)?)));
                let is_there = skin.filter(|(step, way, _)| {
                    let hangs = if *way < 0 { 1.0 } else { 0.0 };
                    *step as f32 <= reach + hangs * share && share > 0.4
                });
                pixels.extend(match is_there {
                    Some((step, way, near)) => {
                        let level = 3.6 - step as f32 * 0.7 + if way > 0 { 0.6 } else { 0.0 };
                        let [_, red, green, blue] = tone(&ICE, level).to_be_bytes();
                        [red, green, blue, near[3]]
                    }
                    None => [0; 4],
                });
                continue;
            };
            let bright = (red as f32 + green as f32 + blue as f32) / 765.0;
            let own = u32::from_be_bytes([0, red, green, blue]);
            // Clear ice lies on a thing, so that one still sees what it is. Walls and floor turn pale
            // behind it. What was dark stays the darkest.
            let (veil, light, wide, edge) = if stands_alone {
                let veil = (share * (0.18 + 0.4 * grain) * 6.0).round() / 6.0;
                (veil.min(0.6), 0.2 + bright * 4.4, (9.0, 7.0), 0.34)
            } else {
                let veil = (share * (0.45 + 0.5 * grain) * 4.0).round() / 4.0;
                (veil.min(0.8), 0.1 + bright * 3.6, (13.0, 8.0), 0.47)
            };
            let mut color = mix(own, tone(&ICE, light), veil);
            // Frost in patches with a hard edge, which join as they grow.
            let patch = clouds(x / wide.0 + 3.0, y / wide.1 + 21.0) - (1.02 - edge * share);
            if patch > 0.0 {
                let (level, thick) = if stands_alone {
                    (1.8 + bright * 2.4, 0.6)
                } else {
                    (1.0 + bright * 2.2 + patch * 3.0, 0.7)
                };
                color = mix(color, tone(&SNOW, level), thick);
            }
            // Snow lies on whatever nothing else hangs over.
            let covered = (1..=4).take_while(|up| {
                texel(at - IVec2::Y * *up).is_some_and(|above| above[3] <= height.saturating_add(1))
            });
            let lies = (share * 4.0 * grain * 1.4) as usize;
            if stands_alone && covered.count() < lies {
                color = tone(&SNOW, 3.0 + grain);
            }
            // A few crystals catch the light.
            if raster::noise(at.x, at.y) > 1.0 - 0.02 * share {
                color = tone(&ICE, 4.0);
            }
            let [_, red, green, blue] = color.to_be_bytes();
            pixels.extend([red, green, blue, height]);
        }
    }
    (
        raster::image(whole.x as u32, whole.y as u32, pixels),
        origin + pad as f32,
    )
}
