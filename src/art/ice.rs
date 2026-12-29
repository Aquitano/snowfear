//! What stands in the ice desert: dunes as hard as glass, ridges where the floes have pushed each other
//! up, spires, arches that the wind has cut, and what others have left in there.

use bevy::prelude::*;

use super::{
    GROUND_CHUNK,
    palette::*,
    patches,
    raster::{
        Material, Model, Ramp, Seen, Texture, cut, ground, mix, noise, plain, textured, tone,
    },
    wilds::{CONTAINER_HALF, STEEL},
};

/// Snow without any soot in it, blue wherever the sky does not reach.
pub const FIRN: Ramp = [0x274a68, 0x4c7c9c, 0x83b1c9, 0xbcdcea, 0xf0fafc];
/// Old ice, from its depth to its edge.
pub const GLACIER: Ramp = [0x0f3350, 0x1f5f83, 0x3f93b4, 0x86cadd, 0xe2f8fb];
/// What the frost has not covered of the rock.
const SLATE: Ramp = [0x10161f, 0x1f2a37, 0x354556, 0x556a7c, 0x8198a7];

const DUNE: Material = textured(FIRN, Texture::Snow).grimy(0.0);
const BLUE: Material = plain(GLACIER).grimy(0.25).snowed(0.35);
const PACKED: Material = plain(FIRN).grimy(0.1).snowed(0.6);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Frozen {
    Dune {
        large: bool,
    },
    /// Floes on edge, along the line.
    Ridge(u8),
    Spire(u8),
    Arch,
    /// Of a ship that nobody has seen since.
    Mast,
    /// One tile of ice that somebody can hide behind.
    Block,
    Shelf(u8),
    /// Herringbone fractures identify the walls the drill can break.
    Seam(u8),
    /// One tile of rock that nothing gets through from below.
    Rock(u8),
    /// Half a freight sledge, the one at the front or the one behind it.
    Freight {
        front: bool,
    },
}

impl Frozen {
    pub const ALL: [Frozen; 26] = [
        Frozen::Dune { large: false },
        Frozen::Dune { large: true },
        Frozen::Ridge(0),
        Frozen::Ridge(1),
        Frozen::Spire(0),
        Frozen::Spire(1),
        Frozen::Spire(2),
        Frozen::Spire(3),
        Frozen::Arch,
        Frozen::Mast,
        Frozen::Block,
        Frozen::Shelf(0),
        Frozen::Shelf(1),
        Frozen::Shelf(2),
        Frozen::Seam(0),
        Frozen::Seam(1),
        Frozen::Seam(2),
        Frozen::Seam(3),
        Frozen::Rock(3),
        Frozen::Rock(4),
        Frozen::Rock(5),
        Frozen::Rock(0),
        Frozen::Rock(1),
        Frozen::Rock(2),
        Frozen::Freight { front: false },
        Frozen::Freight { front: true },
    ];

    pub fn model(self) -> Model {
        match self {
            Frozen::Dune { large } => dune(large, false),
            Frozen::Ridge(kind) => ridge(kind),
            Frozen::Spire(kind) => spire(kind),
            Frozen::Arch => arch(),
            Frozen::Mast => mast(),
            Frozen::Block => block(),
            Frozen::Shelf(kind) => shelf(kind),
            Frozen::Seam(kind) => seam(kind),
            Frozen::Rock(kind) => rock(kind),
            Frozen::Freight { front } => freight(front),
        }
    }
}

