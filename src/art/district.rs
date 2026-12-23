//! What is left of the heating district. The railway fed the boilers, the boilers fed the mains and
//! the mains fed everyone.

use super::{
    palette::*,
    raster::{DIGITS, Material, Model, Texture, cut, plain, textured},
    wilds::{CONCRETE, DRIFTED, STEEL, banked},
};

/// Length of one piece of the heating main, in tiles.
pub const MAIN_LENGTH: f32 = 8.0;
/// Size of a housing block, in pixels.
pub const BLOCK_HALF: [f32; 2] = [26.0, 80.0];
pub const BLOCK_BAY: f32 = 20.0;
pub const BLOCK_STOREY: f32 = 26.0;
/// Nothing far from the track needs to be taller, because the top of the screen is lower than this.
const OUT_OF_SIGHT: f32 = 114.0;

const LAGGED: Material = textured(LAGGING, Texture::Planks(1, 32.0))
    .grimy(1.0)
    .rusty(0.35)
    .snowed(0.62);
const BARE_PIPE: Material = plain(IRON).grimy(1.0).rusty(0.8).snowed(0.2);
const FROZEN: Material = plain(ICE).grimy(0.4).snowed(0.12);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MainPart {
    Whole,
    /// Burst, with everything that ran out of it frozen underneath.
    Burst,
    /// The last piece before a gap.
    Torn,
}

impl MainPart {
    pub const ALL: [MainPart; 3] = [MainPart::Whole, MainPart::Burst, MainPart::Torn];
}

const MAIN_AT: f32 = 13.0;
const MAIN_HEIGHT: f32 = 48.0;
const MAIN_RADIUS: f32 = 12.0;

fn icicles(mut model: Model, from: [f32; 3], to: [f32; 3], count: u32) -> Model {
    let mut rng = fastrand::Rng::with_seed(count as u64 + from[0] as u64);
    for index in 0..count {
        let share = (index as f32 + rng.f32() * 0.6) / count as f32;
        let at = |axis: usize| from[axis] + (to[axis] - from[axis]) * share;
        let (x, y, z) = (at(0), at(1), at(2));
        let length = 5.0 + rng.f32() * 13.0;
        model = model.capsule([x, y, z + 2.0], [x, y, z - length], 1.0, FROZEN);
    }
    model
}

/// Two lagged pipes, each as thick as a person is tall, on a concrete trestle.
pub fn heating_main(part: MainPart) -> Model {
    let half = MAIN_LENGTH * 8.0;
    let pipe = |model: Model, x: f32, from: f32, to: f32| {
        model.cylinder(
            [x, from, MAIN_HEIGHT],
            1,
            MAIN_RADIUS,
            to - from,
            LAGGED.stained_from(x),
        )
    };
    let mut model = Model::new()
        .cuboid([-21.0, -5.0, 0.0], [-11.0, 5.0, 30.0], CONCRETE)
        .cuboid([11.0, -5.0, 0.0], [21.0, 5.0, 30.0], CONCRETE)
        .cuboid([-29.0, -6.0, 28.0], [29.0, 6.0, 36.0], CONCRETE.snowed(0.8));
    model = match part {
        MainPart::Whole => pipe(pipe(model, -MAIN_AT, -half, half), MAIN_AT, -half, half)
            .cylinder([MAIN_AT, 28.0, MAIN_HEIGHT], 1, 13.2, 5.0, STEEL)
            .cylinder([-MAIN_AT, 28.0, MAIN_HEIGHT], 1, 13.2, 5.0, STEEL),
        MainPart::Burst => {
            let split = pipe(
                pipe(pipe(model, -MAIN_AT, -half, half), MAIN_AT, -half, -20.0),
                MAIN_AT,
                26.0,
                half,
            )
            .cylinder([MAIN_AT, -20.0, MAIN_HEIGHT], 1, 8.0, 46.0, BARE_PIPE)
            .cuboid([18.0, -8.0, 43.0], [22.0, 13.0, 55.0], plain(COAL))
            .ellipsoid([26.0, 4.0, 0.0], [24.0, 36.0, 15.0], FROZEN)
            .ellipsoid([22.0, 6.0, 8.0], [13.0, 21.0, 22.0], FROZEN)
            .ellipsoid([40.0, 18.0, -2.0], [20.0, 28.0, 7.0], FROZEN);
            (0..9).fold(split, |model, index| {
                let y = -14.0 + index as f32 * 4.6;
                let thick = 1.4 + (index * 5 % 4) as f32 * 0.8;
                let out = (index * 3 % 4) as f32 * 2.5;
                model.capsule([18.0, y, 40.0], [23.0 + out, y + 1.0, 4.0], thick, FROZEN)
            })
        }
        MainPart::Torn => {
            let hollow = plain(COAL);
            pipe(pipe(model, -MAIN_AT, -half, 34.0), MAIN_AT, -half, 14.0)
                .cylinder([-MAIN_AT, 34.0, MAIN_HEIGHT], 1, 8.0, 7.0, BARE_PIPE)
                .cylinder([-MAIN_AT, 41.0, MAIN_HEIGHT], 1, 6.0, 0.5, hollow)
                .capsule(
                    [MAIN_AT, 14.0, MAIN_HEIGHT - 2.0],
                    [MAIN_AT + 4.0, 52.0, 8.0],
                    MAIN_RADIUS - 1.0,
                    LAGGED,
                )
                .capsule(
                    [MAIN_AT + 4.0, 52.0, 9.0],
                    [MAIN_AT + 5.0, 60.0, 5.0],
                    8.0,
                    BARE_PIPE,
                )
                .ellipsoid([20.0, 58.0, 0.0], [22.0, 18.0, 9.0], DRIFTED)
        }
    };
    if part != MainPart::Burst {
        let under = MAIN_HEIGHT - MAIN_RADIUS;
        model = icicles(
            model,
            [MAIN_AT + 5.0, -half + 4.0, under + 2.0],
            [MAIN_AT + 5.0, 10.0, under + 2.0],
            7,
        );
    }
    banked(model, [26.0, 9.0])
}

