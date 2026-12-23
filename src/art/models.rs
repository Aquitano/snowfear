//! Every object in the game as a model. Origins sit on the floor at the centre of the footprint.

use bevy::prelude::*;

use super::{
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};
use crate::train::CAR_LENGTH;

const DECK: Material = textured(IRON, Texture::Plates(24.0, 16.0))
    .grimy(1.0)
    .rusty(0.4);
const PANELS: Material = textured(LINING, Texture::Plates(17.0, 23.0))
    .grimy(1.0)
    .rusty(0.3);
const FRAME: Material = plain(IRON).grimy(0.8).rusty(0.35);
const FROSTED: Material = plain(IRON).snowed(0.95);
const SNOWY: Material = textured(SNOW, Texture::Snow);
const JACKET: Material = plain(OCHRE).grimy(0.9);
const LAMP: Material = textured(LAMPLIGHT, Texture::Glowing);

/// Height of a train floor above the snow.
pub const FLOOR: f32 = 12.0;
const CEILING: f32 = FLOOR + 52.0;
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

pub fn chair() -> Model {
    legs(Model::new(), [4.0, 4.0], 12.0, plain(WOOD))
        .cuboid([-5.5, -5.5, 11.0], [5.5, 5.5, 13.0], plain(WOOD))
        .cuboid([-4.5, -4.5, 13.0], [4.5, 4.5, 14.5], plain(RED))
        .cuboid([-5.5, -5.5, 13.0], [-3.5, -3.5, 27.0], plain(WOOD))
        .cuboid([-5.5, 3.5, 13.0], [-3.5, 5.5, 27.0], plain(WOOD))
        .cuboid([-5.5, -5.5, 23.0], [-3.5, 5.5, 28.0], plain(WOOD))
        .cuboid([-5.5, -5.5, 17.0], [-4.0, 5.5, 20.0], plain(WOOD))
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
    let pillar = 8.0;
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
        let forward = Vec2::from_angle(direction as f32 * std::f32::consts::FRAC_PI_4);
        Self {
            forward,
            right: -forward.perp(),
        }
    }

    fn at(&self, forward: f32, right: f32, up: f32) -> Vec3 {
        (self.forward * forward + self.right * right).extend(up)
    }
}

/// Frames 0 to 3 walk, frame 4 swings the pry bar or shovel.
pub fn survivor(direction: u8, frame: u8, load: u8, has_bar: bool) -> Model {
    let facing = Facing::new(direction);
    let at = |forward, right, up| facing.at(forward, right, up);
    let stride = [0.0, 4.5, 0.0, -4.5, 2.0][frame as usize];
    let bob = if frame == 1 || frame == 3 { -1.0 } else { 0.0 };
    let swinging = frame == 4;
    let tool = plain(if has_bar { RED } else { WOOD });

    let mut model = Model::new()
        .capsule(
            at(0.0, -2.4, 15.0),
            at(stride, -2.4, 4.0),
            2.0,
            plain(DENIM).grimy(1.0),
        )
        .capsule(at(0.0, 2.4, 15.0), at(-stride, 2.4, 4.0), 2.0, plain(DENIM))
        .capsule(
            at(stride - 0.5, -2.4, 2.4),
            at(stride + 1.6, -2.4, 2.2),
            2.3,
            plain(LEATHER),
        )
        .capsule(
            at(-stride - 0.5, 2.4, 2.4),
            at(-stride + 1.6, 2.4, 2.2),
            2.3,
            plain(LEATHER),
        )
        .capsule(
            at(0.0, -1.2, 17.0 + bob),
            at(0.0, -1.2, 25.0 + bob),
            4.0,
            JACKET,
        )
        .capsule(
            at(0.0, 1.2, 17.0 + bob),
            at(0.0, 1.2, 25.0 + bob),
            4.0,
            JACKET,
        )
        .ellipsoid(at(0.4, 0.0, 28.5 + bob), [4.6, 4.6, 2.2], plain(RED))
        .capsule(
            at(-3.8, 1.5, 28.0 + bob),
            at(-5.0 - stride.abs() * 0.4, 2.5, 22.0 + bob),
            1.2,
            plain(RED),
        )
        .ellipsoid(at(0.0, 0.0, 34.0 + bob), [5.2, 5.2, 5.6], JACKET)
        .ellipsoid(at(1.3, 0.0, 33.6 + bob), [4.9, 4.9, 4.9], plain(LINEN))
        .ellipsoid(at(3.1, 0.0, 33.2 + bob), [4.0, 4.0, 4.3], plain(SKIN))
        .ellipsoid(at(6.2, -1.7, 33.8 + bob), [0.9, 0.9, 1.3], plain(COAL))
        .ellipsoid(at(6.2, 1.7, 33.8 + bob), [0.9, 0.9, 1.3], plain(COAL))
        .capsule(
            at(0.0, -5.4, 26.0 + bob),
            at(-stride * 0.8, -6.4, 17.5 + bob),
            1.9,
            JACKET,
        )
        .ellipsoid(
            at(-stride * 0.8, -6.4, 16.0 + bob),
            [1.9, 1.9, 1.9],
            plain(LEATHER),
        )
        .shadow([0.0, 0.0], [8.0, 8.0])
        .outlined();
    if load > 0 {
        let bulk = 2.4 + load as f32 * 1.1;
        model = model.ellipsoid(
            at(-5.0 - load as f32 * 0.7, 0.0, 22.0 + bob),
            [bulk, bulk, bulk + 2.0],
            plain(GREEN),
        );
    }
    if swinging {
        model
            .capsule(at(0.0, 5.4, 26.0), at(7.0, 3.5, 23.0), 1.9, JACKET)
            .ellipsoid(at(8.0, 3.0, 23.0), [2.0, 2.0, 2.0], plain(LEATHER))
            .capsule(at(8.0, 3.0, 23.0), at(18.0, -3.0, 20.0), 1.2, tool)
            .ellipsoid(at(18.5, -3.4, 20.0), [2.4, 2.4, 2.4], plain(IRON))
    } else {
        model
            .capsule(
                at(0.0, 5.4, 26.0 + bob),
                at(stride * 0.8, 6.4, 17.5 + bob),
                1.9,
                JACKET,
            )
            .ellipsoid(
                at(stride * 0.8, 6.4, 16.0 + bob),
                [1.9, 1.9, 1.9],
                plain(LEATHER),
            )
            .capsule(
                at(stride * 0.8 - 2.0, 6.8, 11.0 + bob),
                at(stride * 0.8 + 3.0, 6.8, 21.0 + bob),
                1.0,
                tool,
            )
    }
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