/// A long back towards the wind, and a steep side with a sharp edge behind it.
pub(super) fn dune(large: bool, close: bool) -> Model {
    let size: f32 = if large { 2.2 } else { 1.0 };
    let mut model = Model::new();
    for (index, (x, y, share)) in [(0.0, 0.0, 1.0), (-12.0, -20.0, 0.7), (-9.0, 21.0, 0.78)]
        .into_iter()
        .enumerate()
    {
        let at = Vec2::new(x, y) * size;
        let [deep, long] = [19.0, 25.0].map(|half| half * size * share);
        let high = 13.0 * size.sqrt() * share;
        // Its crest lies closer to the lee, and runs down to both ends.
        let crest = [at.x + deep * 0.35, at.y, high];
        if close {
            // A long shallow slope runs up to the lip. The next wave of
            // snow curls around its foot, lower and a little further on.
            let snow = DUNE.stained_from(index as f32 * 37.);
            model = model
                .ellipsoid(
                    [at.x, at.y, -high * 0.74],
                    [deep * 1.13, long * 1.1, high * 1.51],
                    snow,
                )
                .ellipsoid(
                    [crest[0], at.y - long * 0.13, -high * 0.22],
                    [deep * 0.52, long * 0.81, high * 1.2],
                    snow,
                )
                .ellipsoid(
                    [at.x + deep * 0.4, at.y + long * 0.48, -high * 0.32],
                    [deep * 0.61, long * 0.54, high * 0.77],
                    snow,
                );
            continue;
        }
        model = model.carved(
            [at.x - deep, at.y - long, 0.0],
            [at.x + deep, at.y + long, high],
            &[
                cut([-high / (deep * 1.35), 0.0, 1.0], crest),
                cut([high / (deep * 0.65), 0.12, 1.0], crest),
                cut([-0.1, high / (long * 0.8), 1.0], crest),
                cut([-0.1, -high / (long * 0.95), 1.0], crest),
                cut([0.5, 0.6, 1.4], [crest[0], at.y + long * 0.35, high * 0.72]),
            ],
            DUNE.stained_from(index as f32 * 37.0),
        );
    }
    model
}

/// A slab with its edges knocked off, leaning to one side.
fn floe(model: Model, at: Vec2, half: Vec2, high: f32, lean: f32, ice: Material) -> Model {
    let (from, to) = (at - half, at + half);
    model.carved(
        [from.x, from.y, 0.0],
        [to.x, to.y, high],
        &[
            cut([lean, 0.35, 1.0], [at.x, at.y, high * 0.82]),
            cut([1.0, 0.25 * lean, 0.32], [to.x - 1.5, at.y, high * 0.35]),
            cut([-1.0, 0.3, 0.2], [from.x + 1.5, at.y, high * 0.4]),
            cut([0.2 * lean, 1.0, 0.28], [at.x, to.y - 1.0, high * 0.4]),
        ],
        ice,
    )
}

fn ridge(kind: u8) -> Model {
    let mut rng = fastrand::Rng::with_seed(u64::from(kind) * 11 + 5);
    let mut model = Model::new();
    for index in 0..9 {
        let along = -62.0 + index as f32 * 15.5;
        let middle = 1.0 - (along / 80.0).abs().powi(2);
        let at = Vec2::new(rng.f32() * 16.0 - 8.0, along + rng.f32() * 6.0);
        let half = Vec2::new(5.0 + rng.f32() * 5.0, 7.0 + rng.f32() * 7.0);
        let high = (20.0 + rng.f32() * 34.0) * middle.max(0.35);
        let lean = if rng.bool() { 0.8 } else { -0.7 } * (0.6 + rng.f32() * 0.6);
        let ice = if index % 3 == 1 { PACKED } else { BLUE };
        model = floe(model, at, half, high, lean, ice.stained_from(along + 90.0));
    }
    model
        .ellipsoid([10.0, -34.0, -1.0], [17.0, 34.0, 11.0], DUNE)
        .ellipsoid([9.0, 30.0, -1.0], [16.0, 38.0, 9.0], DUNE)
        .ellipsoid([-12.0, 0.0, -1.0], [14.0, 56.0, 9.0], DUNE)
}