/// Parts of something that crosses the track. Each is drawn in its own place in the order.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    FarLeg,
    /// Above the train.
    Span,
    NearLeg,
}

impl Part {
    pub const ALL: [Part; 3] = [Part::FarLeg, Part::Span, Part::NearLeg];
}

/// From the middle of the track to a leg, in pixels.
pub const PORTAL_LEG: f32 = 90.0;
const PORTAL_HEIGHT: f32 = 142.0;

/// Where the main climbs over the track.
pub fn portal(part: Part) -> Model {
    let mut model = Model::new();
    let wrap = LAGGED.snowed(0.4);
    if part == Part::Span {
        for y in [-MAIN_AT, MAIN_AT] {
            let bend = [PORTAL_LEG, y, PORTAL_HEIGHT];
            model = model.ellipsoid(bend, [MAIN_RADIUS; 3], wrap).cylinder(
                [-PORTAL_LEG, y, PORTAL_HEIGHT],
                0,
                MAIN_RADIUS,
                PORTAL_LEG * 2.0,
                textured(LAGGING, Texture::Planks(0, 32.0))
                    .grimy(1.0)
                    .rusty(0.35)
                    .snowed(0.62)
                    .stained_from(y),
            );
        }
        return icicles(model, [-60.0, 18.0, 132.0], [70.0, 18.0, 132.0], 11);
    }
    for y in [-MAIN_AT, MAIN_AT] {
        model = model
            .cylinder([0.0, y, 0.0], 2, MAIN_RADIUS, PORTAL_HEIGHT, wrap)
            .cylinder([0.0, y, 60.0], 2, 13.2, 5.0, STEEL)
            .ellipsoid([0.0, y, PORTAL_HEIGHT], [MAIN_RADIUS; 3], wrap);
        if part == Part::FarLeg {
            model = model.cylinder([-34.0, y, MAIN_HEIGHT], 0, MAIN_RADIUS, 34.0, wrap);
        }
    }
    let post = if part == Part::FarLeg { 20.0 } else { -20.0 };
    model
        .cuboid(
            [post - 5.0, -26.0, 0.0],
            [post + 5.0, -18.0, 128.0],
            CONCRETE,
        )
        .cuboid([post - 5.0, 18.0, 0.0], [post + 5.0, 26.0, 128.0], CONCRETE)
        .cuboid(
            [post - 6.0, -28.0, 122.0],
            [post + 6.0, 28.0, 131.0],
            CONCRETE,
        )
        .cuboid([-16.0, -30.0, 0.0], [16.0, 30.0, 6.0], CONCRETE.snowed(0.9))
}

