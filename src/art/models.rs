//! Every object in the game as a model. Origins sit on the floor at the centre of the footprint.

use bevy::prelude::*;

use super::{
    WireState,
    palette::*,
    raster::{Material, Model, Texture, clean, cut, on_whole_pixel, plain, textured},
};
use crate::{gear::WIRE_HALF, train::CAR_LENGTH};

const DECK: Material = textured(IRON, Texture::Plates(24.0, 16.0))
    .grimy(1.0)
    .rusty(0.4);
const PANELS: Material = textured(LINING, Texture::Plates(17.0, 23.0))
    .grimy(1.0)
    .rusty(0.3);
const FRAME: Material = plain(IRON).grimy(0.8).rusty(0.35);
const FROSTED: Material = plain(IRON).snowed(0.95);
const SNOWY: Material = textured(SNOW, Texture::Snow);
const LAMP: Material = textured(LAMPLIGHT, Texture::Glowing);

/// Darker than embers in a stove, so that a small thing keeps its shape while it glows.
const COALS: [u32; 5] = [0x5a1408, 0x8f2410, 0xc9441a, 0xe8672a, 0xffa648];

/// Height of a train floor above the snow.
pub const FLOOR: f32 = 12.0;
/// Between two windows on the far side of a car.
const PILLAR: f32 = 8.0;
pub const CEILING: f32 = FLOOR + 52.0;
pub const CAR: f32 = CAR_LENGTH * 16.0;

fn legs(model: Model, half: [f32; 2], height: f32, material: Material) -> Model {
    let [x, y] = half;
    [(-x, -y), (-x, y), (x, -y), (x, y)]
        .into_iter()
        .fold(model, |model, (x, y)| {
            model.cuboid(
                [x - 1.0, y - 1.0, 0.0],
                [x + 1.0, y + 1.0, height],
                material,
            )
        })
}

/// Faces the table, which stands on the far side of it.
pub fn chair() -> Model {
    legs(Model::new(), [3.6, 3.6], 9.0, plain(WOOD))
        .cuboid([-5.0, -5.0, 8.5], [5.0, 5.0, 10.0], plain(WOOD))
        .cuboid([-4.4, -4.2, 10.0], [3.4, 4.2, 11.2], plain(RED))
        .cuboid([3.6, -5.0, 10.0], [5.0, -3.6, 22.0], plain(WOOD))
        .cuboid([3.6, 3.6, 10.0], [5.0, 5.0, 22.0], plain(WOOD))
        .cuboid([3.6, -5.0, 18.5], [5.0, 5.0, 22.5], plain(WOOD))
        .cuboid([3.6, -5.0, 13.5], [4.8, 5.0, 15.5], plain(WOOD))
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

pub fn stool() -> Model {
    legs(Model::new(), [3.5, 3.5], 12.0, plain(DARK_WOOD))
        .cylinder([0.0, 0.0, 12.0], 2, 6.0, 3.0, plain(WOOD))
        .shadow([0.0, 0.0], [8.0, 8.0])
        .outlined()
}

pub fn table() -> Model {
    legs(Model::new(), [6.0, 12.0], 17.0, plain(DARK_WOOD))
        .cuboid(
            [-8.0, -14.0, 17.0],
            [8.0, 14.0, 19.5],
            textured(WOOD, Texture::Planks(0, 5.0)),
        )
        .cuboid([-3.0, -7.0, 19.5], [4.0, 1.0, 20.0], plain(PAPER))
        .cylinder([4.0, -11.0, 19.5], 2, 2.2, 4.0, plain(TEAL))
        .shadow([0.0, 0.0], [12.0, 18.0])
        .outlined()
}

pub fn supply_crate() -> Model {
    Model::new()
        .cuboid(
            [-7.0, -7.0, 0.0],
            [7.0, 7.0, 13.0],
            textured(WOOD, Texture::Planks(2, 4.5)),
        )
        .cuboid([-7.5, -7.5, 11.0], [7.5, 7.5, 14.0], plain(WOOD))
        .cuboid([-7.5, 5.5, 0.0], [-5.5, 7.5, 12.0], plain(WOOD))
        .cuboid([5.5, -7.5, 0.0], [7.5, -5.5, 12.0], plain(WOOD))
        .cuboid([5.5, 5.5, 0.0], [7.5, 7.5, 12.0], plain(WOOD))
        .shadow([0.0, 0.0], [11.0, 11.0])
        .outlined()
}

pub fn boots() -> Model {
    let boot = |model: Model, y: f32| {
        model
            .cuboid([-2.0, y - 2.0, 0.0], [5.0, y + 2.0, 3.0], plain(LEATHER))
            .cylinder([-0.2, y, 2.0], 2, 2.3, 7.0, plain(LEATHER))
            .cylinder([-0.2, y, 8.0], 2, 2.6, 1.5, plain(LINEN))
    };
    boot(boot(Model::new(), -3.4), 3.4)
        .shadow([1.0, 0.0], [6.0, 7.0])
        .outlined()
}

pub fn bucket() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 5.0, 9.0, plain(IRON))
        .cylinder([0.0, 0.0, 9.0], 2, 5.6, 1.5, plain(IRON))
        .cylinder([0.0, 0.0, 10.0], 2, 4.4, 0.8, plain(COAL))
        .shadow([0.0, 0.0], [8.0, 8.0])
        .outlined()
}

pub fn lantern() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 3.6, 2.5, plain(BRASS))
        .cylinder([0.0, 0.0, 2.5], 2, 2.7, 6.0, LAMP)
        .cylinder([0.0, 0.0, 8.5], 2, 3.6, 2.0, plain(BRASS))
        .cuboid([-1.0, -1.0, 10.5], [1.0, 1.0, 13.0], plain(BRASS))
        .shadow([0.0, 0.0], [6.0, 6.0])
        .outlined()
}

pub fn radio() -> Model {
    Model::new()
        .cuboid([-4.0, -8.0, 0.0], [4.0, 8.0, 11.0], plain(TEAL))
        .cylinder([4.0, -3.5, 5.5], 0, 3.2, 0.8, plain(LINEN))
        .cuboid([4.0, 2.0, 6.0], [4.6, 7.0, 9.0], LAMP)
        .cuboid([4.0, 2.0, 2.0], [5.4, 4.0, 4.0], plain(BRASS))
        .cuboid([4.0, 5.0, 2.0], [5.4, 7.0, 4.0], plain(BRASS))
        .capsule([-2.0, 6.0, 11.0], [-2.0, 9.0, 24.0], 0.5, plain(IRON))
        .shadow([0.0, 0.0], [7.0, 11.0])
        .outlined()
}

