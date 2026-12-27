//! The research facilities. Everything there was painted white and kept clean, and all of it either
//! listens to something or keeps something in.

use super::{
    palette::*,
    raster::{Material, Model, Ramp, Texture, noise, plain, textured, tone},
    wilds::{CONCRETE, DRIFTED, STEEL, banked},
};

/// Paint that was white, and still is where nobody has touched it.
const WHITE: Ramp = [0x39434f, 0x6d7a86, 0xa3aeb5, 0xcfd6d8, 0xf0f3f1];
/// The stripe on everything that belongs to the institute.
const SIGNAL: Ramp = [0x4a1d10, 0x8a3515, 0xcc571f, 0xef7d33, 0xffb070];
/// What they kept things in.
const BROTH: Ramp = [0x0d4a44, 0x17786a, 0x2fae93, 0x6fe0bd, 0xd2ffe9];
const RED_LAMP: Ramp = [0xa31b12, 0xd8321f, 0xff5a3c, 0xff9478, 0xffe0d0];

pub const PANELLED: Material = textured(WHITE, Texture::Plates(16.0, 16.0));
const PAINTED: Material = plain(WHITE).grimy(0.5).snowed(0.2);

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Piece {
    /// A ball of white panels with something that turns inside.
    Dome,
    /// As wide as a house, and looks up.
    Dish,
    /// One that somebody could still turn by hand.
    SmallDish,
    /// Wire between white posts, with a red lamp on the middle one.
    Fence,
    /// Cables in a ditch, under lids of which some are gone.
    Trench,
    Helipad,
    /// A tank as high as a door, what is in it, and what is left of it.
    Vat(Vat),
    /// The desk from which they turned the dishes.
    Desk,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Vat {
    Full,
    /// Something stands in it.
    Taken,
    Broken,
}

impl Piece {
    pub const ALL: [Piece; 10] = [
        Piece::Dome,
        Piece::Dish,
        Piece::SmallDish,
        Piece::Fence,
        Piece::Trench,
        Piece::Helipad,
        Piece::Vat(Vat::Full),
        Piece::Vat(Vat::Taken),
        Piece::Vat(Vat::Broken),
        Piece::Desk,
    ];

    pub fn model(self) -> Model {
        match self {
            Piece::Dome => dome(),
            Piece::Dish => dish(1.0),
            Piece::SmallDish => dish(0.5),
            Piece::Fence => fence(),
            Piece::Trench => trench(),
            Piece::Helipad => helipad(),
            Piece::Vat(state) => vat(state),
            Piece::Desk => desk(),
        }
    }
}

/// How high the lamp on a fence hangs, in pixels.
pub const LAMP: f32 = 45.0;

fn dome() -> Model {
    let shell = textured(WHITE, Texture::Plates(15.0, 12.0))
        .grimy(0.45)
        .snowed(0.22);
    let model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 45.0, 14.0, CONCRETE.snowed(0.6))
        .cylinder([0.0, 0.0, 14.0], 2, 42.0, 5.0, plain(SIGNAL).grimy(0.8))
        .ellipsoid([0.0, 0.0, 48.0], [46.0, 46.0, 46.0], shell)
        // The way in, and a rail up to the hatch on top.
        .cuboid([36.0, -9.0, 0.0], [52.0, 9.0, 29.0], PANELLED.snowed(0.8))
        .cuboid([52.0, -5.0, 0.0], [52.6, 5.0, 22.0], plain(COAL))
        .cuboid([52.0, -7.0, 24.0], [52.8, 7.0, 26.5], plain(SIGNAL))
        .cylinder([0.0, 0.0, 92.0], 2, 5.0, 4.0, STEEL)
        .cylinder([0.0, 0.0, 96.0], 2, 0.9, 14.0, STEEL)
        .ellipsoid(
            [0.0, 0.0, 110.0],
            [2.0, 2.0, 2.0],
            textured(RED_LAMP, Texture::Glowing),
        );
    banked(model, [50.0, 44.0])
}

