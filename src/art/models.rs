//! Every object in the game as a model. Origins sit on the floor at the centre of the footprint.

use bevy::math::Vec2;

use super::{
    cars::{Lining, dress, lining},
    palette::*,
    raster::{Material, Model, Texture, cut, plain, textured},
};
use crate::train::{CAR_LENGTH, Compartment, DOOR_HALF, DOOR_Y};

const DECK: Material = textured(IRON, Texture::Plates(24.0, 16.0))
    .grimy(1.0)
    .rusty(0.4);
const PANELS: Material = textured(LINING, Texture::Plates(17.0, 23.0))
    .grimy(1.0)
    .rusty(0.3);
const FRAME: Material = plain(IRON).grimy(0.8).rusty(0.35);
const FROSTED: Material = plain(IRON).snowed(0.95);
const SNOWY: Material = textured(SNOW, Texture::Snow);
pub const LAMP: Material = textured(LAMPLIGHT, Texture::Glowing);

/// Height of a train floor above the snow.
pub const FLOOR: f32 = 12.0;
/// Between two windows on the far side of a car.
const PILLAR: f32 = 8.0;
pub const CEILING: f32 = FLOOR + 52.0;
pub const CAR: f32 = CAR_LENGTH * 16.0;
/// Clear gap between the doorposts, measured along a car in pixels.
pub const SILL: [f32; 2] = [(DOOR_Y - DOOR_HALF) * 16.0, (DOOR_Y + DOOR_HALF) * 16.0];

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

/// Four people in front of something pale.
pub fn portrait() -> Model {
    let mut model = Model::new()
        .cuboid([0.0, -6.5, 5.0], [1.5, 6.5, 19.0], plain(BRASS).grimy(0.5))
        .cuboid([1.5, -5.0, 6.5], [2.0, 5.0, 17.5], plain(PAPER));
    for (y, top) in [(-3.4, 14.0), (-1.2, 15.0), (1.2, 12.0), (3.2, 11.0)] {
        model = model
            .cuboid([2.0, y - 1.0, 6.5], [2.3, y + 1.0, top - 2.0], plain(COAL))
            .cuboid([2.0, y - 0.7, top - 2.0], [2.4, y + 0.7, top], plain(SKIN));
    }
    model.outlined()
}

pub fn toy_train() -> Model {
    let mut model = Model::new();
    for (y, length, paint) in [(-5.5, 2.4, RED), (0.0, 2.0, GREEN), (5.0, 2.0, OCHRE)] {
        model = model
            .cuboid(
                [-1.8, y - length, 1.0],
                [1.8, y + length, 4.5],
                plain(paint),
            )
            .cylinder([-2.2, y - 1.2, 1.2], 0, 1.2, 4.4, plain(COAL))
            .cylinder([-2.2, y + 1.2, 1.2], 0, 1.2, 4.4, plain(COAL));
    }
    model
        .cuboid([-1.6, -5.0, 4.5], [1.6, -3.4, 8.0], plain(RED))
        .cylinder([0.0, -7.0, 4.5], 2, 0.9, 3.0, plain(COAL))
        .shadow([0.0, 0.0], [5.0, 9.0])
        .outlined()
}

/// Boards of different lengths, three to a layer.
pub fn planks(count: usize) -> Model {
    let mut model = Model::new();
    for index in 0..count {
        let (layer, beside) = ((index / 3) as f32, (index % 3) as f32 - 1.0);
        let along = 9.0 - (index * 5 % 4) as f32;
        let x = beside * 4.0 + layer * 0.6;
        let ramp = if index % 4 == 1 { DARK_WOOD } else { WOOD };
        model = model.cuboid(
            [x - 1.7, -along, layer * 2.6],
            [x + 1.7, along - 1.0, layer * 2.6 + 2.2],
            plain(ramp).snowed(if count > 3 { 0.4 } else { 0.0 }),
        );
    }
    model.shadow([0.0, 0.0], [8.0, 11.0]).outlined()
}

/// Height of the tube above the floor.
pub const HANGING_LAMP: f32 = 38.0;

pub fn hanging_lamp() -> Model {
    strip_light(7., LAMP)
}