pub const BRIDGE_LEG: f32 = 97.0;

/// Coal went over the track in here, from the sidings to the boilers.
pub fn coal_bridge(part: Part) -> Model {
    let mut model = Model::new();
    if part == Part::Span {
        let sheet = textured(IRON, Texture::Folds(6.0))
            .grimy(1.0)
            .rusty(0.85)
            .snowed(0.3);
        model = model
            .cuboid([-110.0, -19.0, 118.0], [118.0, 19.0, 124.0], STEEL)
            .carved(
                [-110.0, -17.0, 124.0],
                [118.0, 17.0, 154.0],
                &[
                    cut([0.0, 1.0, 1.4], [0.0, 17.0, 144.0]),
                    cut([0.0, -1.0, 1.4], [0.0, -17.0, 144.0]),
                ],
                sheet,
            );
        for x in [-84.0, -58.0, -32.0, 20.0, 46.0, 72.0] {
            model = model.cuboid(
                [x, 17.0, 132.0],
                [x + 12.0, 17.5, 140.0],
                plain(COAL).snowed(0.2),
            );
        }
        // One sheet is gone and the belt hangs out.
        return model
            .cuboid([-8.0, 17.0, 125.0], [12.0, 17.6, 143.0], plain(COAL))
            .capsule(
                [2.0, 18.0, 128.0],
                [5.0, 19.0, 112.0],
                1.6,
                plain(RUBBER).snowed(0.3),
            );
    }
    for y in [-19.0, 19.0] {
        model = model
            .cuboid([-13.0, y - 2.0, 0.0], [-9.0, y + 2.0, 122.0], STEEL)
            .cuboid([9.0, y - 2.0, 0.0], [13.0, y + 2.0, 122.0], STEEL);
        for storey in 0..3 {
            let z = storey as f32 * 40.0 + 4.0;
            model = model
                .capsule([-11.0, y, z], [11.0, y, z + 38.0], 1.1, STEEL)
                .capsule([11.0, y, z], [-11.0, y, z + 38.0], 1.1, STEEL);
        }
    }
    for storey in 0..3 {
        let z = storey as f32 * 40.0 + 4.0;
        model = model.capsule([11.0, -19.0, z], [11.0, 19.0, z + 38.0], 1.1, STEEL);
    }
    model = model.cuboid([-18.0, -26.0, 0.0], [18.0, 26.0, 7.0], CONCRETE.snowed(0.9));
    if part == Part::NearLeg {
        let spilt = plain(COAL).snowed(0.5);
        model = model.capsule([5.0, 0.0, 6.0], [27.0, 8.0, 0.0], 9.0, spilt);
    }
    model
}

/// A block of flats. All of them are this one.
pub fn housing_block(is_open: bool) -> Model {
    let [x, y] = BLOCK_HALF;
    let panels = textured(PANEL, Texture::Panels(BLOCK_BAY, BLOCK_STOREY))
        .grimy(1.0)
        .snowed(0.3);
    let gable = textured(PANEL, Texture::Plates(26.0, BLOCK_STOREY))
        .grimy(1.0)
        .rusty(0.1)
        .snowed(0.3);
    let top = BLOCK_STOREY * 5.5;
    let mut model = Model::new();
    model = if is_open {
        // The end has come down, and the floors stick out of what is left.
        let mut open = model
            .carved(
                [-x, -y, 0.0],
                [x, 34.0, top],
                &[cut([0.2, 1.0, 0.55], [0.0, 20.0, 70.0])],
                panels,
            )
            .carved(
                [-x, 20.0, 0.0],
                [x, y, 46.0],
                &[cut([0.3, 0.7, 1.0], [0.0, 44.0, 34.0])],
                panels,
            );
        for storey in 1..5 {
            let z = storey as f32 * BLOCK_STOREY;
            let end = 58.0 - storey as f32 * 13.0;
            open = open
                .carved(
                    [-x, -20.0, z - 2.0],
                    [x, end, z + 1.5],
                    &[cut([-0.5, 1.0, 0.0], [0.0, end - 9.0, 0.0])],
                    CONCRETE.snowed(0.9),
                )
                .capsule(
                    [8.0, end - 8.0, z],
                    [9.0, end + 5.0, z - 5.0],
                    0.7,
                    plain(RUST),
                )
                .capsule(
                    [-9.0, end - 16.0, z],
                    [-9.0, end - 3.0, z - 7.0],
                    0.7,
                    plain(RUST),
                );
        }
        open.ellipsoid([14.0, 66.0, 0.0], [34.0, 30.0, 17.0], DRIFTED)
    } else {
        model.cuboid([-x, -y, 0.0], [x, y, top], panels).cuboid(
            [-x - 0.5, y, 0.0],
            [x + 0.5, y + 2.0, top],
            gable,
        )
    };
    for storey in 1..5 {
        let z = storey as f32 * BLOCK_STOREY;
        model = model
            .cuboid([x, -20.0, z], [x + 7.0, 0.0, z + 9.0], CONCRETE.snowed(0.1))
            .cuboid(
                [x + 1.0, -19.0, z + 8.6],
                [x + 6.0, -1.0, z + 9.2],
                plain(SNOW),
            );
    }
    let door = plain(COAL).snowed(0.3);
    model
        .cuboid([x, -58.0, 0.0], [x + 1.0, -44.0, 21.0], door)
        .cuboid(
            [x, -61.0, 21.0],
            [x + 11.0, -41.0, 24.0],
            CONCRETE.snowed(0.95),
        )
        .ellipsoid([x + 6.0, 20.0, 0.0], [15.0, 52.0, 13.0], DRIFTED)
        .ellipsoid([4.0, y + 5.0, 0.0], [34.0, 12.0, 11.0], DRIFTED)
}

