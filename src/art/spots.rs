//! What single stops have that no other has.

use bevy::prelude::*;

use super::{
    palette::*,
    raster::{self, Model, Seen, Texture, cut, plain, textured, tone},
    wilds::{CONCRETE, DRIFTED, STEEL, banked},
};

pub fn floodlight_foot() -> Model {
    Model::new().cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 6.0], CONCRETE)
}

/// Lamps on a lattice mast, turned towards the track.
pub fn floodlight() -> Model {
    let height = 108.0;
    let mut model = floodlight_foot();
    for (x, y) in [(-5.0, -5.0), (5.0, -5.0), (-5.0, 5.0), (5.0, 5.0)] {
        model = model.capsule([x, y, 4.0], [x * 0.4, y * 0.4, height], 0.9, STEEL);
    }
    for step in 0..8 {
        let (z, side) = (6.0 + step as f32 * 12.5, [1.0, -1.0][step % 2]);
        let wide = 5.0 - step as f32 * 0.36;
        model = model
            .capsule(
                [wide, -wide * side, z],
                [wide - 0.4, wide * side, z + 12.5],
                0.5,
                STEEL,
            )
            .capsule(
                [-wide * side, wide, z],
                [wide * side, wide - 0.4, z + 12.5],
                0.5,
                STEEL,
            );
    }
    let housing = plain(IRON).grimy(0.8).rusty(0.3).snowed(0.9);
    let glass = plain(PALE).grimy(0.5);
    model = model.cuboid([-3.0, -17.0, height], [3.0, 17.0, height + 3.0], STEEL);
    for row in 0..2 {
        for column in 0..3 {
            let (y, z) = (
                -16.0 + column as f32 * 11.0,
                height + 3.0 + row as f32 * 10.0,
            );
            model = model
                .cuboid([-3.0, y, z], [4.0, y + 9.5, z + 9.0], housing)
                .cuboid([4.0, y + 1.0, z + 1.0], [4.6, y + 8.5, z + 7.5], glass);
        }
    }
    banked(model, [8.0, 8.0]).shadow([0.0, 0.0], [11.0, 11.0])
}

/// A knife switch as long as an arm, on a slab with its fuses.
pub fn mains_switch() -> Model {
    let frame = plain(IRON).grimy(0.7).rusty(0.3);
    let brass = plain(BRASS).grimy(0.3);
    let mut model = Model::new()
        .cuboid([-5.0, -11.0, 0.0], [3.0, 11.0, 6.0], frame)
        .cuboid(
            [-4.0, -11.0, 6.0],
            [1.0, 11.0, 40.0],
            plain(PANEL).grimy(0.8),
        )
        .cuboid([-5.0, -12.0, 40.0], [2.0, 12.0, 42.5], frame.snowed(0.5))
        .cuboid([1.0, -10.0, 33.0], [1.6, 10.0, 38.0], plain(RED));
    for y in [-7.0, 0.0, 7.0] {
        model = model
            .cuboid([1.0, y - 1.5, 13.0], [2.6, y + 1.5, 16.0], brass)
            .cuboid([1.0, y - 1.5, 27.0], [2.6, y + 1.5, 30.0], brass)
            .capsule([2.4, y, 14.0], [8.5, y, 24.0], 1.0, brass);
    }
    model
        .capsule(
            [8.5, -8.0, 24.0],
            [8.5, 8.0, 24.0],
            1.5,
            plain(RED).grimy(0.2),
        )
        .outlined()
        .shadow([0.0, 0.0], [8.0, 12.0])
}