fn spire(kind: u8) -> Model {
    let mut rng = fastrand::Rng::with_seed(u64::from(kind) * 5 + 2);
    let high = [118.0, 78.0, 142.0, 58.0][usize::from(kind)];
    let mut model = Model::new();
    // One tall splinter, and those that have broken off around it.
    for index in 0..5 {
        let turn = index as f32 * 2.4 + f32::from(kind);
        let out = if index == 0 {
            0.0
        } else {
            9.0 + rng.f32() * 7.0
        };
        let at = Vec2::from_angle(turn) * out;
        let share = if index == 0 {
            1.0
        } else {
            0.2 + rng.f32() * 0.42
        };
        let wide = 5.0 + 7.0 * share;
        let top = high * share;
        // Four faces that meet in a point a little beside the middle.
        let tip = at + Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * wide * 0.8;
        let steep = wide / top;
        let faces = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y].map(|way| {
            let way = Vec2::from_angle(0.35 + 0.2 * index as f32).rotate(way);
            cut([way.x, way.y, steep], [tip.x, tip.y, top])
        });
        let ice = if index % 2 == 0 { BLUE } else { PACKED };
        model = model.carved(
            [at.x - wide * 1.4, at.y - wide * 1.4, 0.0],
            [at.x + wide * 1.4, at.y + wide * 1.4, top],
            &faces,
            ice.stained_from(top + index as f32 * 31.0),
        );
    }
    model
        .ellipsoid([3.0, 5.0, -1.0], [21.0, 21.0, 9.0], DUNE)
        .shadow([0.0, 0.0], [17.0, 17.0])
}

/// Two legs that lean towards each other, and a slab across them, thinner on one side.
fn arch() -> Model {
    let mut model = Model::new();
    for (side, wide, high) in [(-1.0_f32, 27.0, 66.0), (1.0, 21.0, 60.0)] {
        let outer = side * 50.0;
        let inner = side * (50.0 - wide);
        model = model.carved(
            [-12.0, outer.min(0.0), 0.0],
            [12.0, outer.max(0.0), high],
            &[
                cut([0.0, side, 0.24], [0.0, outer, 4.0]),
                cut([0.0, -side, -0.42], [0.0, inner, 14.0]),
                cut([1.0, 0.2 * side, 0.12], [10.0, outer, 10.0]),
                cut([1.0, -0.5 * side, 0.3], [9.0, inner, high * 0.5]),
            ],
            BLUE.stained_from(outer + 70.0),
        );
    }
    model = model.carved(
        [-11.0, -39.0, 53.0],
        [10.0, 38.0, 82.0],
        &[
            cut([0.2, 0.16, 1.0], [0.0, 0.0, 74.0]),
            cut([0.0, -0.9, 1.0], [0.0, -26.0, 74.0]),
            cut([0.0, 1.1, 1.0], [0.0, 24.0, 69.0]),
            cut([1.0, 0.1, -0.5], [6.0, 0.0, 54.0]),
        ],
        BLUE.stained_from(140.0),
    );
    for (y, long) in [(-17.0, 14.0), (-9.0, 22.0), (2.0, 11.0), (12.0, 17.0)] {
        let from = Vec3::new(3.0, y, 55.0);
        let hangs = plain(GLACIER).grimy(0.0);
        model = model.capsule(from, from - Vec3::Z * long, 1.3, hangs);
    }
    model
        .ellipsoid([-2.0, -42.0, -1.0], [19.0, 20.0, 11.0], DUNE)
        .ellipsoid([-1.0, 42.0, -1.0], [18.0, 18.0, 10.0], DUNE)
        .shadow([0.0, 0.0], [14.0, 50.0])
}

fn mast() -> Model {
    let wood = plain(DARK_WOOD).grimy(0.8).snowed(0.3);
    let rag = plain(LINEN).grimy(1.0).snowed(0.4);
    // It leans, as the ship under it does.
    let at = |up: f32| Vec3::new(-0.1 * up, 0.24 * up, up);
    let mut model = Model::new().capsule(at(0.0), at(128.0), 2.8, wood).capsule(
        at(128.0),
        at(150.0),
        1.4,
        wood,
    );
    for (up, half) in [(66.0, 34.0), (104.0, 24.0)] {
        let middle = at(up);
        let arm = Vec3::new(half * 0.35, half, -half * 0.22);
        model = model.capsule(middle - arm, middle + arm, 1.7, wood);
        // What is left of the sails, frozen as they hung.
        for piece in 0..5 {
            let share = piece as f32 / 4.0 * 1.6 - 0.8;
            let long = 9.0 + noise(piece * 7, up as i32) * 16.0;
            let from = middle + arm * share;
            model = model.capsule(from, from - Vec3::Z * long, 2.1, rag);
        }
    }
    for foot in [[24.0, -20.0], [-26.0, 8.0], [16.0, 38.0]] {
        let [x, y] = foot;
        model = model.capsule(at(112.0), [x, y, 3.0], 0.5, STEEL);
    }
    let model = floe(
        model,
        Vec2::new(-7.0, 9.0),
        Vec2::splat(9.0),
        27.0,
        0.6,
        BLUE,
    );
    let model = floe(
        model,
        Vec2::new(8.0, -4.0),
        Vec2::splat(8.0),
        21.0,
        -0.7,
        BLUE,
    );
    model
        .ellipsoid([4.0, 6.0, -1.0], [24.0, 27.0, 12.0], DUNE)
        .shadow([0.0, 0.0], [18.0, 18.0])
}

