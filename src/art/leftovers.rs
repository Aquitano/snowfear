//! What people left behind.

use super::{
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
    wilds::{DRIFTED, STEEL},
};

const BOARDS: Material = textured(WOOD, Texture::Planks(1, 3.5))
    .grimy(1.0)
    .snowed(0.5);
const POST: Material = plain(DARK_WOOD).grimy(0.8).snowed(0.4);

/// Pulled this far and no further. The load is still tied down.
pub fn sledge() -> Model {
    let mut model = Model::new();
    for x in [-6.0, 6.0] {
        model = model
            .capsule([x, -13.0, 1.5], [x, 11.0, 1.5], 1.0, POST)
            .capsule([x, 11.0, 1.5], [x, 16.0, 7.0], 1.0, POST);
    }
    let bundle = plain(DENIM).grimy(1.0).snowed(0.6);
    model
        .cuboid([-7.0, -13.0, 4.0], [7.0, 11.0, 6.0], BOARDS)
        .ellipsoid([0.0, -6.0, 9.0], [6.0, 6.5, 6.0], bundle)
        .cuboid(
            [-5.0, 0.0, 6.0],
            [5.0, 9.0, 13.0],
            textured(LEATHER, Texture::Plain).grimy(1.0).snowed(0.6),
        )
        .cuboid([-5.3, 3.5, 6.0], [5.3, 5.0, 13.4], plain(RUST))
        .capsule([-6.0, 15.0, 6.0], [-1.0, 27.0, 0.5], 0.6, plain(LINEN))
        .capsule([6.0, 15.0, 6.0], [-1.0, 27.0, 0.5], 0.6, plain(LINEN))
        .ellipsoid([0.0, -10.0, 0.0], [12.0, 9.0, 5.0], DRIFTED)
}

/// A few pickets, and a coat somebody hung there and did not come back for.
pub fn coat_on_a_fence() -> Model {
    let coat = plain(OCHRE).grimy(1.0).snowed(0.35);
    let mut model = Model::new();
    for y in [-16.0, 0.0, 16.0] {
        model = model.cuboid([-1.5, y - 1.5, 0.0], [1.5, y + 1.5, 27.0], POST);
    }
    model
        .cuboid([1.5, -20.0, 20.0], [2.5, 18.0, 23.0], BOARDS)
        .cuboid([1.5, -14.0, 9.0], [2.5, 20.0, 12.0], BOARDS)
        .cuboid([2.5, -7.0, 8.0], [5.5, 5.0, 25.0], coat)
        .cuboid([2.5, -10.0, 13.0], [5.0, -7.0, 24.0], coat)
        .cuboid([2.5, 5.0, 13.0], [5.0, 8.0, 24.0], coat)
        .cuboid([1.0, -9.0, 25.0], [5.5, 7.0, 27.0], plain(SNOW))
        .cuboid([5.5, -1.5, 8.0], [5.8, -0.5, 24.0], plain(COAL))
        .ellipsoid([0.0, -3.0, 0.0], [9.0, 22.0, 5.0], DRIFTED)
}

/// Laid for three, out in the open. Two have a chair.
pub fn laid_table() -> Model {
    let cloth = plain(LINEN).grimy(0.8).snowed(0.55);
    let bowl = plain(PALE).grimy(0.5);
    let mut model = Model::new();
    for (x, y) in [(-8.0, -12.0), (8.0, -12.0), (-8.0, 12.0), (8.0, 12.0)] {
        model = model.cylinder([x, y, 0.0], 2, 1.2, 15.0, POST);
    }
    model = model
        .cuboid([-10.0, -15.0, 15.0], [10.0, 15.0, 17.0], cloth)
        .cuboid([10.0, -15.0, 10.0], [10.4, 15.0, 17.0], cloth)
        .cylinder([0.0, 1.0, 17.0], 2, 2.2, 5.0, STEEL);
    for (x, y) in [(5.0, -9.0), (5.0, 9.0), (-5.0, -9.0)] {
        model = model.cylinder([x, y, 17.0], 2, 2.8, 1.5, bowl).cylinder(
            [x, y, 18.5],
            2,
            2.1,
            0.3,
            plain(SNOW),
        );
    }
    for y in [-9.0, 9.0] {
        model = model
            .cuboid([15.0, y - 4.0, 9.0], [22.0, y + 4.0, 11.0], BOARDS)
            .cuboid([15.5, y - 3.5, 0.0], [17.0, y - 2.0, 9.0], POST)
            .cuboid([20.0, y + 2.0, 0.0], [21.5, y + 3.5, 9.0], POST)
            .cuboid([20.5, y - 4.0, 11.0], [22.0, y + 4.0, 23.0], BOARDS);
    }
    model.shadow([4.0, 0.0], [20.0, 19.0])
}

/// Each has its own stake, and room was left for more.
pub fn mounds() -> Model {
    let mut model = Model::new();
    for y in [-26.0, 0.0, 26.0] {
        model = model
            .ellipsoid([0.0, y, -1.0], [19.0, 7.5, 7.0], DRIFTED)
            .cuboid([-22.0, y - 1.0, 0.0], [-20.5, y + 1.0, 17.0], POST)
            .cuboid(
                [-20.5, y - 3.5, 11.0],
                [-20.0, y + 3.5, 16.0],
                plain(LINEN).grimy(1.0).rusty(0.4),
            );
    }
    model
}