/// Where somebody sat who saw all trains come. It stands on a brick foot, with windows all around.
pub fn signal_cabin() -> Model {
    let brick = textured(BRICK, Texture::Bricks).grimy(1.0).snowed(0.25);
    let boards = textured(GREEN, Texture::Planks(1, 5.0))
        .grimy(1.0)
        .snowed(0.25);
    let glass = plain(GLASS).snowed(0.35);
    let post = plain(LINEN).grimy(1.0);
    let mut model = Model::new()
        .cuboid([-34.0, -22.0, 0.0], [34.0, 22.0, 62.0], brick)
        .cuboid([-38.0, -26.0, 62.0], [38.0, 26.0, 66.0], STEEL.snowed(0.8))
        .cuboid([-36.0, -24.0, 66.0], [36.0, 24.0, 78.0], boards)
        .cuboid([-35.0, -23.0, 78.0], [35.0, 23.0, 98.0], glass)
        .carved(
            [-42.0, -30.0, 98.0],
            [42.0, 30.0, 122.0],
            &[
                cut([0.0, 0.7, 1.0], [0.0, 0.0, 120.0]),
                cut([0.0, -0.7, 1.0], [0.0, 0.0, 120.0]),
            ],
            textured(TEAL, Texture::Folds(5.0))
                .grimy(1.0)
                .rusty(0.6)
                .snowed(0.8),
        )
        .cylinder([-20.0, -8.0, 108.0], 2, 3.0, 24.0, plain(BRICK).grimy(1.0));
    for index in 0..7 {
        let x = -36.0 + index as f32 * 12.0;
        model = model.cuboid([x - 0.8, 23.0, 78.0], [x + 0.8, 24.4, 98.0], post);
    }
    for index in 0..5 {
        let y = -24.0 + index as f32 * 12.0;
        model = model.cuboid([35.0, y - 0.8, 78.0], [36.4, y + 0.8, 98.0], post);
    }
    // The stairs along its end, and the rods that went from the levers to the points.
    for step in 0..9 {
        let (y, z) = (22.0 - step as f32 * 5.0, step as f32 * 7.0);
        model = model.cuboid(
            [35.0, y - 5.0, z + 5.0],
            [45.0, y, z + 7.0],
            STEEL.snowed(0.8),
        );
    }
    for x in [-24.0, -20.0, -16.0, -12.0] {
        model = model.capsule([x, 22.0, 4.0], [x, 36.0, 1.0], 0.8, STEEL);
    }
    banked(model, [36.0, 24.0]).shadow([0.0, 0.0], [46.0, 34.0])
}

/// It still says stop.
pub fn semaphore() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 2.0, 104.0, STEEL)
        .cuboid([-4.0, -4.0, 0.0], [4.0, 4.0, 7.0], CONCRETE)
        .cuboid(
            [1.5, -4.0, 92.0],
            [3.0, 26.0, 99.0],
            plain(RED).grimy(0.6).snowed(0.4),
        )
        .cuboid([3.0, 17.0, 92.0], [3.3, 21.0, 99.0], plain(PALE))
        .cuboid(
            [1.0, -11.0, 91.0],
            [4.0, -4.0, 100.0],
            plain(IRON).grimy(0.6),
        )
        .ellipsoid([4.0, -7.5, 95.5], [1.5, 2.6, 2.6], plain(FLARE))
        .capsule([-3.0, 0.0, 6.0], [-2.0, 0.0, 92.0], 0.5, STEEL)
        .ellipsoid([0.0, 0.0, -1.0], [8.0, 9.0, 6.0], DRIFTED)
}

/// The side of a cutting, blasted out of the hill.
pub fn rock_face(seed: u8) -> Model {
    let rock = plain(STONE).grimy(1.0).snowed(0.4);
    let ice = plain(ICE).snowed(0.3);
    let high = [104.0, 88.0][seed as usize];
    let mut model = Model::new()
        .carved(
            [-40.0, -30.0, 0.0],
            [40.0, 14.0, high],
            &[
                cut([0.1, 1.0, 0.35], [0.0, 12.0, 30.0]),
                cut([0.5, 0.5, 1.0], [10.0, 0.0, high - 8.0]),
                cut([-0.4, 0.3, 1.0], [-16.0, 0.0, high - 6.0]),
            ],
            rock,
        )
        .carved(
            [-26.0, -10.0, 0.0],
            [18.0, 24.0, high * 0.56],
            &[
                cut([0.3, 1.0, 0.5], [0.0, 18.0, 20.0]),
                cut([-0.7, 0.2, 1.0], [-14.0, 0.0, high * 0.45]),
            ],
            rock.stained_from(60.0),
        );
    for index in 0..5 {
        let x = -20.0 + index as f32 * 9.0;
        let top = high * (0.5 + (index % 3) as f32 * 0.08);
        model = model.capsule([x, 19.0, top], [x + 0.5, 22.0, top - 18.0], 1.6, ice);
    }
    banked(model, [40.0, 24.0])
}