pub fn cactus() -> Model {
    let leaf = |model: Model, x: f32, y: f32, z: f32| {
        model.capsule([0.0, 0.0, 9.0], [x, y, z], 1.3, plain(GREEN))
    };
    let pot = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 4.4, 8.0, plain(BRICK))
        .cylinder([0.0, 0.0, 7.0], 2, 5.2, 2.0, plain(BRICK));
    [
        (0.0, 0.0, 24.0),
        (6.0, 1.0, 19.0),
        (-5.0, 5.0, 20.0),
        (1.0, 7.0, 17.0),
        (-6.0, -3.0, 21.0),
        (3.0, -6.0, 20.0),
    ]
    .into_iter()
    .fold(pot, |model, (x, y, z)| leaf(model, x, y, z))
    .shadow([0.0, 0.0], [7.0, 7.0])
    .outlined()
}

/// Hangs on the far wall, so x = 0 is the wall face.
pub fn coat() -> Model {
    Model::new()
        .cuboid([0.0, -1.5, 26.0], [2.0, 1.5, 28.0], plain(BRASS))
        .ellipsoid([1.5, 0.0, 14.0], [2.5, 5.5, 10.0], plain(TEAL))
        .capsule([1.5, -4.5, 20.0], [2.0, -6.0, 9.0], 1.8, plain(TEAL))
        .capsule([1.5, 4.5, 20.0], [2.0, 6.0, 9.0], 1.8, plain(TEAL))
        .ellipsoid([2.4, 0.0, 22.5], [2.2, 3.6, 2.4], plain(LINEN))
        .outlined()
}

pub fn clock() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 12.0], 0, 6.5, 2.0, plain(BRASS))
        .cylinder([2.0, 0.0, 12.0], 0, 5.0, 0.5, plain(PAPER))
        .cuboid([2.5, -0.6, 12.0], [3.0, 0.6, 16.0], plain(COAL))
        .cuboid([2.5, -3.5, 11.4], [3.0, 0.0, 12.6], plain(COAL))
        .outlined()
}

pub fn picture() -> Model {
    Model::new()
        .cuboid([0.0, -7.0, 6.0], [1.5, 7.0, 18.0], plain(DARK_WOOD))
        .cuboid([1.5, -5.5, 7.5], [2.0, 5.5, 16.5], plain(TEAL))
        .cuboid([2.0, -5.5, 7.5], [2.2, 5.5, 11.0], plain(GREEN))
        .cylinder([2.0, 2.5, 14.0], 0, 1.6, 0.3, LAMP)
        .outlined()
}

/// How far above the floor the bulb of a hanging lamp is.
pub const HANGING_LAMP: f32 = 38.0;

pub fn hanging_lamp() -> Model {
    let tin = plain(GREEN).grimy(0.8).rusty(0.3);
    Model::new()
        .cylinder([0.0, 0.0, HANGING_LAMP + 6.0], 2, 0.6, 9.0, plain(COAL))
        .cylinder([0.0, 0.0, HANGING_LAMP + 3.5], 2, 2.0, 2.5, tin)
        .cylinder([0.0, 0.0, HANGING_LAMP + 1.5], 2, 3.8, 2.0, tin)
        .ellipsoid([0.0, 0.0, HANGING_LAMP + 0.5], [2.4, 2.4, 2.6], LAMP)
        .outlined()
}

pub fn stove() -> Model {
    let iron = plain(IRON).grimy(1.0).rusty(0.5);
    Model::new()
        .cuboid([-14.0, -8.0, 0.0], [14.0, 8.0, 4.0], iron)
        .cuboid([-13.0, -7.0, 4.0], [13.0, 6.0, 25.0], iron)
        .cuboid([-14.0, -8.0, 25.0], [14.0, 7.0, 27.0], iron)
        .cuboid([-7.0, 6.0, 7.0], [7.0, 7.0, 19.0], plain(BRASS).grimy(1.0))
        .cuboid(
            [-5.0, 7.0, 9.0],
            [5.0, 7.4, 17.0],
            textured(EMBER, Texture::Glowing),
        )
        .cuboid([-3.4, 7.0, 9.0], [-2.4, 8.0, 17.0], iron)
        .cuboid([-0.5, 7.0, 9.0], [0.5, 8.0, 17.0], iron)
        .cuboid([2.4, 7.0, 9.0], [3.4, 8.0, 17.0], iron)
        .cylinder([-7.0, -2.0, 27.0], 2, 4.0, 30.0, iron)
        .cylinder([-7.0, -2.0, 36.0], 2, 4.8, 2.0, plain(RUST))
        .cylinder([-7.0, -2.0, 46.0], 0, 3.0, 24.0, iron)
        .cylinder([7.0, 0.0, 27.0], 2, 4.0, 5.0, plain(TEAL).grimy(0.8))
        .cylinder([7.0, 0.0, 32.0], 2, 1.2, 2.0, plain(TEAL))
        .outlined()
}

/// A console with a lit map of the line.
pub fn route_table() -> Model {
    let screen = textured(MAP_LIGHT, Texture::Glowing);
    let line = textured(EMBER, Texture::Glowing);
    let case = plain(LINING).grimy(1.0).rusty(0.35);
    Model::new()
        .cuboid([-6.0, -6.0, 0.0], [6.0, 6.0, 15.0], FRAME)
        .cuboid([-8.0, -8.0, 14.0], [8.0, 8.0, 20.0], case)
        .cuboid([-6.5, -6.5, 20.0], [6.5, 6.5, 20.6], screen)
        .cuboid([-5.0, -1.0, 20.6], [5.0, 0.0, 20.8], line)
        .cuboid([1.0, -1.0, 20.6], [2.0, 5.0, 20.8], line)
        .cuboid([8.0, -5.0, 16.0], [8.8, -1.0, 18.5], LAMP)
        .cuboid([8.0, 1.0, 16.0], [9.0, 5.0, 18.0], plain(RED))
        .capsule([-7.0, 7.0, 20.0], [-7.0, 7.0, 30.0], 0.7, FRAME)
        .shadow([0.0, 0.0], [11.0, 11.0])
        .outlined()
}

pub fn car_door() -> Model {
    Model::new()
        .cuboid([-17.0, -3.0, 0.0], [17.0, 1.0, 42.0], FRAME)
        .cuboid(
            [-14.0, 1.0, 0.0],
            [14.0, 2.0, 38.0],
            textured(HULL, Texture::Plates(14.0, 19.0))
                .grimy(1.0)
                .rusty(0.5),
        )
        .cuboid(
            [-9.0, 2.0, 22.0],
            [9.0, 2.6, 32.0],
            plain(GLASS).snowed(0.7),
        )
        .cuboid(
            [-14.0, 2.0, 2.0],
            [14.0, 2.4, 6.0],
            textured(OCHRE, Texture::Flaking(IRON)).grimy(0.8),
        )
        .cuboid([9.0, 2.0, 14.0], [12.0, 4.0, 18.0], plain(BRASS))
        .outlined()
}

/// The floor in front of the side door.
pub fn doorstep() -> Model {
    Model::new().cuboid([-14.0, -12.0, 0.0], [7.0, 12.0, 1.0], FRAME)
}

/// The side door of a car around the place on the platform from which it is used.
pub fn side_door() -> Model {
    Model::new().cuboid([1.0, -14.0, -2.0], [4.0, 14.0, 45.0], FRAME)
}