/// Where a block stood in the row. The numbers still count it.
pub fn missing_block() -> Model {
    let [x, y] = BLOCK_HALF;
    let slab = CONCRETE.snowed(0.62);
    let mut model = Model::new()
        .cuboid([-x, -y, 0.0], [x, y, 4.0], slab)
        .cuboid([-x, -y, 4.0], [-x + 5.0, y, 11.0], slab)
        .cuboid([x - 5.0, -y, 4.0], [x, -y + 52.0, 13.0], slab)
        .cuboid([x - 5.0, 20.0, 4.0], [x, y, 9.0], slab)
        .cuboid([-x, -y + 40.0, 4.0], [x, -y + 45.0, 10.0], slab);
    for (index, at) in [-64.0, -28.0, 6.0, 40.0, 70.0].into_iter().enumerate() {
        let lean = index as f32 * 2.0 - 4.0;
        model = model.capsule(
            [x - 3.0, at, 8.0],
            [x - 3.0 + lean, at + lean, 26.0],
            0.7,
            plain(RUST),
        );
    }
    model.ellipsoid([6.0, 34.0, 2.0], [26.0, 38.0, 12.0], DRIFTED)
}

/// Somebody left the light on.
pub fn lit_window() -> Model {
    Model::new()
        .cuboid(
            [0.0, 0.0, 0.0],
            [0.5, 10.0, 12.0],
            textured(LAMPLIGHT, Texture::Glowing),
        )
        .cuboid([0.5, 4.5, 0.0], [0.8, 5.5, 12.0], plain(DARK_WOOD))
}

/// A painted digit for a wall that faces +y.
pub fn digit(digit: u8) -> Model {
    let size = 5.0;
    let paint = plain(COAL).grimy(1.0);
    (0..15)
        .filter(|block| DIGITS[digit as usize] >> (14 - block) & 1 == 1)
        .fold(Model::new(), |model, block| {
            let left = (block % 3) as f32 * size;
            let bottom = (4 - block / 3) as f32 * size;
            model.cuboid(
                [left, 0.0, bottom],
                [left + size, 0.4, bottom + size],
                paint,
            )
        })
}