/// The bow, with the anchor still up. It points at the track.
pub fn ship_bow() -> Model {
    let plates = textured(HULL, Texture::Plates(14.0, 12.0))
        .grimy(1.0)
        .rusty(0.75)
        .snowed(0.25);
    let keel = textured(RED, Texture::Flaking(RUST)).grimy(1.0).snowed(0.2);
    let wedge = |min: [f32; 3], max: [f32; 3], lean: f32, material| {
        let sides = [
            cut([-1.0, 1.0, lean], [min[0], 0.0, max[2]]),
            cut([-1.0, -1.0, lean], [min[0], 0.0, max[2]]),
        ];
        Model::new().carved(min, max, &sides, material)
    };
    let mut model = wedge([-34.0, -24.0, 14.0], [24.0, 24.0, 66.0], -0.35, plates);
    model = model
        .carved(
            [-22.0, -22.0, 0.0],
            [24.0, 22.0, 14.0],
            &[
                cut([-1.0, 1.0, -0.35], [-16.0, 0.0, 14.0]),
                cut([-1.0, -1.0, -0.35], [-16.0, 0.0, 14.0]),
            ],
            keel,
        )
        .capsule(
            [-32.0, 0.0, 66.0],
            [24.0, 24.0, 68.0],
            1.4,
            STEEL.snowed(0.9),
        )
        .capsule(
            [-32.0, 0.0, 66.0],
            [24.0, -24.0, 68.0],
            1.4,
            STEEL.snowed(0.9),
        )
        .capsule([-6.0, 23.0, 52.0], [-6.0, 25.0, 36.0], 1.6, STEEL)
        .capsule([-12.0, 21.0, 38.0], [0.0, 27.0, 38.0], 1.6, STEEL)
        .capsule([-30.0, 0.0, 66.0], [-36.0, 0.0, 88.0], 0.8, STEEL);
    model
        .ellipsoid([-14.0, 16.0, 0.0], [26.0, 10.0, 9.0], DRIFTED)
        .ellipsoid([10.0, 24.0, 0.0], [18.0, 9.0, 7.0], DRIFTED)
}

