//! What single stops have that no other has.

use super::{
    palette::*,
    raster::{Model, Texture, cut, plain, textured},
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