/// The foot of a cooling tower. The rest leaves the screen.
pub fn cooling_tower() -> Model {
    let shell = plain(PANEL).grimy(1.0).rusty(0.08).snowed(0.16);
    let radius = |z: f32| (40.0_f32.powi(2) + ((205.0 - z) * 0.29).powi(2)).sqrt();
    let (foot, start) = (72.0, 34.0);
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 52.0, start, plain(COAL))
        .cylinder([0.0, 0.0, 0.0], 2, foot + 5.0, 5.0, CONCRETE.snowed(0.8));
    let spokes = 16;
    // The legs on the far side are never seen.
    for spoke in -3..7 {
        let angle = |turn: f32| {
            let turn = (spoke as f32 + turn) / spokes as f32 * std::f32::consts::TAU;
            bevy::prelude::Vec2::from_angle(turn)
        };
        let top = (angle(0.5) * radius(start)).extend(start);
        model = model
            .capsule((angle(0.0) * foot).extend(4.0), top, 2.6, CONCRETE)
            .capsule((angle(1.0) * foot).extend(4.0), top, 2.6, CONCRETE);
    }
    let ring = 9.0;
    let rings = ((OUT_OF_SIGHT - start) / ring) as i32;
    for index in 0..rings {
        let z = start + index as f32 * ring;
        model = model.cylinder([0.0, 0.0, z], 2, radius(z), ring, shell);
    }
    model
        .cylinder([0.0, 0.0, start], 2, radius(start) + 1.5, 5.0, CONCRETE)
        .ellipsoid([40.0, 48.0, 0.0], [48.0, 32.0, 12.0], DRIFTED)
}

pub fn chimney() -> Model {
    let brick = textured(BRICK, Texture::Bricks).grimy(1.0).snowed(0.15);
    let mut model = Model::new()
        .cuboid([-27.0, -27.0, 0.0], [27.0, 27.0, 24.0], brick)
        .cuboid(
            [-28.0, -28.0, 24.0],
            [28.0, 28.0, 27.0],
            CONCRETE.snowed(0.9),
        )
        .cylinder([0.0, 0.0, 27.0], 2, 21.0, 50.0, brick)
        .cylinder([0.0, 0.0, 77.0], 2, 19.5, OUT_OF_SIGHT - 77.0, brick);
    for z in [50.0, 77.0, 104.0] {
        model = model.cylinder([0.0, 0.0, z], 2, 21.6, 2.5, STEEL);
    }
    for rung in 0..6 {
        let z = 32.0 + rung as f32 * 13.0;
        model = model.cuboid([13.0, 13.0, z], [17.0, 17.0, z + 1.5], STEEL);
    }
    model.ellipsoid([14.0, 24.0, 0.0], [32.0, 18.0, 13.0], DRIFTED)
}

/// The long wall of a boiler house, with windows as tall as a house.
pub fn boiler_house() -> Model {
    let wall = textured(BRICK, Texture::Panels(24.0, 84.0))
        .grimy(1.0)
        .snowed(0.25);
    let mut model = Model::new()
        .cuboid([-30.0, -96.0, 0.0], [30.0, 96.0, 100.0], wall)
        .cuboid(
            [-33.0, -99.0, 100.0],
            [33.0, 99.0, 106.0],
            CONCRETE.snowed(0.95),
        )
        .cuboid(
            [30.0, -99.0, 18.0],
            [34.0, 99.0, 22.0],
            CONCRETE.snowed(0.95),
        );
    for y in [-72.0, -24.0, 24.0, 72.0] {
        model = model.cuboid([30.0, y - 4.0, 0.0], [36.0, y + 4.0, 98.0], CONCRETE);
    }
    // The pipe that took the heat away.
    model
        .cylinder([40.0, -96.0, 74.0], 1, 9.0, 150.0, LAGGED)
        .cylinder([40.0, 54.0, 0.0], 2, 9.0, 76.0, LAGGED)
        .ellipsoid([40.0, 54.0, 75.0], [9.5; 3], LAGGED)
        .ellipsoid([42.0, -20.0, 0.0], [20.0, 70.0, 16.0], DRIFTED)
        .ellipsoid([0.0, 100.0, 0.0], [36.0, 14.0, 13.0], DRIFTED)
}

/// One length of a wall that ran along the whole line.
pub fn perimeter_wall() -> Model {
    let panel = textured(PANEL, Texture::Plates(32.0, 46.0))
        .grimy(1.0)
        .rusty(0.12)
        .snowed(0.4);
    let mut model = Model::new()
        .cuboid([-3.0, -64.0, 0.0], [3.0, 64.0, 44.0], panel)
        .cuboid(
            [-4.0, -64.0, 44.0],
            [4.0, 64.0, 47.0],
            CONCRETE.snowed(0.95),
        );
    for post in 0..4 {
        let y = -64.0 + post as f32 * 32.0;
        model = model
            .cuboid([-5.0, y - 3.0, 0.0], [6.0, y + 3.0, 48.0], CONCRETE)
            .capsule([0.0, y, 48.0], [8.0, y, 58.0], 0.8, STEEL);
    }
    for (x, z) in [(3.0, 51.0), (7.0, 57.0)] {
        model = model.capsule([x, -64.0, z], [x, 64.0, z], 0.5, plain(COAL));
    }
    model
        .ellipsoid([8.0, 24.0, 0.0], [12.0, 38.0, 13.0], DRIFTED)
        .ellipsoid([8.0, -40.0, 0.0], [10.0, 30.0, 8.0], DRIFTED)
}