/// Wheelhouse and funnel, high above the hold.
pub fn ship_bridge() -> Model {
    let side = textured(HULL, Texture::Plates(14.0, 12.0))
        .grimy(1.0)
        .rusty(0.75)
        .snowed(0.25);
    let white = textured(PALE, Texture::Flaking(RUST))
        .grimy(1.0)
        .rusty(0.5)
        .snowed(0.3);
    let glass = plain(GLASS).snowed(0.4);
    let mut model = Model::new()
        .cuboid([-44.0, -18.0, 0.0], [44.0, 18.0, 58.0], side)
        .cuboid([-46.0, -20.0, 58.0], [46.0, 20.0, 61.0], STEEL.snowed(0.9))
        .cuboid([-34.0, -15.0, 61.0], [30.0, 15.0, 86.0], white)
        .cuboid([-37.0, -18.0, 86.0], [32.0, 18.0, 89.0], STEEL.snowed(0.9))
        .cuboid([-30.0, -13.0, 89.0], [6.0, 13.0, 112.0], white)
        .cuboid([-33.0, -16.0, 112.0], [9.0, 16.0, 115.0], STEEL.snowed(1.0))
        .cylinder(
            [20.0, 0.0, 89.0],
            2,
            9.0,
            44.0,
            textured(RED, Texture::Flaking(IRON)).grimy(1.0).snowed(0.1),
        )
        .cylinder([20.0, 0.0, 118.0], 2, 9.4, 8.0, plain(LINEN).grimy(1.0))
        .cylinder([20.0, 0.0, 133.0], 2, 9.6, 2.0, plain(COAL));
    for index in 0..4 {
        let x = -28.0 + index as f32 * 8.6;
        model = model.cuboid([x, 13.0, 97.0], [x + 6.6, 13.5, 107.0], glass);
    }
    for index in 0..5 {
        let x = -28.0 + index as f32 * 12.0;
        model = model.cylinder([x, 15.0, 74.0], 1, 3.2, 0.6, glass);
    }
    for x in [-45.0, -30.0, -15.0, 0.0, 15.0, 30.0, 45.0] {
        model = model.capsule([x, 19.0, 61.0], [x, 19.0, 70.0], 0.6, STEEL);
    }
    model
        .capsule(
            [-45.0, 19.0, 70.0],
            [45.0, 19.0, 70.0],
            0.8,
            STEEL.snowed(0.8),
        )
        .capsule([-12.0, 0.0, 115.0], [-12.0, 0.0, 146.0], 1.0, STEEL)
}

/// The mast over the hold, with the derrick that nobody has swung in.
pub fn ship_mast() -> Model {
    let mut model = Model::new()
        .cylinder(
            [0.0, 0.0, 0.0],
            2,
            2.6,
            138.0,
            plain(OCHRE).grimy(1.0).rusty(0.5),
        )
        .capsule([0.0, 0.0, 62.0], [44.0, 6.0, 104.0], 1.6, STEEL)
        .capsule([0.0, 0.0, 128.0], [44.0, 6.0, 104.0], 0.5, plain(COAL))
        .capsule([44.0, 6.0, 104.0], [44.0, 6.0, 78.0], 0.5, plain(COAL))
        .capsule(
            [0.0, -14.0, 118.0],
            [0.0, 14.0, 118.0],
            1.2,
            STEEL.snowed(0.8),
        );
    for side in [-1.0, 1.0] {
        model = model.capsule(
            [0.0, 0.0, 130.0],
            [-34.0, 12.0 * side, 58.0],
            0.4,
            plain(COAL),
        );
    }
    model
}

/// Lines that run out from under the feet, more of them with every stage.
pub fn ice_crack(seen: Seen, stage: u8) -> (Image, Vec2) {
    const SIDE: f32 = 26.0;
    let (image, _) = raster::ground(seen, SIDE, SIDE, |x, y| {
        let from = Vec2::new(x, y) - SIDE / 2.0;
        let away = from.length();
        let turn = from.to_angle() + raster::smooth_noise(away / 4.0, 5.0) * 1.1;
        let rays = 3 + 2 * stage as i32;
        let share = (turn / std::f32::consts::TAU).rem_euclid(1.0) * rays as f32;
        let ray = share as i32;
        let long = (0.5 + 0.5 * raster::noise(ray, stage as i32)) * (5.0 + 2.8 * stage as f32);
        let is_ray = away < long && (share.fract() - 0.5).abs() * away / rays as f32 * 6.3 < 0.62;
        let is_ring = stage > 0 && (away - 3.4 * stage as f32 - share.fract() * 2.0).abs() < 0.6;
        match (is_ray, is_ring && raster::noise(ray, 40) > 0.35) {
            (true, _) => Some(tone(&ICE, 3.5)),
            (_, true) => Some(tone(&ICE, 3.0)),
            _ => None,
        }
    });
    (image, seen.pixel_of(SIDE, Vec2::splat(SIDE / 2.0)))
}