fn block() -> Model {
    let model = floe(
        Model::new(),
        Vec2::new(-1.0, -1.0),
        Vec2::splat(7.5),
        27.0,
        0.7,
        BLUE,
    );
    floe(
        model,
        Vec2::new(4.0, 5.0),
        Vec2::splat(5.0),
        15.0,
        -0.6,
        PACKED,
    )
    .ellipsoid([1.0, 3.0, -1.0], [11.0, 11.0, 5.0], DUNE)
    .shadow([0.0, 0.0], [11.0, 11.0])
}

/// Fragments of a larger berg, taller on whichever side is upwind.
fn shelf(kind: u8) -> Model {
    let chunks = match kind {
        0 => [(-3., 0., 33., 0.6), (4., 1., 27., -0.8), (1., 6., 13., 0.4)],
        1 => [
            (3., -2., 19., 0.35),
            (-4., 0., 25., -0.7),
            (0., 5., 19., 0.31),
        ],
        _ => [
            (1., 3., 16., 0.75),
            (4., -3., 41., 0.4),
            (-4., -3., 12., -0.51),
        ],
    };
    let mut model = Model::new().shadow([0., 0.], [12., 12.]);
    for (i, (x, y, h, lean)) in chunks.into_iter().enumerate() {
        let material = if i == 2 { PACKED } else { BLUE };
        model = floe(
            model,
            Vec2::new(x, y),
            Vec2::new(5.5, 6.),
            h,
            lean,
            material,
        );
    }
    model.ellipsoid([-2., 4., 0.], [10., 9., 5.], DUNE)
}

/// Both exposed faces of a fault have the same blue light in the crack.
/// The branching lines line up along an entire row at the edges.
fn seam(kind: u8) -> Model {
    let h = [28., 24., 31., 27.][kind as usize];
    let x = [-3.4, -1.6, 1.4, 2.6][kind as usize];
    let light = textured(
        [0x134071, 0x235486, 0x3c9cc6, 0x96edff, 0xdafcff],
        Texture::Glowing,
    );
    let mut m = Model::new()
        .shadow([0., 0.], [11., 11.])
        .cuboid([-8., -8., 0.], [8., 8., h - 6.], plain(GLACIER))
        .ellipsoid([0., 3., 1.], [10., 8., 3.], DUNE);
    m = floe(
        m,
        Vec2::new(x, -1.),
        Vec2::new(6., 7.),
        h + 6.,
        if x > 0. { 0.4 } else { -0.75 },
        PACKED,
    );
    for front in [true, false] {
        let point = |s: f32, z: f32| if front { [8.02, s, z] } else { [s, 8.02, z] };
        let mut last = point(-8., 12.);
        for (u, v) in [(x - 1.6, 15.), (x + 1.3, 10.), (8., 12.)] {
            m = m.capsule(last, point(u, v), 0.81, light);
            last = point(u, v);
        }
        m = m
            .capsule(point(x - 1.6, 15.), point(x + 1.9, h - 7.), 0.52, light)
            .capsule(point(x + 1.3, 10.), point(x + 2., 6.), 0.62, light);
    }
    m
}

