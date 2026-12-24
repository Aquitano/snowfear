//! What the fire is worked with, and small things that are made on a bench.

use bevy::prelude::*;

use super::{
    models::LAMP,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};
use crate::{arms::Part, fire::Notch};

const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.3);
const HOT: Material = textured(EMBER, Texture::Glowing);

/// A lever on a brass plate with three marks. It hangs on the wall and faces the car.
pub fn regulator(notch: Notch) -> Model {
    let mark = |ramp, is_on| {
        if is_on {
            textured(ramp, Texture::Glowing)
        } else {
            plain(ramp)
        }
    };
    let lean = match notch {
        Notch::Low => Vec2::new(-8.0, 3.5),
        Notch::Normal => Vec2::new(0.0, 10.0),
        Notch::Full => Vec2::new(8.0, 3.5),
    };
    Model::new()
        .cuboid([-1.6, 0.0, 0.0], [1.6, 2.0, 22.0], STEEL)
        .cuboid(
            [-10.0, 0.0, 20.0],
            [10.0, 1.6, 40.0],
            plain(BRASS).grimy(0.6),
        )
        .cuboid([-9.0, 1.6, 21.0], [9.0, 2.0, 39.0], plain(COAL))
        .cuboid(
            [-8.6, 2.0, 25.0],
            [-5.6, 2.6, 28.0],
            mark(GREEN, notch == Notch::Low),
        )
        .cuboid(
            [-1.5, 2.0, 35.0],
            [1.5, 2.6, 38.0],
            mark(OCHRE, notch == Notch::Normal),
        )
        .cuboid(
            [5.6, 2.0, 25.0],
            [8.6, 2.6, 28.0],
            mark(FLARE, notch == Notch::Full),
        )
        .capsule(
            [0.0, 3.0, 25.0],
            [lean.x * 0.8, 4.0, 25.0 + lean.y],
            1.1,
            plain(PALE),
        )
        .ellipsoid(
            [lean.x * 0.9, 4.4, 25.0 + lean.y * 1.1],
            [2.2, 2.0, 2.2],
            plain(RED),
        )
        .outlined()
}

/// The red wheel that lets the steam out, on the far wall.
pub fn steam_valve() -> Model {
    let mut model = Model::new()
        .cylinder([1.5, 0.0, 6.0], 2, 1.8, 40.0, STEEL)
        .cylinder([1.5, 0.0, 18.0], 2, 2.8, 6.0, plain(BRASS))
        .cylinder([2.0, 0.0, 21.0], 0, 1.4, 5.0, plain(IRON));
    for spoke in 0..8 {
        let turn = Vec2::from_angle(spoke as f32 * std::f32::consts::FRAC_PI_4) * 6.0;
        let next = Vec2::from_angle((spoke + 1) as f32 * std::f32::consts::FRAC_PI_4) * 6.0;
        model = model.capsule(
            [7.0, turn.x, 21.0 + turn.y],
            [7.0, next.x, 21.0 + next.y],
            1.1,
            plain(RED),
        );
        if spoke % 2 == 0 {
            model = model.capsule(
                [7.0, 0.0, 21.0],
                [7.0, turn.x, 21.0 + turn.y],
                0.7,
                plain(RED),
            );
        }
    }
    model.outlined()
}

/// The heating of a car: a radiator pipe with a small wheel.
pub fn heating_switch(is_on: bool) -> Model {
    let pipe = if is_on { plain(RUST) } else { STEEL };
    let eye = if is_on { HOT } else { plain(COAL) };
    Model::new()
        .cylinder([-3.0, 1.5, 4.0], 2, 1.6, 38.0, pipe)
        .cylinder([3.0, 1.5, 4.0], 2, 1.6, 38.0, pipe)
        .cuboid([-5.0, 0.0, 20.0], [5.0, 3.0, 30.0], plain(BRASS).grimy(0.7))
        .cylinder([0.0, 3.0, 25.0], 1, 3.6, 1.4, plain(RED))
        .cylinder([0.0, 4.2, 25.0], 1, 1.3, 0.8, eye)
        .outlined()
}

/// The lamps of a car: a knife switch under a bulb.
pub fn lamp_switch(is_on: bool) -> Model {
    let up = if is_on { 6.0 } else { -5.0 };
    let bulb = if is_on { LAMP } else { plain(STONE) };
    Model::new()
        .cuboid([-5.0, 0.0, 16.0], [5.0, 2.0, 32.0], plain(HULL).grimy(0.8))
        .cuboid([-3.0, 2.0, 18.0], [3.0, 2.4, 30.0], plain(COAL))
        .capsule([0.0, 3.0, 24.0], [0.0, 4.0, 24.0 + up], 1.1, plain(BRASS))
        .ellipsoid([0.0, 4.4, 24.0 + up], [2.0, 1.8, 1.8], plain(OCHRE))
        .cylinder([0.0, 1.5, 32.0], 2, 1.0, 2.0, plain(IRON))
        .ellipsoid([0.0, 1.5, 36.0], [2.2, 2.2, 2.6], bulb)
        .outlined()
}

pub fn fitting(part: Part) -> Model {
    match part {
        Part::Drum => Model::new()
            .cylinder([-3.0, 0.0, 7.0], 0, 6.0, 5.0, plain(IRON))
            .cylinder([2.0, 0.0, 7.0], 0, 3.6, 1.0, plain(BRASS))
            .cylinder([3.0, 0.0, 7.0], 0, 1.2, 1.0, plain(COAL)),
        Part::Hot => Model::new()
            .cylinder([0.0, -5.0, 0.0], 2, 1.7, 8.0, plain(BRASS))
            .cylinder([0.0, 0.0, 0.0], 2, 1.7, 8.0, plain(BRASS))
            .cylinder([0.0, 5.0, 0.0], 2, 1.7, 8.0, plain(BRASS))
            .ellipsoid([0.0, -5.0, 9.0], [1.6, 1.6, 3.0], HOT)
            .ellipsoid([0.0, 0.0, 9.0], [1.6, 1.6, 3.0], HOT)
            .ellipsoid([0.0, 5.0, 9.0], [1.6, 1.6, 3.0], HOT),
        Part::Barrel => Model::new()
            .capsule([0.0, 9.0, 3.0], [0.0, -9.0, 8.0], 1.7, plain(IRON))
            .capsule([0.0, 9.0, 3.0], [0.0, 5.0, 4.1], 2.7, plain(BRASS)),
        Part::Spike => Model::new()
            .capsule([0.0, 8.0, 3.0], [0.0, 3.0, 4.4], 1.8, plain(LEATHER))
            .capsule([0.0, 3.0, 4.4], [0.0, -9.0, 8.0], 1.2, plain(PALE)),
    }
    .outlined()
}

pub fn bar() -> Model {
    Model::new()
        .capsule([0.0, 9.0, 2.0], [0.0, -7.0, 8.0], 1.2, STEEL)
        .capsule([0.0, -7.0, 8.0], [2.5, -9.0, 12.0], 1.2, STEEL)
        .outlined()
}

/// A flat tin with embers in it, for the pocket.
pub fn tin() -> Model {
    Model::new()
        .cuboid([-3.0, -5.0, 0.0], [3.0, 5.0, 7.0], plain(BRASS).grimy(0.6))
        .cuboid([3.0, -3.0, 2.0], [3.4, 3.0, 3.4], HOT)
        .cuboid([3.0, -3.0, 4.4], [3.4, 3.0, 5.6], HOT)
        .cuboid([-3.4, -5.4, 7.0], [3.4, 5.4, 8.4], plain(OCHRE))
        .outlined()
}