/// Open water with floes at its edge.
pub fn ice_hole(seen: Seen) -> (Image, Vec2) {
    const SIDE: f32 = 28.0;
    let (image, _) = raster::ground(seen, SIDE, SIDE, |x, y| {
        let from = Vec2::new(x, y) - SIDE / 2.0;
        let edge = 9.0 + raster::smooth_noise(from.to_angle() * 2.2 + 9.0, 2.0) * 5.0;
        let floe = raster::noise((x / 4.0) as i32, (y / 4.0) as i32) > 0.8;
        match from.length() {
            away if away > edge => None,
            away if away > edge - 1.6 => Some(tone(&ICE, 3.6)),
            away if away > edge - 4.0 && floe => Some(tone(&ICE, 2.6)),
            _ => Some(tone(
                &GLASS,
                0.6 + raster::noise(x as i32 / 3, y as i32) * 0.5,
            )),
        }
    });
    (image, seen.pixel_of(SIDE, Vec2::splat(SIDE / 2.0)))
}

/// Two places on a bench with a high back, as in every second class.
pub fn seat() -> Model {
    let cloth = plain(TEAL).grimy(1.0).snowed(0.15);
    let frame = plain(IRON).grimy(0.8).rusty(0.4);
    Model::new()
        .cuboid([-7.0, -4.0, 0.0], [-6.0, 5.0, 8.0], frame)
        .cuboid([6.0, -4.0, 0.0], [7.0, 5.0, 8.0], frame)
        .cuboid([-7.5, -5.0, 8.0], [7.5, 5.0, 12.0], cloth)
        .cuboid([-7.5, 5.0, 8.0], [7.5, 7.5, 30.0], cloth)
        .cuboid([-7.5, 4.6, 26.0], [7.5, 7.6, 31.0], plain(LINEN).grimy(1.0))
        .capsule([-7.5, 6.0, 31.0], [7.5, 6.0, 31.0], 1.0, frame)
        .shadow([0.0, 0.0], [9.0, 8.0])
}

/// Four posts and a roof over a bell, higher than any house around it.
pub fn bell_tower() -> Model {
    let beam = textured(DARK_WOOD, Texture::Planks(2, 9.0))
        .grimy(1.0)
        .snowed(0.3);
    let shingles = textured(WOOD, Texture::Planks(2, 4.0))
        .grimy(1.0)
        .snowed(0.75);
    let bronze = plain(BRASS).grimy(0.8);
    let mut model = Model::new();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        model = model.capsule(
            [x * 9.0, y * 9.0, 0.0],
            [x * 6.5, y * 6.5, 112.0],
            1.9,
            beam,
        );
    }
    for (z, wide) in [(34.0, 8.4), (70.0, 7.6), (98.0, 7.0)] {
        model = model
            .cuboid([-wide, wide - 1.0, z], [wide, wide + 1.0, z + 3.0], beam)
            .cuboid([wide - 1.0, -wide, z], [wide + 1.0, wide, z + 3.0], beam);
    }
    model
        .capsule([-8.6, 8.6, 6.0], [7.8, 7.8, 68.0], 0.9, beam)
        .capsule([8.6, 8.6, 6.0], [7.8, -7.8, 68.0], 0.9, beam)
        .cylinder([0.0, 0.0, 80.0], 2, 6.6, 3.0, bronze)
        .cylinder([0.0, 0.0, 83.0], 2, 5.4, 6.0, bronze)
        .ellipsoid([0.0, 0.0, 89.0], [4.8, 4.8, 5.0], bronze)
        .capsule([0.0, 0.0, 80.0], [1.0, 1.0, 74.0], 1.4, plain(IRON))
        // The rope hangs down to a hand.
        .capsule([1.0, 1.0, 76.0], [4.0, 4.0, 18.0], 0.7, plain(LINEN))
        .ellipsoid([4.0, 4.0, 17.0], [1.5, 1.5, 2.4], plain(RED))
        .carved(
            [-14.0, -14.0, 110.0],
            [14.0, 14.0, 146.0],
            &[
                cut([1.5, 0.0, 1.0], [0.0, 0.0, 138.0]),
                cut([-1.5, 0.0, 1.0], [0.0, 0.0, 138.0]),
                cut([0.0, 1.5, 1.0], [0.0, 0.0, 138.0]),
                cut([0.0, -1.5, 1.0], [0.0, 0.0, 138.0]),
            ],
            shingles,
        )
        .ellipsoid([0.0, 0.0, -1.0], [15.0, 15.0, 7.0], DRIFTED)
        .shadow([0.0, 0.0], [13.0, 13.0])
}