fn outcrop(kind: u8) -> Model {
    let (a, b, c) = match kind {
        3 => (18., 33., 14.),
        4 => (36., 20., 25.),
        _ => (21., 18., 30.),
    };
    let stone = plain(SLATE).snowed(0.35).grimy(0.7);
    let mut m = Model::new().shadow([0., 0.], [12., 12.]);
    for (x, y, w, h, lean) in [
        (-4., -3., 6., a, -0.4),
        (4., -1., 6.2, b, 0.66),
        (-1., 5., 5.7, c, 0.5),
    ] {
        m = floe(m, Vec2::new(x, y), Vec2::splat(w), h, lean, stone);
        if h > 23. {
            m = m.ellipsoid([x - 1., y - 1., h * 0.78], [w * 0.88, w * 0.7, 2.4], DUNE);
        }
    }
    m.ellipsoid([2., -3., 1.], [11., 12., 3.9], DUNE)
}

/// Dark, so that one sees from afar what is no ice.
fn rock(kind: u8) -> Model {
    if kind >= 3 {
        return outcrop(kind);
    }
    let mut rng = fastrand::Rng::with_seed(u64::from(kind) * 3 + 8);
    let stone = plain(SLATE).grimy(0.8).snowed(0.3);
    let high = 27.0 + 7.0 * f32::from(kind);
    let mut tilt = || rng.f32() * 0.8 - 0.4;
    Model::new()
        .carved(
            [-10.0, -10.0, 0.0],
            [10.0, 10.0, high],
            &[
                cut([tilt(), tilt(), 1.0], [0.0, 0.0, high * 0.86]),
                cut([1.0, tilt(), 0.3], [8.0, 0.0, high * 0.4]),
                cut([tilt(), 1.0, 0.3], [0.0, 8.0, high * 0.4]),
                cut([1.0, 1.0, 0.7], [6.0, 6.0, high * 0.7]),
            ],
            stone.stained_from(high * 3.0),
        )
        .ellipsoid([-2.0, -1.0, high * 0.8], [7.0, 7.0, 3.0], DUNE)
        .ellipsoid([4.0, 6.0, -1.0], [11.0, 9.0, 5.0], DUNE)
        .shadow([0.0, 0.0], [13.0, 13.0])
}

/// As long as a truck, with its load still lashed down and half of it under the snow.
fn freight(is_front: bool) -> Model {
    let half = CONTAINER_HALF;
    let boards = textured(WOOD, Texture::Planks(1, 5.0))
        .grimy(0.9)
        .snowed(0.5);
    let sheet = textured(DENIM, Texture::Creased).grimy(0.8).snowed(0.55);
    let crate_of = textured(OCHRE, Texture::Planks(2, 5.0))
        .grimy(1.0)
        .snowed(0.4);
    let runner = plain(RUST).grimy(0.8).snowed(0.3);
    let mut model = Model::new()
        .cuboid([-15.0, -half, 7.0], [15.0, half, 10.0], boards)
        .cuboid([-13.0, -half, 0.0], [-10.0, half, 7.0], runner)
        .cuboid([10.0, -half, 0.0], [13.0, half, 7.0], runner);
    if is_front {
        model = model
            .capsule(
                [-11.5, half - 2.0, 3.0],
                [-11.5, half + 9.0, 13.0],
                1.8,
                runner,
            )
            .capsule(
                [11.5, half - 2.0, 3.0],
                [11.5, half + 9.0, 13.0],
                1.8,
                runner,
            )
            .capsule(
                [-11.5, half + 9.0, 13.0],
                [11.5, half + 9.0, 13.0],
                1.5,
                runner,
            )
            .cuboid([-12.0, -half, 10.0], [2.0, 4.0, 27.0], crate_of)
            .cuboid(
                [3.0, -12.0, 10.0],
                [13.0, 6.0, 20.0],
                crate_of.stained_from(40.0),
            )
            .ellipsoid([2.0, 13.0, 10.0], [9.0, 6.0, 7.0], sheet);
    } else {
        model = model
            .carved(
                [-14.0, -half + 3.0, 10.0],
                [14.0, half, 36.0],
                &[
                    cut([1.0, 0.0, 0.7], [11.0, 0.0, 26.0]),
                    cut([-1.0, 0.0, 0.7], [-11.0, 0.0, 26.0]),
                    cut([0.0, -1.0, 0.5], [0.0, -half + 6.0, 24.0]),
                ],
                sheet,
            )
            .cuboid([-14.4, -4.0, 10.0], [14.4, -2.6, 30.0], plain(LEATHER))
            .cuboid([-14.4, 11.0, 10.0], [14.4, 12.4, 30.0], plain(LEATHER));
    }
    // The wind has come from the far side for years.
    model
        .ellipsoid([-14.0, 0.0, -1.0], [11.0, half + 6.0, 21.0], DUNE)
        .ellipsoid([13.0, 6.0, -1.0], [9.0, half, 7.0], DUNE)
        .shadow([0.0, 0.0], [18.0, half + 2.0])
}