/// Turned up to the viewer, so that one looks into its bowl.
fn dish(size: f32) -> Model {
    let at = |x: f32, y: f32, z: f32| [x * size, y * size, z * size];
    let (middle, radius) = (62.0 * size, 42.0 * size);
    let bowl = textured(WHITE, Texture::Bowl(middle, radius)).grimy(0.5);
    let back = plain(WHITE).grimy(0.7).snowed(0.4);
    let rod = plain(IRON).grimy(0.5);
    let mut model = Model::new()
        .cuboid(at(-16.0, -20.0, 0.0), at(16.0, 12.0, 8.0), CONCRETE)
        .cylinder(at(0.0, -8.0, 8.0), 2, 8.0 * size, 32.0 * size, PAINTED)
        .cylinder(
            at(0.0, -8.0, 34.0),
            2,
            10.0 * size,
            5.0 * size,
            plain(SIGNAL).grimy(0.7),
        )
        .cuboid(at(-13.0, -14.0, 39.0), at(13.0, -4.0, 54.0), STEEL)
        .cylinder(at(0.0, -12.0, 62.0), 1, 24.0 * size, 7.0 * size, back)
        .cylinder(at(0.0, -5.0, 62.0), 1, 36.0 * size, 5.0 * size, back)
        .cylinder(at(0.0, 0.0, 62.0), 1, radius + 1.5 * size, 5.0 * size, back)
        .cylinder(at(0.0, 5.0, 62.0), 1, radius - size, 0.5, bowl);
    // Three legs hold what listens in the middle.
    for (x, z) in [(0.0, 100.0), (-32.0, 44.0), (32.0, 44.0)] {
        model = model.capsule(at(x, 5.0, z), at(0.0, 36.0, 62.0), 1.2 * size.max(0.7), rod);
    }
    model
        .cylinder(at(0.0, 33.0, 62.0), 1, 5.0 * size, 7.0 * size, PAINTED)
        .cylinder(
            at(0.0, 40.0, 62.0),
            1,
            2.4 * size,
            0.6,
            textured(RED_LAMP, Texture::Glowing),
        )
        .ellipsoid(at(-10.0, 12.0, 0.0), at(26.0, 16.0, 9.0), DRIFTED)
        .shadow([0.0, 0.0], [22.0 * size, 20.0 * size])
}

/// Four tiles of it, along the track.
fn fence() -> Model {
    let wire = plain(IRON).grimy(0.2);
    let mut model = Model::new();
    for y in [-32.0, 0.0, 32.0] {
        model = model
            .cuboid([-4.0, y - 4.0, 0.0], [4.0, y + 4.0, 4.0], CONCRETE)
            .cuboid([-1.6, y - 1.6, 0.0], [1.6, y + 1.6, 38.0], PAINTED)
            .capsule([0.0, y, 38.0], [6.0, y, 45.0], 1.0, PAINTED);
    }
    for z in [9.0, 16.0, 23.0, 30.0, 37.0] {
        model = model.capsule([0.0, -32.0, z], [0.0, 32.0, z - 0.5], 0.45, wire);
    }
    for step in 0..8 {
        let y = step as f32 * 8.0 - 28.0;
        model = model.capsule([0.0, y, 8.0], [0.0, y, 37.0], 0.35, wire);
    }
    model
        .cuboid(
            [1.6, -14.0, 17.0],
            [2.2, -4.0, 26.0],
            plain(SIGNAL).grimy(0.6),
        )
        .cuboid([2.2, -12.0, 20.5], [2.6, -6.0, 22.5], plain(COAL))
        .cylinder([0.0, 0.0, 38.0], 2, 2.6, 3.0, STEEL)
        .ellipsoid(
            [0.0, 0.0, LAMP],
            [2.8, 2.8, 4.0],
            textured(RED_LAMP, Texture::Glowing),
        )
        .ellipsoid([3.0, 18.0, 0.0], [7.0, 15.0, 5.0], DRIFTED)
}