pub fn watchtower() -> Model {
    let boards = textured(DARK_WOOD, Texture::Planks(2, 5.0))
        .grimy(0.8)
        .snowed(0.2);
    let mut model = Model::new();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        model = model.capsule(
            [x * 21.0, y * 21.0, 0.0],
            [x * 15.0, y * 15.0, 84.0],
            2.0,
            STEEL,
        );
    }
    for (low, high) in [(4.0, 42.0), (42.0, 80.0)] {
        model = model
            .capsule([19.0, -19.0, low], [17.0, 17.0, high], 0.9, STEEL)
            .capsule([19.0, 19.0, low], [17.0, -17.0, high], 0.9, STEEL)
            .capsule([-19.0, 19.0, low], [17.0, 17.0, high], 0.9, STEEL)
            .capsule([19.0, 19.0, low], [-17.0, 17.0, high], 0.9, STEEL);
    }
    model
        .cuboid([-20.0, -20.0, 82.0], [20.0, 20.0, 86.0], STEEL.snowed(0.8))
        .cuboid([-17.0, -17.0, 86.0], [17.0, 17.0, 100.0], boards)
        .cuboid([-15.0, -15.0, 100.0], [15.0, 15.0, 114.0], plain(GLASS))
        .cuboid([14.0, 14.0, 100.0], [17.0, 17.0, 114.0], boards)
        .cuboid([14.0, -17.0, 100.0], [17.0, -14.0, 114.0], boards)
        .cuboid([-17.0, 14.0, 100.0], [-14.0, 17.0, 114.0], boards)
        .cuboid(
            [-20.0, -20.0, 114.0],
            [20.0, 20.0, 118.0],
            STEEL.snowed(0.9),
        )
        .cylinder([17.0, 0.0, 106.0], 0, 5.0, 6.0, STEEL)
        .cylinder([23.0, 0.0, 106.0], 0, 4.0, 0.5, plain(GLASS))
        .shadow([0.0, 0.0], [24.0, 24.0])
}

/// The foot of a high voltage pylon.
pub fn pylon() -> Model {
    let edge = |z: f32| 30.0 - z * 0.14;
    let mut model = Model::new();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let (low, high) = (edge(0.0), edge(OUT_OF_SIGHT));
        model = model
            .capsule(
                [x * low, y * low, 0.0],
                [x * high, y * high, OUT_OF_SIGHT],
                1.7,
                STEEL,
            )
            .cuboid(
                [x * low - 6.0, y * low - 6.0, 0.0],
                [x * low + 6.0, y * low + 6.0, 7.0],
                CONCRETE,
            );
    }
    for level in 0..3 {
        let (z, above) = (level as f32 * 38.0, level as f32 * 38.0 + 38.0);
        let (low, high) = (edge(z), edge(above));
        for (sign, thick) in [(1.0, 1.1), (-1.0, 0.8)] {
            model = model
                .capsule(
                    [sign * low, -low, z],
                    [sign * high, high, above],
                    thick,
                    STEEL,
                )
                .capsule(
                    [sign * low, low, z],
                    [sign * high, -high, above],
                    thick,
                    STEEL,
                )
                .capsule(
                    [-low, sign * low, z],
                    [high, sign * high, above],
                    thick,
                    STEEL,
                )
                .capsule(
                    [low, sign * low, z],
                    [-high, sign * high, above],
                    thick,
                    STEEL,
                );
        }
        model = model
            .capsule([high, -high, above], [high, high, above], 1.0, STEEL)
            .capsule([-high, high, above], [high, high, above], 1.0, STEEL);
    }
    // A conductor came down years ago.
    model
        .capsule([18.0, 14.0, 104.0], [30.0, 34.0, 30.0], 0.6, plain(COAL))
        .capsule([30.0, 34.0, 30.0], [48.0, 60.0, 0.5], 0.6, plain(COAL))
        .ellipsoid([26.0, 30.0, 0.0], [26.0, 14.0, 8.0], DRIFTED)
}