/// The open ground: long waves of firn with a sharp edge, and in some places the blue ice where the wind
/// has swept it bare. The waves go on into the next chunk, and the ice ends before it.
pub fn field(x: f32, y: f32, level: f32, is_swept: bool) -> u32 {
    let grit = noise(x as i32, y as i32) - 0.5;
    let bend = patches(64.0, 64.0, 31, x, y) * 0.75 + patches(32.0, 32.0, 32, x, y) * 0.2;
    let bare = patches(128.0, 64.0, 33, x, y) * 0.65 + patches(32.0, 16.0, 34, x, y) * 0.35;
    let side = GROUND_CHUNK * 16.0;
    let from_edge = x.min(y).min(side - x).min(side - y);
    let bare = bare - (1.0 - from_edge / 44.0).max(0.0) * 0.4 + 0.06;
    if is_swept && bare > 0.63 {
        // Cracks run through it, white where air has got in.
        let vein = (patches(64.0, 32.0, 35, x, y) - 0.5).abs() < 0.012;
        let depth = patches(32.0, 16.0, 37, x, y);
        return match bare < 0.645 {
            true => tone(&FIRN, 3.9),
            false if vein => tone(&GLACIER, 3.6),
            false => tone(&GLACIER, 1.0 + depth * 1.7 + grit * 0.25),
        };
    }
    // Two waves across a chunk and six along it, so that they meet at its edges.
    let wave = ((x + y * 3.0) / 128.0 + bend).rem_euclid(1.0);
    let ripple = ((x * 2.0 + y * 6.0) / 32.0 + bend * 5.0).rem_euclid(1.0);
    let height = match wave {
        // The steep side lies in the shade.
        ..0.09 => -0.95,
        0.09..0.16 => -0.45,
        _ => -0.1 + (wave - 0.16) * 1.35,
    };
    let comb = if ripple < 0.22 && wave > 0.3 {
        -0.28
    } else {
        0.0
    };
    tone(
        &FIRN,
        2.45 + height + comb + (level - 2.2) * 0.35 + grit * 0.12,
    )
}

/// How many ways there are for the snow to split.
pub const FISSURES: u8 = 4;

/// A dark gash with white lips, for as long as something is under it.
pub fn fissure(seen: Seen, kind: u8) -> (Image, Vec2) {
    const SIDE: f32 = 30.0;
    let slant = f32::from(kind) * std::f32::consts::FRAC_PI_4 + 0.3;
    let (image, _) = ground(seen, SIDE, SIDE, |x, y| {
        let from = Vec2::new(x, y) - SIDE / 2.0;
        let along = Vec2::from_angle(slant);
        let (long, aside) = (from.dot(along), from.perp_dot(along));
        let jag = |at: f32, seed: i32| {
            let at = at / 4.0 + 20.0;
            let (from, to) = (at.floor() as i32, at.floor() as i32 + 1);
            (noise(from, seed).lerp(noise(to, seed), at.fract()) - 0.5) * 9.0
        };
        let kind = i32::from(kind);
        let main = (aside - jag(long, kind)).abs() - 2.3 * (1.0 - (long / 14.5).abs());
        // Two thin ones go off to the sides.
        let side = (long - jag(aside, kind + 9)).abs() - 1.2 * (1.0 - (aside / 11.0).abs());
        match main.min(side) {
            ..0.0 => Some(mix(GLACIER[0], 0x07141f, 0.55)),
            0.0..0.9 => Some(tone(&GLACIER, 1.4)),
            0.9..1.9 if from.length() < 13.0 => Some(FIRN[4]),
            _ => None,
        }
    });
    (image, seen.pixel_of(SIDE, Vec2::splat(SIDE / 2.0)))
}
