//! What people build onto the train itself: driving wheels, iron over the windows and the sides, and
//! shelves.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    models::{CAR, FLOOR},
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

/// Pictures of one turn of the driving wheels.
pub const TURNS: u8 = 8;
/// On the title a 45° step would make six identical spokes appear to turn 15° backwards.
pub const TITLE_TURNS: u8 = 24;
/// Steps in which the bars before a window give way.
pub const BENDS: u8 = 3;
/// How far around the wheel somebody has to go to be where they were, in tiles.
pub const AROUND: f32 = TAU * 10.0 / 16.0;

const BAR: Material = plain(IRON).grimy(0.5).rusty(0.35);
const FRAME: Material = plain(IRON).grimy(0.8).rusty(0.5);
const SHEET: Material = plain(STONE).grimy(0.8).rusty(0.3);
const RIVET: Material = plain(BRASS).grimy(0.2);
/// The side of a closed car that faces the viewer, as in `hull`.
const NEAR: f32 = 69.0;

/// The two driving wheels on the near side of the engine. The first ones are cold iron with a bare hub.
/// The next ones pull together on a rod, and the last ones are larger and have a piston.
pub fn wheels(level: u8, turn: u8, frames: u8) -> Model {
    let radius = [9.0, 10.0, 12.0][usize::from(level.min(2))];
    let angle = f32::from(turn) / f32::from(frames) * TAU;
    // The upper side runs ahead, which is -y.
    let around = |angle: f32, away: f32| Vec2::new(-angle.sin(), angle.cos()) * away;
    let spokes = match level {
        0 => FRAME,
        _ => plain(RED).grimy(0.3),
    };
    let tyre = match level {
        0 => plain(IRON).grimy(0.9).rusty(0.7),
        1 => plain(IRON).grimy(0.2),
        _ => plain(PALE).grimy(0.3),
    };
    let mut model = Model::new();
    for middle in [15.0, -15.0] {
        let at = |x: f32, by: Vec2| [x, middle + by.x, radius + by.y];
        model = model.cylinder([0.0, middle, radius], 0, radius - 1.0, 1.0, plain(COAL));
        for part in 0..16 {
            let [from, to] = [part, part + 1].map(|it| angle + it as f32 / 16.0 * TAU);
            model = model.capsule(
                at(2.4, around(from, radius - 1.2)),
                at(2.4, around(to, radius - 1.2)),
                1.4,
                tyre,
            );
        }
        for spoke in 0..6 {
            let way = angle + spoke as f32 / 6.0 * TAU;
            model = model.capsule(
                at(2.6, around(way, 1.0)),
                at(2.6, around(way, radius - 2.0)),
                0.9,
                spokes,
            );
        }
        model = match level {
            0 => model.cylinder([2.0, middle, radius], 0, 1.8, 2.0, plain(COAL)),
            1 => model.cylinder([2.0, middle, radius], 0, 2.6, 3.0, RIVET),
            _ => model
                .cylinder([2.0, middle, radius], 0, 3.6, 2.4, RIVET)
                .ellipsoid([4.4, middle, radius], [2.0, 3.0, 3.0], RIVET),
        };
    }
    if level > 0 {
        let pin = around(angle, radius * 0.55);
        let ends = [15.0, -15.0].map(|middle| [6.6, middle + pin.x, radius + pin.y]);
        model = model.capsule(ends[0], ends[1], 1.3, plain(PALE).grimy(0.3));
        for [x, y, z] in ends {
            model = model.cylinder([x - 1.6, y, z], 0, 2.1, 3.4, RIVET);
        }
        if level > 1 {
            let [x, y, z] = ends[1];
            let slides = -34.0 + pin.x * 0.8;
            model = model
                .capsule(
                    [x + 1.6, y, z],
                    [x + 1.6, slides, radius],
                    1.2,
                    plain(PALE).grimy(0.2),
                )
                .cylinder([5.0, -46.0, radius], 1, 4.6, 14.0, plain(RED).grimy(0.4))
                .cylinder([5.0, -47.0, radius], 1, 5.2, 2.0, RIVET)
                .cylinder([5.0, -33.0, radius], 1, 5.2, 2.0, RIVET);
        }
    }
    model.outlined()
}

/// A stroke down the middle of each bar on the drawing.
pub const BAR_SPACING: f32 = 5.;

/// A grille in a window of the far side. The middle of the window is the origin, and the floor.
pub fn bars(bend: u8) -> Model {
    let push = f32::from(bend) * 1.9;
    let mut model = Model::new()
        .cuboid([-1.6, -13.0, 23.0], [1.4, 13.0, 25.0], FRAME)
        .cuboid([-1.6, -13.0, 41.0], [1.4, 13.0, 43.0], FRAME);
    for (index, bar) in (-2..=2).enumerate() {
        let y = bar as f32 * BAR_SPACING;
        // Those in the middle get most of it, and give way to the side.
        let share = [0.3, 0.8, 1.0, 0.7, 0.2][index];
        let aside = [-0.3, -1.0, 0.6, 1.0, 0.2][index] * f32::from(bend);
        let belly = [-0.2 + push * share, y + aside, 32.0];
        model = model.capsule([-0.2, y, 24.0], belly, 0.9, BAR).capsule(
            belly,
            [-0.2, y, 42.0],
            0.9,
            BAR,
        );
    }
    for y in [-12.0, 12.0] {
        for z in [24.0, 42.0] {
            model = model.ellipsoid([1.4, y, z], [0.8, 1.0, 1.0], RIVET);
        }
    }
    model
}