/// Ice over a door that has not been opened in years.
pub fn frost() -> Model {
    let ice = plain(SNOW);
    let mut model = Model::new()
        .ellipsoid([-4.0, 4.0, 0.0], [17.0, 6.0, 8.0], SNOWY)
        .ellipsoid([10.0, 3.0, 0.0], [9.0, 5.0, 13.0], SNOWY);
    for (index, length) in [9.0, 17.0, 12.0, 24.0, 7.0, 14.0, 20.0, 10.0]
        .into_iter()
        .enumerate()
    {
        let x = -15.0 + index as f32 * 4.2;
        model = model
            .capsule([x, 2.4, 41.0], [x, 2.4, 41.0 - length * 0.6], 1.5, ice)
            .capsule([x, 2.4, 41.0], [x, 2.4, 41.0 - length], 0.6, ice);
    }
    model
}

/// Floor, running gear and the far wall of one car, seen when it is cut open.
pub fn car_shell() -> Model {
    let far = |z: f32| [-4.0, 0.0, z];
    let mut model = Model::new()
        .cuboid([0.0, 0.0, 9.0], [64.0, CAR, FLOOR], DECK)
        .cuboid([0.0, 0.0, 2.0], [66.0, CAR, 9.0], plain(COAL).snowed(0.3))
        .cuboid(
            [22.0, 24.0, FLOOR],
            [46.0, CAR - 40.0, FLOOR + 0.5],
            textured(TEAL, Texture::Planks(1, 6.0)).grimy(1.0),
        )
        .cuboid(far(FLOOR), [0.0, CAR, FLOOR + 22.0], PANELS)
        .cuboid(far(FLOOR), [1.0, CAR, FLOOR + 4.0], FRAME)
        .cuboid(far(FLOOR + 21.5), [1.6, CAR, FLOOR + 24.0], FRAME)
        .cuboid(far(FLOOR + 42.0), [0.0, CAR, CEILING], PANELS)
        .cylinder(
            [1.5, 0.0, FLOOR + 47.0],
            1,
            1.6,
            CAR,
            plain(RUST).grimy(0.8),
        )
        .cylinder([1.2, 0.0, FLOOR + 43.6], 1, 0.9, CAR, FRAME)
        .cuboid([-5.0, -4.0, CEILING], [1.0, CAR, CEILING + 2.0], FROSTED);
    let pillar = PILLAR;
    let bay = (CAR - pillar) / 4.0;
    for window in 0..5 {
        let y = window as f32 * bay;
        model = model
            .cuboid(
                [-4.0, y, FLOOR + 24.0],
                [0.0, y + pillar, FLOOR + 42.0],
                PANELS,
            )
            .cuboid([-1.0, y, FLOOR], [1.0, y + 1.5, CEILING], FRAME)
            .cuboid(
                [-1.0, y + pillar - 1.5, FLOOR],
                [1.0, y + pillar, CEILING],
                FRAME,
            );
    }
    for y in [30.0, CAR - 30.0] {
        model = model
            .cylinder([56.0, y - 11.0, 6.0], 0, 6.0, 8.0, plain(IRON).snowed(0.4))
            .cylinder([56.0, y + 11.0, 6.0], 0, 6.0, 8.0, plain(IRON).snowed(0.4));
    }
    model
}

/// A car as light meets it, whether it is shown cut open or from outside. Only its windows let light
/// through.
pub fn car_walls() -> Model {
    let tin = plain(IRON);
    let (front, back) = (-3.0, CAR + 3.0);
    let sides = [
        cut([1.0, 0.0, 1.0], [69.0, 0.0, CEILING]),
        cut([-1.0, 0.0, 1.0], [-5.0, 0.0, CEILING]),
    ];
    let mut model = Model::new()
        .cuboid([0.0, 0.0, 2.0], [64.0, CAR, FLOOR], tin)
        .roofed([0.0, 0.0, CEILING], [69.0, back, CEILING + 1.0])
        .carved([1.0, 0.0, CEILING], [69.0, back, 80.0], &sides, tin)
        // Below and above the windows, on both sides.
        .cuboid([64.0, front, 1.0], [69.0, back, 38.0], tin)
        .cuboid([64.0, front, 53.0], [69.0, back, CEILING], tin)
        .cuboid([-4.0, front, 1.0], [0.0, back, FLOOR + 24.0], tin)
        .cuboid([-4.0, front, FLOOR + 42.0], [0.0, back, CEILING], tin);
    for (from, to) in [
        (front, 9.0),
        (25.0, 42.0),
        (58.0, 74.0),
        (90.0, 105.0),
        (119.0, back),
    ] {
        model = model.cuboid([64.0, from, 1.0], [69.0, to, CEILING], tin);
    }
    for window in 0..5 {
        let y = window as f32 * (CAR - PILLAR) / 4.0;
        model = model.cuboid([-4.0, y, 9.0], [0.0, y + PILLAR, CEILING], tin);
    }
    // The ends, with the way through to the next car.
    for y in [front, CAR] {
        model = model
            .cuboid([0.0, y, 9.0], [16.0, y + 3.0, CEILING], tin)
            .cuboid([48.0, y, 9.0], [64.0, y + 3.0, CEILING], tin)
            .cuboid([16.0, y, FLOOR + 46.0], [48.0, y + 3.0, CEILING], tin);
    }
    model
}

/// Low edges facing the viewer. They hide nothing but show where the car ends.
pub fn car_lip(has_rear_door: bool) -> Model {
    let edge = textured(HULL, Texture::Plates(36.0, 17.0))
        .grimy(0.8)
        .rusty(0.4)
        .snowed(0.2);
    let stripe = textured(OCHRE, Texture::Flaking(IRON)).grimy(0.7);
    let top = FLOOR + 6.0;
    let sides = Model::new()
        .cuboid([64.0, 0.0, 4.0], [69.0, 100.0, top], edge)
        .cuboid([64.0, 124.0, 4.0], [69.0, CAR, top], edge)
        .cuboid([64.0, 100.0, 4.0], [70.0, 124.0, FLOOR + 1.0], stripe);
    if has_rear_door {
        sides
            .cuboid([0.0, CAR, 4.0], [16.0, CAR + 3.0, top], edge)
            .cuboid([48.0, CAR, 4.0], [69.0, CAR + 3.0, top], edge)
    } else {
        sides.cuboid([0.0, CAR, 4.0], [69.0, CAR + 3.0, top], edge)
    }
}

/// One tile of the wall at the front of a car.
pub fn bulkhead(has_window: bool) -> Model {
    let height = CEILING - FLOOR;
    let openings: &[(f32, f32)] = if has_window {
        &[(0.0, 24.0), (42.0, height)]
    } else {
        &[(0.0, height)]
    };
    openings
        .iter()
        .fold(Model::new(), |model, &(from, to)| {
            model.cuboid([-8.0, -4.0, from], [8.0, 0.0, to], PANELS)
        })
        .cuboid([-8.0, -4.0, 0.0], [8.0, 1.0, 4.0], FRAME)
        .cuboid([-8.0, -4.0, 21.5], [8.0, 1.4, 24.0], FRAME)
        .cuboid([-8.0, -4.0, height], [8.0, 0.5, height + 2.0], FROSTED)
}