/// Every halt had one, so nobody could say they had not heard.
pub fn loudspeakers() -> Model {
    let horn = plain(LAGGING).grimy(1.0).rusty(0.55).snowed(0.3);
    let mouth = plain(COAL);
    let mut model = Model::new()
        .cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 9.0], CONCRETE)
        .cylinder([0.0, 0.0, 0.0], 2, 2.0, 92.0, STEEL)
        .cuboid([2.0, -3.0, 30.0], [5.0, 3.0, 42.0], STEEL)
        .capsule([2.0, 2.0, 40.0], [2.0, 2.0, 84.0], 0.6, plain(COAL));
    for (axis, z) in [(0, 86.0), (1, 86.0), (0, 72.0), (1, 72.0)] {
        for (from, radius, length) in [(1.0, 3.0, 6.0), (6.0, 5.0, 4.0), (9.0, 7.0, 3.0)] {
            let mut base = [0.0, 0.0, z];
            base[axis] = from;
            model = model.cylinder(base, axis, radius, length, horn);
        }
        let mut base = [0.0, 0.0, z];
        base[axis] = 12.0;
        model = model.cylinder(base, axis, 5.4, 0.4, mouth);
    }
    model
        .capsule([-10.0, 0.0, 86.0], [-2.0, 0.0, 86.0], 4.0, horn)
        .capsule([0.0, -10.0, 86.0], [0.0, -2.0, 86.0], 4.0, horn)
        .shadow([0.0, 0.0], [9.0, 9.0])
}

/// Concrete blocks across a road that is not there any more.
pub fn barriers() -> Model {
    let mut model = Model::new();
    for (index, y) in [-24.0, 0.0, 24.0].into_iter().enumerate() {
        let turn = index as f32 * 3.0 - 3.0;
        model = model.carved(
            [turn - 8.0, y - 10.0, 0.0],
            [turn + 8.0, y + 10.0, 21.0],
            &[
                cut([1.0, 0.0, 0.42], [turn + 8.0, 0.0, 4.0]),
                cut([-1.0, 0.0, 0.42], [turn - 8.0, 0.0, 4.0]),
                cut([0.0, 1.0, 0.3], [0.0, y + 10.0, 4.0]),
            ],
            CONCRETE.snowed(0.5).stained_from(y),
        );
        model = model.cuboid(
            [turn + 3.4, y - 7.0, 11.0],
            [turn + 5.0, y + 7.0, 14.0],
            textured(OCHRE, Texture::Flaking(STONE)).grimy(1.0),
        );
    }
    banked(model, [10.0, 34.0])
}

/// A box for one guard.
pub fn guard_box() -> Model {
    let boards = textured(TEAL, Texture::Planks(1, 4.0))
        .grimy(1.0)
        .rusty(0.4)
        .snowed(0.35);
    let model = Model::new()
        .cuboid([-9.0, -9.0, 0.0], [9.0, 9.0, 46.0], boards)
        .cuboid(
            [-11.0, -11.0, 46.0],
            [12.0, 11.0, 49.0],
            CONCRETE.snowed(1.0),
        )
        .cuboid([9.0, -5.0, 2.0], [9.5, 5.0, 38.0], plain(COAL))
        .cuboid([-5.0, 9.0, 24.0], [5.0, 9.5, 36.0], plain(GLASS));
    banked(model, [11.0, 11.0]).shadow([0.0, 0.0], [15.0, 15.0])
}

/// The number of the kilometre on a post, or what is left of it.
pub fn marker() -> Model {
    let digits = plain(COAL);
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 1.3, 30.0, STEEL)
        .cuboid(
            [1.0, -7.0, 18.0],
            [2.4, 7.0, 34.0],
            plain(LINEN).grimy(1.0).rusty(0.4),
        )
        .cuboid([2.4, 1.0, 22.0], [2.7, 3.0, 31.0], digits)
        .cuboid([2.4, -4.0, 22.0], [2.7, -2.0, 31.0], digits)
        .cuboid([2.4, -4.0, 26.0], [2.7, 0.0, 27.5], digits)
        .ellipsoid([0.0, 0.0, -1.0], [8.0, 8.0, 6.0], DRIFTED)
}