/// How many beds of plants differ from each other.
pub const PLANTS: u8 = 5;

/// A trough of warm earth. In the dark everything in it is black.
pub fn plant_bed(seed: u8, green: bool) -> Model {
    let boards = textured(WOOD, Texture::Planks(2, 4.0)).grimy(1.0);
    let leaf = |shade: f32| match green {
        true => plain(LEAF).grimy(0.4 + shade * 0.6),
        false => plain(COAL).grimy(0.4).snowed(0.12),
    };
    let fruit = |ramp| if green { plain(ramp) } else { plain(DARK_WOOD) };
    let stem = if green { plain(GREEN) } else { plain(COAL) };
    let mut rng = fastrand::Rng::with_seed(u64::from(seed) * 13 + 5);
    let mut model = Model::new()
        .cuboid([-7.5, -7.5, 0.0], [7.5, 7.5, 9.0], boards)
        .cuboid([-6.5, -6.5, 9.0], [6.5, 6.5, 9.6], plain(SOIL).grimy(0.8));
    match seed {
        // Vines on canes.
        0 | 1 => {
            for (x, y) in [(-4.0, -4.0), (4.0, -3.5), (-3.5, 4.0), (4.0, 4.0)] {
                let high = 30.0 + rng.f32() * 9.0;
                model = model.capsule([x, y, 9.0], [x, y, high], 0.6, stem);
                for step in 0..5 {
                    let z = 14.0 + step as f32 * (high - 14.0) / 5.0;
                    let out = Vec2::from_angle(rng.f32() * 6.3) * 3.2;
                    model = model.ellipsoid(
                        [x + out.x, y + out.y, z],
                        [2.9, 2.9, 2.0],
                        leaf(rng.f32()),
                    );
                    if step % 2 == u8::from(seed == 1) as i32 {
                        let ripe = if seed == 0 { RED } else { OCHRE };
                        model = model.ellipsoid(
                            [x - out.x * 0.7, y - out.y * 0.7, z - 1.0],
                            [1.6, 1.6, 1.8],
                            fruit(ripe),
                        );
                    }
                }
            }
        }
        // Heads of cabbage.
        2 => {
            for (x, y) in [(-3.6, -3.6), (3.8, -3.2), (-3.2, 3.8), (3.8, 4.0)] {
                for turn in 0..5 {
                    let out = Vec2::from_angle(turn as f32 * 1.26 + x) * 2.2;
                    model = model.ellipsoid(
                        [x + out.x, y + out.y, 11.0],
                        [2.0, 2.0, 2.8],
                        leaf(turn as f32 / 5.0),
                    );
                }
                model = model.ellipsoid([x, y, 12.5], [2.2, 2.2, 2.4], leaf(0.0));
            }
        }
        // Something with leaves as long as an arm, which was once in a pot on a landing.
        3 => {
            for turn in 0..9 {
                let out = Vec2::from_angle(turn as f32 * 0.7 + 0.3) * (6.0 + rng.f32() * 3.5);
                let high = 22.0 + rng.f32() * 16.0;
                let top = Vec3::new(out.x * 0.6, out.y * 0.6, high);
                model = model.capsule([0.0, 0.0, 9.0], top, 1.0, leaf(0.3)).capsule(
                    top,
                    [out.x, out.y, high - 7.0],
                    1.6,
                    leaf(rng.f32()),
                );
            }
        }
        // Beans up a net.
        _ => {
            for row in [-4.0, 4.0] {
                for step in 0..11 {
                    let (x, z) = (rng.f32() * 13.0 - 6.5, 12.0 + step as f32 * 2.4);
                    model = model.ellipsoid([x, row, z], [2.6, 1.6, 2.3], leaf(rng.f32()));
                }
                model = model
                    .capsule([-6.5, row, 9.0], [-6.5, row, 40.0], 0.7, stem)
                    .capsule([6.5, row, 9.0], [6.5, row, 40.0], 0.7, stem);
            }
        }
    }
    model.shadow([0.0, 0.0], [11.0, 11.0])
}