pub fn gangway() -> Model {
    let bellows = textured(RUBBER, Texture::Folds(4.0)).snowed(0.2);
    Model::new()
        .cuboid([16.0, 0.0, 6.0], [48.0, 16.0, FLOOR], DECK)
        .cuboid([13.0, 0.0, 6.0], [16.0, 16.0, FLOOR + 10.0], bellows)
        .cuboid([48.0, 0.0, 6.0], [51.0, 16.0, FLOOR + 4.0], bellows)
        .roofed([13.0, 0.0, CEILING], [51.0, 16.0, CEILING + 6.0])
}

pub fn bunk() -> Model {
    Model::new()
        .cuboid([-8.0, -16.0, 3.0], [8.0, 16.0, 8.0], plain(DARK_WOOD))
        .cuboid([-7.0, -15.0, 8.0], [7.0, 15.0, 12.0], plain(LINEN))
        .cuboid(
            [-7.5, -6.0, 9.0],
            [7.5, 15.5, 13.5],
            textured(RED, Texture::Planks(1, 7.0)),
        )
        .cuboid([-6.0, -14.0, 12.0], [5.0, -7.0, 15.0], plain(LINEN))
        .cuboid([-8.0, -17.0, 0.0], [8.0, -15.0, 20.0], plain(DARK_WOOD))
        .cuboid([-8.0, 15.0, 0.0], [8.0, 17.0, 14.0], plain(DARK_WOOD))
        .outlined()
}

pub fn workbench() -> Model {
    legs(Model::new(), [6.0, 14.0], 18.0, plain(IRON))
        .cuboid(
            [-8.0, -16.0, 18.0],
            [8.0, 16.0, 21.0],
            textured(WOOD, Texture::Planks(0, 8.0)).grimy(1.0),
        )
        .cuboid([-6.0, -12.0, 5.0], [6.0, 12.0, 7.0], plain(DARK_WOOD))
        .cuboid([-3.0, -13.0, 21.0], [4.0, -7.0, 26.0], plain(IRON))
        .cuboid([-1.0, -15.0, 26.0], [2.0, -5.0, 28.0], plain(IRON))
        .capsule([2.0, 1.0, 22.0], [-3.0, 6.0, 22.0], 1.0, plain(WOOD))
        .cuboid([-4.0, 8.0, 21.0], [3.0, 14.0, 25.0], plain(RED))
        .outlined()
}

pub fn plough_lever() -> Model {
    Model::new()
        .cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 6.0], plain(IRON))
        .cylinder([0.0, 0.0, 6.0], 2, 5.0, 8.0, plain(HULL))
        .capsule([0.0, 0.0, 14.0], [-3.0, 7.0, 32.0], 1.4, plain(IRON))
        .ellipsoid([-3.0, 7.0, 33.0], [2.8, 2.8, 2.8], plain(RED))
        .outlined()
}

pub fn stuck_door(along_x: bool) -> Model {
    let (min, max) = if along_x {
        ([-8.0, -2.5, 0.0], [8.0, 2.5, 34.0])
    } else {
        ([-2.5, -8.0, 0.0], [2.5, 8.0, 34.0])
    };
    let bar = if along_x {
        ([-8.0, 2.5, 15.0], [8.0, 3.5, 19.0])
    } else {
        ([2.5, -8.0, 15.0], [3.5, 8.0, 19.0])
    };
    Model::new()
        .cuboid(
            min,
            max,
            textured(RED, Texture::Planks(if along_x { 0 } else { 1 }, 5.0))
                .grimy(1.0)
                .rusty(0.6),
        )
        .cuboid(bar.0, bar.1, plain(IRON))
        .outlined()
}

pub fn coal_heap() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 0.0], [8.0, 8.0, 9.0], plain(COAL).grimy(1.0))
        .ellipsoid([4.0, 3.0, 0.0], [5.0, 5.0, 6.0], plain(COAL).grimy(1.0))
        .ellipsoid([-3.0, -2.0, 7.0], [4.0, 4.0, 2.5], plain(SNOW))
        .shadow([1.0, 1.0], [11.0, 11.0])
        .outlined()
}

pub fn leavings() -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, -1.0], [9.0, 9.0, 4.0], SNOWY)
        .ellipsoid([4.0, 2.0, 1.0], [2.0, 2.0, 2.0], plain(COAL))
        .ellipsoid([-3.0, 4.0, 1.0], [1.6, 1.6, 1.6], plain(COAL))
        .ellipsoid([1.0, -5.0, 1.0], [1.4, 1.4, 1.4], plain(RUST))
}

pub fn locker(open: bool) -> Model {
    let front = if open {
        plain(COAL)
    } else {
        plain(DENIM).grimy(1.0).rusty(0.6)
    };
    Model::new()
        .cuboid(
            [-6.0, -7.0, 0.0],
            [6.0, 7.0, 30.0],
            plain(DENIM).grimy(1.0).rusty(0.6),
        )
        .cuboid([6.0, -6.0, 2.0], [6.5, -0.5, 28.0], front)
        .cuboid([6.0, 0.5, 2.0], [6.5, 6.0, 28.0], front)
        .cuboid([6.5, -2.0, 14.0], [7.5, -1.0, 17.0], plain(BRASS))
        .cuboid([6.5, 1.0, 14.0], [7.5, 2.0, 17.0], plain(BRASS))
        .cuboid([-6.0, -7.0, 30.0], [6.0, 7.0, 32.0], plain(SNOW))
        .shadow([1.0, 0.0], [10.0, 10.0])
        .outlined()
}

pub fn scrap_pile() -> Model {
    Model::new()
        .cuboid([-7.0, -4.0, 0.0], [3.0, 5.0, 5.0], plain(IRON))
        .cuboid([-3.0, -7.0, 0.0], [7.0, 0.0, 8.0], plain(RED).rusty(0.8))
        .capsule([-6.0, 6.0, 1.5], [5.0, 3.0, 11.0], 1.3, plain(BRASS))
        .cylinder([4.0, 4.0, 1.0], 0, 4.0, 2.5, plain(IRON))
        .shadow([0.0, 0.0], [11.0, 11.0])
        .outlined()
}

pub fn sack(ramp: [u32; 5]) -> Model {
    Model::new()
        .ellipsoid([0.0, 0.0, 4.0], [5.0, 5.0, 5.0], plain(ramp))
        .ellipsoid([0.0, 0.0, 9.5], [2.0, 2.0, 2.0], plain(LINEN))
        .shadow([0.0, 0.0], [7.0, 7.0])
        .outlined()
}

pub fn flare_stick() -> Model {
    Model::new()
        .capsule([-4.0, 1.0, 2.0], [2.0, -1.0, 2.0], 1.3, plain(RED))
        .ellipsoid(
            [4.0, -1.6, 2.5],
            [2.2, 2.2, 2.2],
            textured(FLARE, Texture::Glowing),
        )
        .outlined()
}