/// Twin insulated drop wires and an enamel strip with a caged diffuser.
pub fn strip_light(half: f32, tube: Material) -> Model {
    let tin = plain(GREEN).grimy(0.73).rusty(0.23);
    let z = HANGING_LAMP;
    let mut m = Model::new()
        .cuboid([-half, -2.5, z + 1.], [half, 2.5, z + 4.], tin)
        .cuboid([-half + 1., -2.7, z - 1.], [half - 1., 2.7, z + 1.6], tube)
        .cuboid(
            [-half + 2.5, -0.75, z + 4.],
            [half - 2.5, 0.75, z + 4.4],
            tube,
        );
    for s in [-1., 1.] {
        let x = s * (half - 1.);
        m = m
            .cylinder([x, 0., z + 4.], 2, 0.5, 10., plain(COAL))
            .cuboid([x - 1., -2.6, z - 1.5], [x + 1., 2.6, z + 3.5], tin);
        let x = s * (half - 2.) * 0.52;
        m = m.cuboid(
            [x - 0.44, -2.2, z - 1.3],
            [x + 0.44, 2.2, z + 2.],
            plain(IRON),
        );
    }
    m.outlined()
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

/// Floor, running gear and the far wall of one car, seen when it is cut open.
pub fn car_shell(car: Compartment) -> Model {
    room(car, true)
}

fn room(car: Compartment, has_wheels: bool) -> Model {
    let Lining {
        floor,
        carpet,
        lower,
        upper,
        frame,
    } = lining(car);
    let far = |z: f32| [-4.0, 0.0, z];
    let mut model = Model::new().cuboid([0.0, 0.0, 9.0], [64.0, CAR, FLOOR], floor);
    if has_wheels {
        model = model.cuboid([0.0, 0.0, 2.0], [66.0, CAR, 9.0], plain(COAL).snowed(0.3));
    }
    model = model
        .cuboid([22.0, 24.0, FLOOR], [46.0, CAR - 40.0, FLOOR + 0.5], carpet)
        .cuboid(far(FLOOR), [0.0, CAR, FLOOR + 22.0], lower)
        .cuboid(far(FLOOR), [1.0, CAR, FLOOR + 4.0], frame)
        .cuboid(far(FLOOR + 21.5), [1.6, CAR, FLOOR + 24.0], frame)
        .cuboid(far(FLOOR + 42.0), [0.0, CAR, CEILING], upper)
        .cylinder(
            [1.5, 0.0, FLOOR + 47.0],
            1,
            1.6,
            CAR,
            plain(RUST).grimy(0.8),
        )
        .cylinder([1.2, 0.0, FLOOR + 43.6], 1, 0.9, CAR, frame)
        .cuboid([-5.0, -4.0, CEILING], [1.0, CAR, CEILING + 2.0], FROSTED);
    let pillar = PILLAR;
    let bay = (CAR - pillar) / 4.0;
    for window in 0..5 {
        let y = window as f32 * bay;
        model = model
            .cuboid(
                [-4.0, y, FLOOR + 24.0],
                [0.0, y + pillar, FLOOR + 42.0],
                upper,
            )
            .cuboid([-1.0, y, FLOOR], [1.0, y + 1.5, CEILING], frame)
            .cuboid(
                [-1.0, y + pillar - 1.5, FLOOR],
                [1.0, y + pillar, CEILING],
                frame,
            );
    }
    let wheels = [30.0, CAR - 30.0].into_iter().filter(|_| has_wheels);
    for y in wheels {
        model = model
            .cylinder([56.0, y - 11.0, 6.0], 0, 6.0, 8.0, plain(IRON).snowed(0.4))
            .cylinder([56.0, y + 11.0, 6.0], 0, 6.0, 8.0, plain(IRON).snowed(0.4));
    }
    dress(model, car)
}

/// A part of the wall that is cut away in the flat pictures.
fn near(y: [f32; 2], z: [f32; 2]) -> ([f32; 3], [f32; 3]) {
    ([64.0, y[0], z[0]], [68.0, y[1], z[1]])
}

/// That wall for somebody who stands in the car, without its door. What stands behind the panes is left out,
/// so that one looks through them.
pub fn near_side(car: Compartment) -> Model {
    let Lining {
        lower,
        upper,
        frame,
        ..
    } = lining(car);
    let mut model = Model::new();
    let mut put = |(min, max): ([f32; 3], [f32; 3]), material: Material| {
        model = std::mem::take(&mut model).cuboid(min, max, material);
    };
    let [start, end] = SILL;
    // The panes are where they are on the outside.
    for y in [[0.0, start], [end, CAR]] {
        put(near(y, [FLOOR, 38.0]), lower);
        put(near(y, [53.0, CEILING]), upper);
    }
    for y in [
        [0.0, 9.0],
        [25.0, 42.0],
        [58.0, 74.0],
        [90.0, start],
        [end, CAR],
    ] {
        put(near(y, [38.0, 53.0]), upper);
    }
    let rail = |z: [f32; 2]| ([62.6, 0.0, z[0]], [64.0, start, z[1]]);
    put(rail([36.0, 38.4]), frame);
    put(rail([53.0, 54.6]), frame);
    for y in [start - 2.0, end] {
        put(([62.0, y, FLOOR], [64.0, y + 2.0, CEILING]), frame);
    }
    // The sill of the door.
    put(near([start, end], [9.0, FLOOR]), frame);
    model
}

/// Where the side door is while it is open: out of the wall and along it, with its pane before a window.
pub const PUSHED: Vec2 = Vec2::new(4.5, -37.0);

/// The side door, with its pane.
pub fn side_door() -> Model {
    let [start, end] = SILL;
    let door = textured(HULL, Texture::Plates(11.0, 40.0))
        .grimy(0.8)
        .rusty(0.4);
    let stripe = textured(OCHRE, Texture::Flaking(IRON)).grimy(0.7);
    [
        ([start, 105.0], [FLOOR, CEILING]),
        ([119.0, end], [FLOOR, CEILING]),
        ([105.0, 119.0], [FLOOR, 38.0]),
        ([105.0, 119.0], [49.0, CEILING]),
    ]
    .into_iter()
    .fold(Model::new(), |model, (y, z)| {
        let (min, max) = near(y, z);
        model.cuboid(min, max, door)
    })
    .cuboid([63.4, start, FLOOR], [64.0, end, FLOOR + 4.0], stripe)
    .cuboid([61.5, 103.0, 28.0], [64.0, 105.0, 37.0], plain(BRASS))
}

/// The same car for somebody who stands in it, with its ends and its ceiling. `near_side` and `side_door` are
/// kept apart, because both can be open.
pub fn whole_car(car: Compartment, is_last: bool) -> Model {
    let Lining { upper, frame, .. } = lining(car);
    // Its wheels belong to the hull.
    let mut model = room(car, false);
    let mut put = |(min, max): ([f32; 3], [f32; 3]), material: Material| {
        model = std::mem::take(&mut model).cuboid(min, max, material);
    };
    // The way to the next car.
    for x in [[0.0, 16.0], [48.0, 64.0]] {
        put(([x[0], CAR - 3.0, FLOOR], [x[1], CAR, CEILING]), upper);
    }
    let lintel = if is_last { FLOOR + 42.0 } else { FLOOR + 46.0 };
    put(([16.0, CAR - 3.0, lintel], [48.0, CAR, CEILING]), upper);
    if is_last {
        // Through its window one looks back over the line.
        put(([16.0, CAR - 3.0, FLOOR], [48.0, CAR, FLOOR + 22.0]), upper);
        put(
            ([15.0, CAR - 4.0, FLOOR + 21.0], [49.0, CAR, FLOOR + 23.0]),
            frame,
        );
    }
    if car != Compartment::Living {
        let above = ([16.0, -4.0, FLOOR + 46.0], [48.0, 0.0, CEILING]);
        put(above, upper);
    }
    put(
        ([0.0, 0.0, CEILING], [64.0, CAR, CEILING + 2.0]),
        if car == Compartment::Living {
            textured(WOOD, Texture::Planks(0, 5.0)).grimy(0.65)
        } else {
            upper.grimy(1.0)
        },
    );
    for rib in 0..5 {
        let y = rib as f32 * (CAR - PILLAR) / 4.0 + PILLAR / 2.0;
        let rib = ([0.0, y - 1.5, CEILING - 2.5], [64.0, y + 1.5, CEILING]);
        put(rib, frame);
    }
    // The roof is bent down to the walls.
    let high = CEILING - 7.0;
    model
        .carved(
            [0.0, 0.0, high],
            [9.0, CAR, CEILING],
            &[cut([7.0, 0.0, -9.0], [0.0, 0.0, high])],
            upper,
        )
        .carved(
            [55.0, 0.0, high],
            [64.0, CAR, CEILING],
            &[cut([-7.0, 0.0, -9.0], [64.0, 0.0, high])],
            upper,
        )
}

/// The shutter of a window on the far side, which has come open and beats in the wind. It hangs from
/// the frame at the back end of the window, whose middle is the origin.
pub fn shutter(swing: u8) -> Model {
    let half = 13.0;
    let angle = [0.35_f32, 0.75, 1.15][usize::from(swing).min(2)];
    let (out, along) = angle.sin_cos();
    let mut model = Model::new()
        // What has blown in already, on the sill and hanging from the frame.
        .ellipsoid([1.0, -4.0, 24.0], [2.0, 8.0, 2.2], SNOWY)
        .ellipsoid([1.4, 6.0, 24.0], [1.8, 5.0, 1.6], SNOWY);
    for (y, length) in [(-10.0, 5.0), (-3.0, 3.0), (2.0, 6.0), (8.0, 4.0)] {
        let top = [0.6, y, 42.0];
        model = model.capsule(top, [0.6, y, 42.0 - length], 0.9, plain(SNOW));
    }
    for step in 0..26 {
        let from_hinge = step as f32;
        let (x, y) = (0.6 + from_hinge * out, half - from_hinge * along);
        let is_edge = !(2..24).contains(&step);
        for (low, high) in [(24.0, 27.0), (27.0, 39.0), (39.0, 42.0)] {
            let is_rail = is_edge || high - low < 4.0;
            let boards = if (step / 5) % 2 == 0 { TEAL } else { HULL };
            let material = match is_rail {
                true => FRAME,
                false => plain(boards).snowed(0.25),
            };
            let thick = if is_rail { 1.8 } else { 1.2 };
            model = model.cuboid([x, y - 1.2, low], [x + thick, y + 0.6, high], material);
        }
    }
    model.outlined()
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
    let [start, end] = SILL;
    let sides = Model::new()
        .cuboid([64.0, 0.0, 4.0], [69.0, start, top], edge)
        .cuboid([64.0, end, 4.0], [69.0, CAR, top], edge)
        .cuboid([64.0, start, 4.0], [70.0, end, FLOOR + 1.0], stripe)
        .cuboid([64.0, start - 3.0, top], [69.0, start, top + 1.0], LAMP)
        .cuboid([64.0, end, top], [69.0, end + 3.0, top + 1.0], LAMP);
    if has_rear_door {
        sides
            .cuboid([0.0, CAR, 4.0], [16.0, CAR + 3.0, top], edge)
            .cuboid([48.0, CAR, 4.0], [69.0, CAR + 3.0, top], edge)
    } else {
        sides.cuboid([0.0, CAR, 4.0], [69.0, CAR + 3.0, top], edge)
    }
}

/// Drop-down treads. The two illuminated ends show the clear width of
/// the opening even in a blizzard, from either side of the door.
pub fn boarding_steps(lamp: Material) -> Model {
    let edge = textured(OCHRE, Texture::Flaking(IRON)).grimy(0.55);
    let half = DOOR_HALF * 16.;
    let mut m = Model::new().shadow([12., 0.], [14., half + 2.]);
    for step in 0..3 {
        let x = 4. + step as f32 * 6.;
        let z = FLOOR - step as f32 * 4.;
        m = m.cuboid([x, -half, 0.], [x + 6., half, z], DECK).cuboid(
            [x + 4., -half, z - 1.5],
            [x + 6., half, z + 0.25],
            edge,
        );
        for sign in [-1., 1.] {
            let y = sign * (half - 1.7);
            m = m.cuboid([x, y - 1.5, z], [x + 5.2, y + 1.5, z + 1.], lamp);
        }
    }
    m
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

/// Boards along the far wall, under a window.
pub fn panelling() -> Model {
    Model::new()
        .cuboid(
            [0.0, -14.0, 1.0],
            [1.6, 14.0, 15.0],
            textured(WOOD, Texture::Planks(2, 4.6)).grimy(0.5),
        )
        .cuboid([0.0, -14.4, 14.0], [2.4, 14.4, 16.0], plain(DARK_WOOD))
}

pub fn gangway() -> Model {
    let bellows = textured(RUBBER, Texture::Folds(4.0)).snowed(0.2);
    Model::new()
        .cuboid([16.0, 0.0, 6.0], [48.0, 16.0, FLOOR], DECK)
        .cuboid([13.0, 0.0, 6.0], [16.0, 16.0, FLOOR + 10.0], bellows)
        .cuboid([48.0, 0.0, 6.0], [51.0, 16.0, FLOOR + 4.0], bellows)
        .roofed([13.0, 0.0, CEILING], [51.0, 16.0, CEILING + 6.0])
}

/// The bellows between two cars all the way round, for whoever walks through them.
pub fn whole_gangway() -> Model {
    let bellows = textured(RUBBER, Texture::Folds(4.0));
    let (from, to) = (-1.0, 17.0);
    gangway()
        .cuboid([12.0, from, FLOOR], [16.0, to, FLOOR + 46.0], bellows)
        .cuboid([48.0, from, FLOOR], [52.0, to, FLOOR + 46.0], bellows)
        .cuboid(
            [12.0, from, FLOOR + 46.0],
            [52.0, to, FLOOR + 50.0],
            bellows,
        )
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

pub fn locker() -> Model {
    let front = plain(DENIM).grimy(1.0).rusty(0.6);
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