/// In a tub, no higher than a child.
pub fn lemon_tree() -> Model {
    let mut model = Model::new()
        .cylinder(
            [0.0, 0.0, 0.0],
            2,
            6.0,
            10.0,
            textured(WOOD, Texture::Planks(1, 3.0)),
        )
        .cylinder([0.0, 0.0, 2.0], 2, 6.4, 1.6, plain(IRON))
        .cylinder([0.0, 0.0, 7.0], 2, 6.4, 1.6, plain(IRON))
        .cylinder([0.0, 0.0, 9.6], 2, 5.2, 0.8, plain(SOIL))
        .capsule([0.0, 0.0, 10.0], [0.6, -0.4, 20.0], 1.3, plain(DARK_WOOD));
    // Two branches, and leaves all around where they end.
    for (x, y, z) in [(5.0, -2.0, 27.0), (-4.0, 3.0, 29.0)] {
        model = model.capsule([0.6, -0.4, 18.0], [x, y, z], 0.9, plain(DARK_WOOD));
    }
    let mut rng = fastrand::Rng::with_seed(7);
    model = model.ellipsoid([0.0, 0.0, 28.0], [5.0, 5.0, 6.0], plain(LEAF).grimy(1.0));
    for step in 0..46 {
        // Evenly spread over a ball.
        let up = 1.0 - (step as f32 + 0.5) / 23.0;
        let out = Vec2::from_angle(step as f32 * 2.4) * (1.0 - up * up).sqrt();
        let far = 6.2 + rng.f32() * 2.6;
        let wide = 1.8 + rng.f32();
        model = model.ellipsoid(
            [out.x * far, out.y * far, 28.5 + up * far * 1.1],
            [wide, wide, wide * 0.7],
            plain(LEAF).grimy(0.4 + rng.f32() * 0.6),
        );
    }
    for (x, y, z) in [
        (8.6, 1.0, 25.0),
        (6.0, 6.6, 28.0),
        (0.0, 9.0, 24.0),
        (6.4, 6.0, 21.5),
        (5.4, 3.4, 34.0),
        (-3.0, 8.4, 30.0),
        (8.8, -4.0, 29.0),
    ] {
        model = model.ellipsoid([x, y, z], [1.7, 1.7, 2.1], plain(LEMON).grimy(0.0));
    }
    model.shadow([0.0, 0.0], [9.0, 9.0]).outlined()
}

/// The last thing they looked after, under a glass of its own.
pub fn glass_bell() -> Model {
    let frame = plain(BRASS).grimy(0.2);
    let glass = textured(COLD_LIGHT, Texture::Pane(5));
    let mut model = lemon_tree()
        .cylinder([0.0, 0.0, 0.0], 2, 9.6, 2.0, plain(STONE).grimy(0.5))
        .cylinder([0.0, 0.0, 2.0], 2, 9.4, 38.0, glass)
        .ellipsoid([0.0, 0.0, 40.0], [9.4, 9.4, 8.0], glass)
        .ellipsoid([0.0, 0.0, 49.0], [1.8, 1.8, 1.8], frame);
    for turn in 0..6 {
        let out = Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_3) * 9.4;
        let shoulder = [out.x * 0.75, out.y * 0.75, 45.5];
        model = model
            .capsule([out.x, out.y, 2.0], [out.x, out.y, 40.0], 0.5, frame)
            .capsule([out.x, out.y, 40.0], shoulder, 0.5, frame)
            .capsule(shoulder, [0.0, 0.0, 48.0], 0.5, frame);
    }
    model
}