/// A tin with holes punched in its side and something in it.
pub fn fire_can(filling: [u32; 5]) -> Model {
    let tin = plain(IRON).grimy(0.6).rusty(0.7);
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 4.2, 9.0, tin)
        .cylinder([0.0, 0.0, 5.2], 2, 4.4, 2.8, plain(RED).grimy(0.6))
        .cylinder([0.0, 0.0, 9.0], 2, 4.7, 1.2, plain(IRON))
        .cylinder([0.0, 0.0, 9.6], 2, 3.7, 0.8, plain(filling))
        .capsule([0.0, -4.6, 9.0], [0.0, 0.0, 15.0], 0.5, plain(IRON))
        .capsule([0.0, 0.0, 15.0], [0.0, 4.6, 9.0], 0.5, plain(IRON))
        .shadow([0.0, 0.0], [7.0, 7.0])
        .outlined()
}

pub fn burning_can() -> Model {
    let coals = textured(COALS, Texture::Glowing);
    [-2.6, 1.0]
        .into_iter()
        .fold(fire_can(COALS), |model, side| {
            model
                .cuboid([3.0, side, 3.0], [4.6, side + 1.2, 5.0], coals)
                .cuboid([side, 3.0, 3.0], [side + 1.2, 4.6, 5.0], coals)
        })
        .ellipsoid([0.0, 0.0, 10.4], [3.4, 3.4, 1.6], coals)
        .ellipsoid(
            [1.0, -1.4, 12.0],
            [1.3, 1.3, 3.6],
            textured(EMBER, Texture::Glowing),
        )
}

pub fn bell_coil() -> Model {
    let turn = |index: usize| {
        let at = Vec2::from_angle(index as f32 * std::f32::consts::FRAC_PI_4) * 4.6;
        Vec3::new(0.0, at.x, 6.5 + at.y)
    };
    (0..8)
        .fold(Model::new(), |model, index| {
            model.capsule(turn(index), turn(index + 1), 1.0, plain(IRON))
        })
        .ellipsoid([1.6, -3.4, 3.4], [2.4, 2.4, 2.6], plain(BRASS))
        .ellipsoid([1.6, 3.0, 2.8], [2.4, 2.4, 2.6], plain(BRASS))
        .outlined()
}

pub fn bell_wire(direction: u8, state: WireState) -> Model {
    let facing = Facing::new(direction);
    let end = WIRE_HALF * 16.0;
    let (peg, wire, bell) = (plain(WOOD), plain(LINEN), plain(BRASS));
    let swing = match state {
        WireState::Set => 0.0,
        WireState::SwingsBack => -1.7,
        WireState::SwingsForth => 1.7,
        WireState::Broken => {
            return Model::new()
                .capsule(
                    facing.at(-end, 0.0, 0.0),
                    facing.at(-end, 0.0, 9.0),
                    1.0,
                    peg,
                )
                .capsule(
                    facing.at(end, 0.0, 1.0),
                    facing.at(end - 7.0, 3.0, 1.0),
                    1.0,
                    peg,
                )
                .capsule(
                    facing.at(-end, 0.0, 8.0),
                    facing.at(-end + 4.0, 1.0, 0.5),
                    0.5,
                    wire,
                )
                .capsule(
                    facing.at(-end + 4.0, 1.0, 0.5),
                    facing.at(-3.0, 4.0, 0.5),
                    0.5,
                    wire,
                )
                .capsule(
                    facing.at(0.0, 1.0, 0.5),
                    facing.at(end - 7.0, 3.0, 0.5),
                    0.5,
                    wire,
                )
                .ellipsoid(facing.at(-5.0, 3.6, 1.5), [1.7, 1.7, 1.7], bell)
                .ellipsoid(facing.at(1.0, -2.0, 1.5), [1.7, 1.7, 1.7], bell)
                .outlined();
        }
    };
    let strung = Model::new()
        .capsule(
            facing.at(-end, 0.0, 0.0),
            facing.at(-end, 0.0, 10.0),
            1.0,
            peg,
        )
        .capsule(
            facing.at(end, 0.0, 0.0),
            facing.at(end, 0.0, 10.0),
            1.0,
            peg,
        )
        .capsule(
            facing.at(-end, 0.0, 9.0),
            facing.at(0.0, 0.0, 7.5),
            0.5,
            wire,
        )
        .capsule(
            facing.at(0.0, 0.0, 7.5),
            facing.at(end, 0.0, 9.0),
            0.5,
            wire,
        );
    [-7.5, 0.0, 7.5]
        .into_iter()
        .fold(strung, |model, along| {
            model.ellipsoid(facing.at(along, swing, 5.2), [1.7, 1.7, 2.0], bell)
        })
        .outlined()
}

pub fn scorch() -> Model {
    Model::new().shadow([0.0, 0.0], [9.0, 9.0])
}

/// Rotates points given as (forward, right, up) towards one of eight tile directions.
struct Facing {
    forward: Vec2,
    right: Vec2,
}

impl Facing {
    fn new(direction: u8) -> Self {
        Self::towards(direction as f32)
    }

    fn towards(direction: f32) -> Self {
        let forward = Vec2::from_angle(direction * std::f32::consts::FRAC_PI_4);
        Self {
            forward,
            right: -forward.perp(),
        }
    }

    fn at(&self, forward: f32, right: f32, up: f32) -> Vec3 {
        (self.forward * forward + self.right * right).extend(up)
    }
}

/// How far shoulders turn out of each direction, in eighths, so that nobody becomes a narrow post.
const TOWARDS_VIEWER: [f32; 8] = [0.6, 0.0, -0.6, -0.8, 0.6, 0.0, -0.6, 0.8];
/// The same for heads. From the side only one eye shows, and the nose stands out.
const HEAD_TOWARDS_VIEWER: [f32; 8] = [0.5, 0.0, -0.5, -0.45, 0.0, 0.0, 0.0, 0.45];

const MITTEN: Material = plain([0x2f2a2c, 0x534b4a, 0x7c7168, 0xa3978a, 0xc6bba9]);
const FAR_DENIM: Material = plain([0x0b0f16, 0x141b25, 0x212a37, 0x344050, 0x506072]).grimy(0.3);

const FACE: Material = clean(SKIN);
const BROWN_FUR: Material = clean([0x3a2a20, 0x402f24, 0x4d382b, 0x6c513d, 0x8d7057]);
const PALE_FUR: Material = clean([0x6a5d51, 0x71645a, 0x807263, 0xa79883, 0xcbbda4]);
const BEARD: Material = clean([0x21160f, 0x2b1d16, 0x3a281e, 0x4f392b, 0x6a4f3c]);
const BROWN_HAIR: Material = clean([0x1e120f, 0x36201a, 0x553226, 0x774a34, 0x996647]);
const PUPIL: u32 = 0x14131a;
const TIRED_SKIN: u32 = 0xa8705a;
const RED_NOSE: u32 = 0xc9765c;
const LIPS: u32 = 0x8a4a40;