fn trench() -> Model {
    let lip = CONCRETE.snowed(0.7);
    let mut model = Model::new()
        .cuboid([-11.0, -64.0, 0.0], [-7.0, 64.0, 5.0], lip)
        .cuboid([7.0, -64.0, 0.0], [11.0, 64.0, 5.0], lip)
        .cuboid([-7.0, -64.0, 0.0], [7.0, 64.0, 0.6], plain(COAL));
    for (x, thick, ramp) in [(-4.2, 1.7, RUBBER), (-0.4, 1.5, SIGNAL), (3.6, 1.9, RUBBER)] {
        let ramp = plain(ramp).grimy(0.4);
        model = model.capsule([x, -64.0, 2.0], [x, 64.0, 2.0], thick, ramp);
    }
    for index in 0..8 {
        // Somebody has pulled the lids off, and has not put them back.
        let y = index as f32 * 16.0 - 64.0;
        model = match index {
            2 | 5 => model,
            6 => model.capsule([12.0, y, 2.0], [19.0, y + 13.0, 1.0], 2.0, lip),
            _ => model.cuboid(
                [-9.0, y + 1.0, 4.0],
                [9.0, y + 15.0, 7.0],
                plain(PANEL).grimy(0.8).snowed(0.55).stained_from(y),
            ),
        };
    }
    model
}

fn helipad() -> Model {
    let line = plain(SIGNAL).grimy(0.6).snowed(0.15);
    let top = 3.4;
    let mut model = Model::new().cylinder(
        [0.0, 0.0, 0.0],
        2,
        58.0,
        3.0,
        plain(PANEL).grimy(0.9).snowed(0.12),
    );
    for index in 0..24 {
        let at = |turn: f32| {
            let way = bevy::prelude::Vec2::from_angle(turn / 24.0 * std::f32::consts::TAU);
            (way * 46.0).extend(2.6)
        };
        if index % 6 != 5 {
            model = model.capsule(at(index as f32), at(index as f32 + 1.0), 1.3, line);
        }
    }
    let white = plain(WHITE).grimy(0.4);
    model = model
        .cuboid([-22.0, -15.0, 3.0], [22.0, -8.0, top], white)
        .cuboid([-22.0, 8.0, 3.0], [22.0, 15.0, top], white)
        .cuboid([-4.0, -8.0, 3.0], [4.0, 8.0, top], white);
    for (x, y) in [(-41.0, -41.0), (41.0, -41.0), (-41.0, 41.0), (41.0, 41.0)] {
        model = model.cylinder([x, y, 0.0], 2, 3.0, 5.0, STEEL).ellipsoid(
            [x, y, 6.0],
            [2.2, 2.2, 2.6],
            textured(RED_LAMP, Texture::Glowing),
        );
    }
    model.ellipsoid([-30.0, 40.0, 0.0], [30.0, 16.0, 8.0], DRIFTED)
}

/// Inside the wire of the helipad on the ground of a stop, in pixels from its middle. Whoever walks over
/// it must not sink into a model.
pub fn painted_pad(x: f32, y: f32, grit: f32) -> Option<u32> {
    let away = x.hypot(y);
    let worn = noise((x / 5.0) as i32, (y / 5.0) as i32) > 0.86;
    let is_letter =
        x.abs() < 24.0 && (8.0..16.0).contains(&y.abs()) || x.abs() < 4.0 && y.abs() < 9.0;
    let is_ring = (43.0..48.0).contains(&away);
    Some(match () {
        _ if away > 58.0 => return None,
        _ if worn => tone(&PANEL, 1.4 + grit),
        _ if is_letter => tone(&WHITE, 3.0 + grit),
        _ if is_ring => tone(&SIGNAL, 2.2 + grit),
        _ => tone(&PANEL, 1.8 + grit * 0.6),
    })
}

/// The floor of its houses: white tiles, and a line to follow along each fourth of them.
pub fn floor(x: f32, y: f32, level: f32) -> u32 {
    let seam = x.rem_euclid(16.0) < 1.0 || y.rem_euclid(16.0) < 1.0;
    let is_line = (6.0..9.0).contains(&(y - 24.0).rem_euclid(64.0));
    match (seam, is_line) {
        (true, _) => tone(&WHITE, 0.7),
        (_, true) => tone(&SIGNAL, level + 0.7),
        _ => tone(&WHITE, level * 0.8 + 1.0),
    }
}

/// What the ride there leaves on the snow: ducts in straight lines under it, thawed by what runs in them.
pub fn trace(x: f32, y: f32, level: f32, share: f32, patch: f32) -> Option<u32> {
    let line = |at: f32| (at.rem_euclid(128.0) - 64.0).abs();
    let near = line(x + 20.0).min(line(y - 30.0));
    let is_lid = (x + y).rem_euclid(32.0) < 2.0;
    match near {
        _ if share < 0.5 => None,
        ..3.0 if is_lid => Some(tone(&STONE, 0.8)),
        ..3.0 if patch < 0.6 => Some(tone(&PANEL, level - 0.6)),
        ..5.0 => Some(tone(&SNOW, level - 0.9)),
        // Swept, in lanes as wide as a plough.
        _ if patch < 0.34 && (x - y).rem_euclid(24.0) < 1.5 => Some(tone(&SNOW, level - 0.5)),
        _ => None,
    }
}