/// A lamp as wide as a barrel, on a tripod.
pub fn searchlight() -> Model {
    let iron = plain(IRON).grimy(0.5);
    let mut model = Model::new();
    for (x, y) in [(6.0, 5.0), (-5.5, 5.0), (0.0, -7.0)] {
        model = model.capsule([0.0, 0.0, 14.0], [x, y, 0.5], 1.2, iron);
    }
    model
        .cylinder([0.0, 0.0, 12.0], 2, 2.4, 4.0, plain(BRASS).grimy(0.3))
        .cuboid([-1.0, -8.5, 16.0], [1.0, -7.5, 26.0], iron)
        .cuboid([-1.0, 7.5, 16.0], [1.0, 8.5, 26.0], iron)
        .cuboid([-1.0, -8.5, 15.0], [1.0, 8.5, 16.5], iron)
        .cylinder([-6.0, 0.0, 26.0], 0, 7.0, 11.0, plain(HULL).grimy(0.5))
        .cylinder([4.0, 0.0, 26.0], 0, 7.6, 2.0, plain(BRASS).grimy(0.2))
        .cylinder(
            [6.0, 0.0, 26.0],
            0,
            6.4,
            0.4,
            textured(COLD_LIGHT, Texture::Glowing),
        )
        .cuboid([-3.0, -1.0, 33.0], [1.0, 1.0, 36.0], iron)
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

/// The spare one for the tower, still in its crate, with the lid beside it.
pub fn lamp_case() -> Model {
    let boards = textured(OCHRE, Texture::Planks(2, 4.0)).grimy(0.8);
    let edge = plain(DARK_WOOD).grimy(0.6);
    Model::new()
        .cuboid([-7.5, -8.0, 0.0], [-6.0, 8.0, 15.0], boards)
        .cuboid([-7.5, -8.0, 0.0], [7.0, -6.5, 15.0], boards)
        .cuboid([5.5, -8.0, 0.0], [7.0, 8.0, 11.0], boards)
        .cuboid([-7.5, 6.5, 0.0], [7.0, 8.0, 11.0], boards)
        .cuboid([-6.0, -6.5, 0.0], [5.5, 6.5, 9.0], plain(PAPER).grimy(0.9))
        .cuboid([7.0, -8.0, 0.0], [7.6, -6.0, 11.0], edge)
        .cuboid([7.0, 6.0, 0.0], [7.6, 8.2, 11.0], edge)
        .cylinder([-3.5, 0.0, 15.0], 0, 6.2, 8.0, plain(HULL).grimy(0.5))
        .cylinder([4.0, 0.0, 15.0], 0, 6.8, 1.6, plain(BRASS).grimy(0.2))
        .cylinder(
            [5.6, 0.0, 15.0],
            0,
            5.6,
            0.4,
            textured(COLD_LIGHT, Texture::Glowing),
        )
        .shadow([0.0, 0.0], [11.0, 11.0])
        .outlined()
}

/// So many tiles from its middle to its edge, which is a little brighter.
pub fn light_patch(reach: f32) -> (Image, Vec2) {
    let half = Vec2::new(
        reach * std::f32::consts::SQRT_2,
        reach * std::f32::consts::FRAC_1_SQRT_2,
    );
    let size = (half * 32.0).ceil();
    let mut pixels = Vec::new();
    for row in 0..size.y as i32 {
        for column in 0..size.x as i32 {
            let at = (Vec2::new(column as f32, row as f32) + 0.5) / size * 2.0 - 1.0;
            let alpha = match at.length() {
                ..0.93 => 46,
                ..1.0 => 84,
                _ => 0,
            };
            pixels.extend([226, 242, 255, alpha]);
        }
    }
    (
        raster::image(size.x as u32, size.y as u32, pixels),
        size / 2.0,
    )
}