/// A head that keeps every pixel while its owner walks.
struct Head {
    direction: u8,
    middle: Vec3,
    gaze: Facing,
}

impl Head {
    fn new(direction: u8, middle: Vec3) -> Self {
        let turn = HEAD_TOWARDS_VIEWER[direction as usize];
        Self {
            direction,
            middle: on_whole_pixel(middle),
            gaze: Facing::towards(direction as f32 + turn),
        }
    }

    fn at(&self, forward: f32, right: f32, up: f32) -> Vec3 {
        self.middle + self.gaze.at(forward, right, up)
    }

    fn shows_face(&self) -> bool {
        !(4..=6).contains(&self.direction)
    }

    fn is_in_profile(&self) -> bool {
        matches!(self.direction, 3 | 7)
    }

    /// Whether the left (-1) or right (1) half of the face is turned away from the viewer.
    fn is_far(&self, side: f32) -> bool {
        match self.direction {
            0 | 7 => side > 0.0,
            2 | 3 => side < 0.0,
            _ => false,
        }
    }

    fn skull(&self, model: Model) -> Model {
        model.ellipsoid(self.at(0.0, 0.0, 0.0), [4.1, 4.1, 5.2], FACE)
    }

    /// Eyes with tired skin below them and a nose red from the cold. Few and clear, because a face
    /// is ten pixels wide.
    fn features(&self, mut model: Model) -> Model {
        for side in [-1.0, 1.0] {
            if self.is_in_profile() && self.is_far(side) {
                continue;
            }
            let forward = if self.is_in_profile() { 2.9 } else { 3.4 };
            let aside = side * if self.is_far(side) { 1.45 } else { 1.7 };
            model = model.dot(self.at(forward, aside, 1.4), [1, 2], PUPIL).dot(
                self.at(forward, aside + side * 0.3, -0.2),
                [2, 1],
                TIRED_SKIN,
            );
        }
        if self.is_in_profile() {
            model.ellipsoid(self.at(4.2, 0.0, 0.0), [0.85, 0.85, 1.3], FACE)
        } else {
            model.dot(self.at(4.0, 0.0, -0.2), [2, 1], RED_NOSE)
        }
    }

    fn mouth(&self, model: Model) -> Model {
        let aside = match self.direction {
            3 => 0.8,
            7 => -0.8,
            _ => 0.0,
        };
        model.dot(self.at(3.6, aside, -2.0), [2, 1], LIPS)
    }
}

/// What tells the two players apart.
#[derive(Clone, Copy)]
struct Coat {
    jacket: Material,
    /// The sleeve further from the viewer.
    far_jacket: Material,
    scarf: Material,
    cap: Material,
    brim: Material,
    /// Over the ears and the neck: the flaps of the cap, or hair.
    sides: Material,
    beard: Option<Material>,
}

const COATS: [Coat; 2] = [
    Coat {
        jacket: plain(OCHRE).grimy(0.2),
        far_jacket: plain([0x1c130d, 0x382613, 0x5c3f1d, 0x80602c, 0x9f8049]).grimy(0.2),
        scarf: plain(RED),
        cap: clean(DENIM),
        brim: BROWN_FUR,
        sides: clean(DENIM),
        beard: Some(BEARD),
    },
    Coat {
        jacket: plain(PETROL).grimy(0.2),
        far_jacket: plain([0x071a1e, 0x0b3034, 0x134c50, 0x246b6e, 0x57938d]).grimy(0.2),
        scarf: plain(PAPER),
        cap: clean(RED),
        brim: PALE_FUR,
        sides: BROWN_HAIR,
        beard: None,
    },
];

impl Coat {
    fn head(&self, head: &Head, model: Model) -> Model {
        let mut model = head
            .skull(model)
            .ellipsoid(head.at(-0.8, 0.0, 5.4), [4.3, 4.3, 3.3], self.cap)
            .ellipsoid(head.at(-0.5, 0.0, 5.0), [4.9, 4.9, 2.3], self.brim)
            .ellipsoid(head.at(-1.6, 0.0, 0.8), [3.9, 3.9, 5.4], self.sides);
        for side in [-1.0, 1.0] {
            if !head.is_far(side) {
                model =
                    model.ellipsoid(head.at(-1.4, side * 3.9, -0.2), [1.4, 1.4, 3.4], self.sides);
            }
        }
        if !head.shows_face() {
            return model;
        }
        model = head.features(model);
        match self.beard {
            Some(beard) => model.ellipsoid(head.at(0.6, 0.0, -4.0), [3.9, 3.9, 2.9], beard),
            None => head.mouth(model),
        }
    }
}