fn vat(state: Vat) -> Model {
    let (thick, high) = (17.0, 74.0);
    let collar = plain(WHITE).grimy(0.6).snowed(0.1);
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, thick + 4.0, 7.0, STEEL)
        .cylinder(
            [0.0, 0.0, 7.0],
            2,
            thick + 1.5,
            4.0,
            plain(SIGNAL).grimy(0.6),
        )
        .shadow([0.0, 0.0], [thick + 7.0, thick + 7.0]);
    if state == Vat::Broken {
        let shard = plain(ICE).grimy(0.1);
        for (index, turn) in [0.3_f32, 1.4, 2.3, 3.4, 4.4, 5.5].into_iter().enumerate() {
            let way = bevy::prelude::Vec2::from_angle(turn) * (thick - 1.5);
            let tall = 8.0 + (index * 7 % 5) as f32 * 4.0;
            let top = (way * 1.02).extend(11.0 + tall);
            model = model.capsule(way.extend(10.0), top, 1.5, shard);
        }
        return model
            .cylinder([0.0, 0.0, 11.0], 2, thick - 2.0, 1.0, plain(COAL))
            .ellipsoid([15.0, 14.0, 0.0], [20.0, 14.0, 3.0], plain(ICE).snowed(0.3))
            .capsule([-13.0, 3.0, 12.0], [-15.0, 4.0, 52.0], 1.6, STEEL)
            .outlined();
    }
    let glass = textured(BROTH, Texture::Glowing);
    model = model
        .cylinder([0.0, 0.0, 11.0], 2, thick, high - 11.0, glass)
        .cylinder([0.0, 0.0, high], 2, thick + 3.0, 7.0, collar)
        .cylinder([0.0, 0.0, high + 7.0], 2, thick - 5.0, 5.0, STEEL)
        .capsule(
            [-9.0, 0.0, high + 9.0],
            [-22.0, 2.0, 8.0],
            2.0,
            plain(RUBBER),
        )
        .capsule(
            [0.0, -9.0, high + 9.0],
            [2.0, -22.0, 8.0],
            2.0,
            plain(RUBBER),
        );
    for turn in [-0.55_f32, 0.785, 2.12] {
        let way = bevy::prelude::Vec2::from_angle(turn) * (thick + 0.6);
        model = model.capsule(way.extend(8.0), way.extend(high + 2.0), 1.2, STEEL);
    }
    if state == Vat::Taken {
        // What one sees of it through the glass is its outline.
        let dark = plain([0x04110f, 0x071d1a, 0x0b2c27, 0x103b34, 0x17504a]).grimy(0.0);
        model = model
            .capsule([14.0, 9.0, 22.0], [13.0, 13.0, 44.0], 4.6, dark)
            .ellipsoid([13.0, 13.0, 52.0], [5.4, 5.4, 6.6], dark)
            .capsule([17.0, 3.0, 42.0], [18.0, 1.0, 20.0], 1.9, dark)
            .capsule([3.0, 17.0, 42.0], [1.0, 18.0, 20.0], 1.9, dark);
    }
    model.outlined()
}

fn desk() -> Model {
    let mut model = Model::new()
        .cuboid([-7.0, -7.0, 0.0], [5.0, 7.0, 15.0], PANELLED.grimy(0.5))
        .cuboid(
            [-7.0, -7.0, 15.0],
            [-2.0, 7.0, 25.0],
            plain(WHITE).grimy(0.6),
        )
        .cuboid([5.0, -7.0, 11.0], [5.6, 7.0, 13.0], plain(SIGNAL));
    for y in [-4.5, 0.0, 4.5] {
        model = model.cuboid(
            [-2.0, y - 1.6, 18.0],
            [-1.5, y + 1.6, 22.5],
            textured(BROTH, Texture::Glowing),
        );
    }
    model.outlined()
}
