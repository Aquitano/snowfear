//! The bridge on the way to the plant, and the gorge under it.

use bevy::prelude::*;

use super::{
    TO_RAIL,
    palette::*,
    raster::{self, Model, Seen, Texture, clouds, noise, plain, smooth_noise, textured, tone},
    wilds::STEEL,
};

/// Length of one piece of the bridge, in tiles.
pub const DECK: f32 = 4.0;

pub fn deck() -> Model {
    let half = DECK * 8.0;
    let sleepers = textured(DARK_WOOD, Texture::Planks(1, 8.0))
        .grimy(1.0)
        .snowed(0.35);
    let mut model = Model::new()
        .cuboid([-52.0, -half, 0.0], [52.0, half, 1.0], sleepers)
        .cuboid([46.0, -half, 0.0], [52.0, half, 4.0], STEEL);
    for x in [-TO_RAIL, TO_RAIL] {
        model = model.cuboid([x - 1.5, -half, 1.0], [x + 1.5, half, 3.0], plain(IRON));
    }
    model
}

/// The side of the bridge. One sees the one behind the train.
pub fn girder() -> Model {
    let half = DECK * 8.0;
    let mut model = Model::new()
        .cuboid([-3.0, -half, 0.0], [3.0, half, 6.0], STEEL)
        .cuboid([-3.0, -half, 44.0], [3.0, half, 49.0], STEEL.snowed(0.6));
    for y in [-half, 0.0] {
        model = model
            .cuboid([-2.0, y, 6.0], [2.0, y + 4.0, 44.0], STEEL)
            .capsule([0.0, y + 2.0, 6.0], [0.0, y + half, 44.0], 1.6, STEEL)
            .capsule([0.0, y + half, 6.0], [0.0, y + 2.0, 44.0], 1.6, STEEL);
    }
    model
}

/// The gorge under the bridge in tiles, across the line and along it.
pub const GORGE: Vec2 = Vec2::new(72.0, 24.0);

/// One looks down the wall on its far side, until it is too dark.
pub fn paint_gorge(seen: Seen) -> (Image, Vec2) {
    let size = GORGE * 16.0;
    raster::ground(seen, size.x, size.y, |x, y| {
        let ragged = |phase: f32| {
            let coarse = smooth_noise(x / 34.0 + phase, phase) * 20.0;
            coarse + smooth_noise(x / 7.0 + phase, 3.0) * 7.0
        };
        // The line needs firm ground right up to the bridge.
        let is_line = ((x - size.x / 2.0).abs() / 70.0).min(1.0);
        let down = y - ragged(0.0) * is_line;
        let left = size.y - ragged(40.0) * is_line - y;
        if down < 0.0 || left < 0.0 {
            return None;
        }
        let grit = noise(x as i32, y as i32);
        if left < 5.0 {
            return Some(tone(&SNOW, 0.9 + grit * 0.5));
        }
        let crag = clouds(x / 15.0, down / 40.0 + 5.0);
        let ledge = ((down + crag * 40.0) / 23.0).fract() < 0.16;
        let level = 2.7 + (crag - 0.5) * 2.4 - down / 48.0;
        Some(match ledge && down < 120.0 {
            true => tone(&SNOW, level * 0.8),
            false if down < 150.0 => tone(&STONE, level),
            false => tone(&COAL, 0.3 + crag * 0.4 + grit * 0.1),
        })
    })
}