/// Frames 0 to 3 walk, frame 4 swings the pry bar or shovel.
pub fn survivor(coat: u8, direction: u8, frame: u8, load: u8, has_bar: bool) -> Model {
    let coat = &COATS[coat as usize];
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let stride: f32 = [0.0, 5.0, 0.0, -5.0, 3.0][frame as usize];
    let bob = if frame == 1 || frame == 3 { -1.0 } else { 0.0 };
    let lean = [0.0, 1.0, 0.5, 1.0, 2.0][frame as usize];
    let turn = TOWARDS_VIEWER[direction as usize];
    let chest = Facing::towards(direction as f32 + turn * 0.6);
    let body = |forward, right, up: f32| {
        chest.at(forward, right, up + bob) + at(lean * (up - 14.0) / 20.0, 0.0, 0.0)
    };
    let head = Head::new(direction, at(0.6 + lean, 0.0, 37.0 + bob));
    let trail = stride.abs() * 0.5 + if frame == 2 { 1.5 } else { 0.0 };

    let model = Model::new()
        .cylinder(body(0.0, 0.0, 13.0).to_array(), 2, 4.4, 6.5, coat.jacket)
        .cylinder(body(0.0, 0.0, 19.0).to_array(), 2, 3.9, 8.0, coat.jacket)
        .cylinder(body(0.0, 0.0, 19.0).to_array(), 2, 4.2, 1.6, plain(LEATHER))
        .capsule(
            body(0.0, -3.0, 26.8),
            body(0.0, 3.0, 26.8),
            2.9,
            coat.jacket,
        )
        .ellipsoid(body(0.3, 0.0, 29.8), [4.2, 4.2, 2.0], coat.scarf)
        .capsule(
            body(-2.4, -2.4, 29.8),
            body(-4.4 - trail, -3.4, 22.0 + trail),
            1.2,
            coat.scarf,
        )
        .shadow([0.0, 0.0], [8.0, 8.0])
        .outlined();
    let mut model = coat.head(&head, model);

    // Legs and arms, each with a joint. The ones further from the viewer are darker.
    for side in [-1.0, 1.0] {
        let depth = side * (facing.right.x + facing.right.y);
        let (sleeve, trouser) = if depth < -0.1 {
            (coat.far_jacket, FAR_DENIM)
        } else {
            (coat.jacket, plain(DENIM).grimy(0.4))
        };
        let step = if frame == 0 {
            side * 1.2
        } else {
            -side * stride
        };
        let lift = match frame {
            1 | 3 if step < 0.0 => 2.0,
            2 if side > 0.0 => 2.5,
            _ => 0.0,
        };
        let knee = at(step * 0.5 + 0.6 + lift * 0.7, side * 2.6, 8.8 + lift * 0.4);
        model = model
            .capsule(at(0.0, side * 2.0, 14.5), knee, 2.0, trouser)
            .capsule(knee, at(step - 0.4, side * 2.8, 4.0 + lift), 1.7, trouser)
            .capsule(
                at(step - 0.6, side * 2.8, 2.8 + lift),
                at(step + 2.0, side * 3.1, 2.1 + lift * 0.3),
                2.2,
                plain(LEATHER),
            );
        if frame == 4 && side > 0.0 {
            continue;
        }
        let swing = side * stride;
        let elbow = body(-1.2 + swing * 0.4, side * 6.2, 22.2);
        let wrist = body(1.0 + swing, side * 6.1, 18.0 + swing.abs() * 0.3);
        model = model
            .capsule(body(0.0, side * 5.0, 26.8), elbow, 1.8, sleeve)
            .capsule(elbow, wrist, 1.6, sleeve)
            .ellipsoid(wrist + Vec3::new(0.0, 0.0, -1.6), [1.9, 1.9, 2.2], MITTEN);
    }

    let fill = load as f32;
    let bulk = 2.4 + fill * 0.8;
    let pack = -3.0 - bulk * 0.7;
    let top = 23.0 + fill * 2.4;
    model = model
        .capsule(
            body(pack, -1.8, 20.0 + fill * 0.6),
            body(pack, 1.8, 20.0 + fill * 0.6),
            bulk,
            plain(GREEN).grimy(0.4),
        )
        .capsule(
            body(pack, -2.4, top),
            body(pack, 2.4, top),
            1.6 + fill * 0.5,
            plain(LEATHER),
        );

    let (tool, blade) = if has_bar { (RED, 1.2) } else { (WOOD, 1.9) };
    if frame < 4 {
        let hand = 1.0 + stride;
        let up = 16.8 + stride.abs() * 0.3;
        let grip = |along: f32| body(hand + along, 6.6, up + along * 0.8);
        return model
            .capsule(grip(4.5), grip(-5.0), 0.9, plain(tool))
            .capsule(grip(-5.0), grip(-7.2), blade, plain(IRON));
    }
    let (elbow, hand, end, tip) = if matches!(direction, 4 | 5) {
        // Away from the viewer the tool would vanish behind him, so he raises it beside his head.
        (
            at(2.0, 8.5, 27.0),
            at(4.5, 8.4, 33.0),
            at(10.0, 7.0, 40.0),
            at(12.0, 6.5, 42.5),
        )
    } else {
        (
            at(3.0, 7.5, 24.0),
            at(8.0, 3.5, 24.0),
            at(17.0, -2.4, 21.0),
            at(19.5, -4.0, 20.2),
        )
    };
    model
        .capsule(body(0.0, 5.0, 26.8), elbow, 1.8, coat.jacket)
        .capsule(elbow, hand, 1.6, coat.jacket)
        .ellipsoid(hand, [1.9, 1.9, 2.0], MITTEN)
        .capsule(hand, end, 0.9, plain(tool))
        .capsule(end, tip, blade, plain(IRON))
}

const RAILWAY_COAT: Material = plain(NAVY).grimy(0.4);
const HEADSCARF: Material = clean(PLUM);
const BANDAGE: Material = plain(LINEN);

/// Frame 0 stands, 1 and 2 are the two steps of a walk, 3 sits on the suitcase.
pub fn traveller(direction: u8, frame: u8) -> Model {
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let sits = frame == 3;
    let stride: f32 = [0.0, 3.6, -3.6, 0.0][frame as usize];
    let down = if sits { 9.0 } else { stride.abs() * 0.25 };
    let body = |forward, right, up: f32| at(forward, right, up - down);
    let head = Head::new(direction, body(0.6, 0.0, 35.0));
    let boots = plain(LEATHER);
    let mut model = Model::new()
        .shadow([0.0, 0.0], [8.0, 8.0])
        .outlined()
        .capsule(
            body(0.0, -1.6, 25.5),
            body(0.0, 1.6, 25.5),
            3.3,
            RAILWAY_COAT,
        )
        .ellipsoid(body(0.2, 0.0, 28.8), [4.0, 4.0, 2.2], HEADSCARF);
    let case = plain(LEATHER).grimy(0.6);
    let (case_at, lift) = if sits { (0.0, 0.0) } else { (6.6, 1.0) };
    let end = |forward: f32, up: f32| at(forward, case_at, up + lift);
    for up in [2.2, 3.7, 5.2, 6.7] {
        model = model.capsule(end(-4.6, up), end(4.6, up), 2.0, case);
    }
    for strap in [-2.8, 2.8] {
        model = model.capsule(
            end(strap, 2.6),
            end(strap, 6.4),
            2.3,
            plain(OCHRE).grimy(0.8),
        );
    }
    model = model.capsule(end(-1.4, 9.6), end(1.4, 9.6), 0.7, plain(BRASS));
    model = if sits {
        [-2.0, 2.0].into_iter().fold(model, |model, side| {
            model
                .capsule(at(0.0, side, 11.5), at(6.0, side, 11.0), 2.7, RAILWAY_COAT)
                .capsule(at(6.4, side, 10.5), at(6.6, side, 4.0), 2.2, RAILWAY_COAT)
                .capsule(at(6.4, side, 2.0), at(8.6, side, 1.9), 1.9, boots)
        })
    } else {
        model
            .capsule(
                at(stride - 0.6, -2.0, 2.4),
                at(stride + 1.6, -2.0, 2.0),
                2.0,
                boots,
            )
            .capsule(
                at(-stride - 0.6, 2.0, 2.4),
                at(1.6 - stride, 2.0, 2.0),
                2.0,
                boots,
            )
            .cylinder(at(0.0, 0.0, 6.0).to_array(), 2, 5.2, 7.0, RAILWAY_COAT)
            .cylinder(at(0.0, 0.0, 12.0).to_array(), 2, 4.5, 13.0, RAILWAY_COAT)
    };
    let (left_hand, right_hand) = if sits {
        (at(5.6, -1.6, 14.4), at(5.6, 1.6, 14.0))
    } else {
        (body(0.6 - stride * 0.6, -5.6, 14.6), at(0.4, 6.2, 12.6))
    };
    model = model
        .capsule(body(0.0, -4.2, 25.8), left_hand, 1.7, RAILWAY_COAT)
        .capsule(body(0.0, 4.2, 25.8), right_hand, 1.7, RAILWAY_COAT)
        .ellipsoid(left_hand - Vec3::Z * 1.4, [1.9, 1.9, 2.1], BANDAGE)
        .ellipsoid(right_hand - Vec3::Z * 1.2, [1.7, 1.7, 1.8], boots)
        .ellipsoid(head.at(-1.3, 0.0, 1.6), [4.8, 4.8, 5.7], HEADSCARF);
    if !head.shows_face() {
        return model.capsule(
            head.at(-4.4, -1.0, -3.0),
            head.at(-4.8, -1.4, -7.0),
            1.3,
            HEADSCARF,
        );
    }
    model = head
        .skull(model)
        .ellipsoid(head.at(0.9, 0.0, 4.9), [3.7, 3.7, 2.4], clean(GREY_HAIR))
        .ellipsoid(body(3.4, 0.0, 28.0), [1.5, 1.5, 1.7], HEADSCARF)
        .ellipsoid(body(4.4, 0.0, 22.5), [0.6, 0.6, 0.7], plain(BRASS))
        .ellipsoid(body(4.6, 0.0, 18.5), [0.6, 0.6, 0.7], plain(BRASS));
    head.mouth(head.features(model))
}