/// A sheet of iron over the lower half of the same window, with a row of rivets around it.
pub fn plate() -> Model {
    let mut model = Model::new()
        .cuboid([0.0, -14.0, 20.0], [2.4, 14.0, 33.0], SHEET)
        .cuboid(
            [0.0, -14.4, 32.0],
            [3.2, 14.4, 34.0],
            plain(IRON).grimy(0.3),
        );
    for step in 0..6 {
        let y = -12.0 + step as f32 * 4.8;
        for z in [22.0, 30.0] {
            model = model.ellipsoid([2.4, y, z], [0.9, 1.0, 1.0], RIVET);
        }
    }
    model
}

/// A board at the height of the sill, on two brackets.
pub fn shelf() -> Model {
    let mut model = Model::new()
        .cuboid(
            [0.0, -11.5, 22.0],
            [11.0, 11.5, 24.0],
            textured(WOOD, Texture::Planks(0, 5.5)).grimy(0.3),
        )
        .cuboid([10.4, -11.5, 21.6], [11.4, 11.5, 24.4], plain(DARK_WOOD));
    for y in [-8.0, 8.0] {
        model = model
            .cuboid([0.0, y - 0.8, 13.0], [1.2, y + 0.8, 22.0], BAR)
            .capsule([0.8, y, 14.0], [9.0, y, 21.0], 0.9, BAR);
    }
    model
}

/// The windows of a closed car as they are cut into its near side: from where to where along it, how
/// low and how high, and how far out.
const PANES: [([f32; 2], [f32; 2], f32); 4] = [
    ([8.0, 26.0], [37.0, 54.0], 3.0),
    ([41.0, 59.0], [37.0, 54.0], 3.0),
    ([73.0, 91.0], [37.0, 54.0], 3.0),
    // In the door.
    ([104.0, 120.0], [37.0, 50.0], 4.2),
];

/// The bars of a closed car, to lay over its picture.
pub fn hull_bars() -> Model {
    let mut model = Model::new();
    for ([from, to], [low, high], out) in PANES {
        let x = NEAR + out;
        for z in [low, high - 1.6] {
            model = model.cuboid([x, from, z], [x + 1.4, to, z + 1.6], FRAME.snowed(0.3));
        }
        let count = ((to - from) / 4.0) as i32;
        for bar in 0..count {
            let y = from + 2.2 + bar as f32 * (to - from - 4.4) / (count - 1) as f32;
            model = model.cylinder([x + 0.7, y, low], 2, 0.9, high - low, BAR);
        }
    }
    model
}

/// Sheets of iron over the same side, with rows of rivets. The door and the number stay free.
pub fn hull_plates() -> Model {
    const SHEETS: [[f32; 2]; 4] = [[-1.0, 31.0], [34.0, 64.0], [67.0, 92.0], [129.0, CAR + 1.0]];
    let sheet = plain(STONE).grimy(0.7).rusty(0.35).snowed(0.2);
    let x = NEAR + 4.0;
    let rivets = |mut model: Model, [from, to]: [f32; 2], z: f32| {
        let count = ((to - from) / 5.0) as i32;
        for index in 0..=count {
            let y = from + 2.0 + index as f32 * (to - from - 4.0) / count as f32;
            model = model.ellipsoid([x, y, z], [0.9, 1.0, 1.0], RIVET);
        }
        model
    };
    let mut model = Model::new();
    for along in SHEETS {
        let [from, to] = along;
        model = model
            .cuboid([NEAR + 2.0, from, 8.0], [x, to, 25.0], sheet)
            .cuboid([NEAR + 2.0, from, 25.0], [x + 0.6, to, 26.4], BAR);
        model = rivets(rivets(model, along, 10.5), along, 22.5);
        if to < 100.0 {
            model = model.cuboid([NEAR + 2.0, from, 34.0], [x + 0.6, to, 43.0], sheet);
            model = rivets(rivets(model, along, 36.0), along, 41.0);
        }
    }
    model
}

/// Iron around the foot of a machine that takes so many tiles. The stove gets a rail of brass.
pub fn guard(size: IVec2, is_a_stove: bool) -> Model {
    let half = size.as_vec2() * 8.0 - 0.4;
    let (sheet, edge, top) = match is_a_stove {
        true => (plain(BRASS).grimy(0.6), plain(BRASS).grimy(0.1), 5.0),
        false => (SHEET, plain(IRON).grimy(0.2), 8.0),
    };
    let mut model = Model::new()
        .cuboid([half.x - 1.6, -half.y, 0.0], [half.x, half.y, top], sheet)
        .cuboid([-half.x, half.y - 1.6, 0.0], [half.x, half.y, top], sheet)
        .cuboid(
            [half.x - 2.0, -half.y, top],
            [half.x + 0.4, half.y + 0.4, top + 1.4],
            edge,
        )
        .cuboid(
            [-half.x, half.y - 2.0, top],
            [half.x + 0.4, half.y + 0.4, top + 1.4],
            edge,
        );
    let row = |length: f32| {
        let count = (length / 5.0) as i32;
        (0..=count).map(move |at| -length / 2.0 + at as f32 * length / count as f32)
    };
    for y in row(half.y * 2.0 - 4.0) {
        model = model.ellipsoid([half.x, y, top * 0.5], [0.9, 1.0, 1.0], RIVET);
    }
    for x in row(half.x * 2.0 - 4.0) {
        model = model.ellipsoid([x, half.y, top * 0.5], [1.0, 0.9, 1.0], RIVET);
    }
    model
}

/// How high over the ground the board of a shelf is.
pub const BOARD: f32 = FLOOR + 24.0;