/// Lies in the snow with one arm stretched out.
pub fn fallen(coat: u8, direction: u8) -> Model {
    let Coat {
        jacket,
        scarf,
        cap,
        sides,
        ..
    } = COATS[coat as usize];
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    Model::new()
        .capsule(at(-6.0, -2.6, 2.6), at(-17.0, -4.0, 2.0), 2.1, plain(DENIM))
        .capsule(at(-6.0, 2.6, 2.6), at(-15.0, 5.5, 2.0), 2.1, plain(DENIM))
        .ellipsoid(at(-18.5, -4.2, 2.4), [2.4, 2.4, 2.4], plain(LEATHER))
        .ellipsoid(at(-16.5, 6.0, 2.4), [2.4, 2.4, 2.4], plain(LEATHER))
        .capsule(at(-5.0, -1.4, 4.2), at(4.0, -1.4, 4.4), 4.1, jacket)
        .capsule(at(-5.0, 1.4, 4.2), at(4.0, 1.4, 4.4), 4.1, jacket)
        .ellipsoid(at(6.8, 0.0, 5.0), [3.6, 3.6, 3.0], scarf)
        .ellipsoid(at(10.6, 0.0, 5.0), [4.0, 4.0, 4.0], sides)
        .ellipsoid(at(12.0, 0.0, 5.6), [4.2, 4.2, 4.2], cap)
        .capsule(at(5.0, 5.0, 3.6), at(15.0, 7.5, 2.2), 1.9, jacket)
        .ellipsoid(at(17.0, 7.8, 2.2), [1.9, 1.9, 1.9], plain(LEATHER))
        .capsule(at(3.0, -5.0, 3.4), at(-5.0, -8.0, 2.0), 1.9, jacket)
        .shadow([0.0, 0.0], [15.0, 15.0])
        .outlined()
}

/// Runners, a deck of boards and a heap that is tied down.
pub fn sledge(coal: bool, along_x: bool) -> Model {
    // Written down lying along x.
    let turn = |[x, y, z]: [f32; 3]| if along_x { [x, y, z] } else { [y, x, z] };
    let boards = textured(WOOD, Texture::Planks(if along_x { 0 } else { 1 }, 4.0)).grimy(0.8);
    let load = plain(if coal { COAL } else { IRON }).grimy(1.0);
    let load = if coal { load } else { load.rusty(0.9) };
    let runner = |model: Model, y: f32| {
        model
            .cuboid(
                turn([-13.0, y - 1.0, 0.0]),
                turn([13.0, y + 1.0, 2.0]),
                plain(IRON),
            )
            .cuboid(
                turn([-9.0, y - 1.0, 2.0]),
                turn([-7.0, y + 1.0, 5.0]),
                plain(DARK_WOOD),
            )
            .cuboid(
                turn([7.0, y - 1.0, 2.0]),
                turn([9.0, y + 1.0, 5.0]),
                plain(DARK_WOOD),
            )
    };
    let heap = |model: Model, center: [f32; 3], radii: [f32; 3]| {
        model.ellipsoid(turn(center), turn(radii), load)
    };
    let model = runner(runner(Model::new(), -5.0), 5.0).cuboid(
        turn([-12.0, -7.0, 5.0]),
        turn([12.0, 7.0, 7.0]),
        boards,
    );
    let model = heap(model, [0.0, 0.0, 7.0], [10.5, 6.5, 8.0]);
    let model = heap(model, [-4.0, 1.0, 11.0], [5.0, 4.5, 6.0]);
    heap(model, [5.0, -1.0, 10.0], [4.5, 4.5, 5.0])
        .capsule(
            turn([-3.0, -6.8, 7.0]),
            turn([-3.0, 0.0, 17.5]),
            0.7,
            plain(LINEN),
        )
        .capsule(
            turn([-3.0, 0.0, 17.5]),
            turn([-3.0, 6.8, 7.0]),
            0.7,
            plain(LINEN),
        )
        .shadow(
            [0.0, 0.0],
            if along_x { [17.0, 11.0] } else { [11.0, 17.0] },
        )
        .outlined()
}

/// Frames 0 to 3 walk, frame 4 reaches for the player.
pub fn stranger(direction: u8, frame: u8) -> Model {
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let stride = [0.0, 6.0, 0.0, -6.0, 3.0][frame as usize];
    let skin = plain(PALE);
    let (hand_forward, hand_up) = if frame == 4 { (13.0, 34.0) } else { (3.0, 9.0) };
    Model::new()
        .capsule(
            at(0.0, -2.2, 24.0),
            at(2.0 + stride * 0.5, -3.0, 13.0),
            1.6,
            skin,
        )
        .capsule(
            at(2.0 + stride * 0.5, -3.0, 13.0),
            at(stride, -2.6, 1.5),
            1.3,
            skin,
        )
        .capsule(
            at(0.0, 2.2, 24.0),
            at(2.0 - stride * 0.5, 3.0, 13.0),
            1.6,
            skin,
        )
        .capsule(
            at(2.0 - stride * 0.5, 3.0, 13.0),
            at(-stride, 2.6, 1.5),
            1.3,
            skin,
        )
        .capsule(at(0.0, 0.0, 25.0), at(3.0, 0.0, 41.0), 3.3, skin)
        .capsule(at(3.0, -4.5, 41.0), at(5.0, -6.5, 26.0), 1.4, skin)
        .capsule(
            at(5.0, -6.5, 26.0),
            at(hand_forward - stride * 0.5, -5.0, hand_up),
            1.1,
            skin,
        )
        .capsule(at(3.0, 4.5, 41.0), at(5.0, 6.5, 26.0), 1.4, skin)
        .capsule(
            at(5.0, 6.5, 26.0),
            at(hand_forward + stride * 0.5, 5.0, hand_up),
            1.1,
            skin,
        )
        .ellipsoid(at(6.0, 0.0, 47.0), [3.6, 3.6, 5.4], skin)
        .ellipsoid(at(9.0, -1.4, 47.5), [1.0, 1.0, 1.8], plain(COAL))
        .ellipsoid(at(9.0, 1.4, 47.5), [1.0, 1.0, 1.8], plain(COAL))
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}
