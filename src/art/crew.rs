//! The people who can be a player. They are painted, not modelled: `assets/survivors/poses.py` cuts
//! all their poses out of one reference picture.

use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};

use super::{
    Look,
    palette::DENIM,
    raster::{self, Model, plain},
};
use crate::wardrobe::Skin;

/// How many pixels a person has for each one of the world.
pub const FINE: f32 = 2.0;

/// One pose in a sheet, and the place in it where somebody stands. The bands around the arms are in
/// a second row below.
const CELL: UVec2 = UVec2::new(136, 116);
const FEET: UVec2 = UVec2::new(62, 98);
const FALLEN: u32 = 18;

/// The two players have bands around their arms in the colours the game calls them by.
const BANDS: [[f32; 3]; 2] = [[215.0, 140.0, 50.0], [60.0, 170.0, 165.0]];
/// The bands are painted in greys around this one.
const BAND_GREY: f32 = 115.0;

/// Which pose of a sheet, and whether it is turned over.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Cell {
    column: u32,
    mirrored: bool,
}

/// Everybody is painted from one side only, on the way to the lower right. On the way to the left that
/// picture is turned over.
pub fn cell(look: Look) -> Option<Cell> {
    let (column, direction) = match look {
        Look::Survivor {
            direction,
            frame,
            load,
            bar,
            ..
        } => {
            let pose = if frame < 4 { frame } else { 4 + u8::from(bar) };
            (u32::from(load * 6 + pose), direction)
        }
        Look::Fallen { direction, .. } => (FALLEN, direction),
        _ => return None,
    };
    Some(Cell {
        column,
        mirrored: (2..=4).contains(&direction),
    })
}

/// All poses of one of them.
pub fn sheet(skin: Skin) -> Image {
    let png: &[u8] = match skin {
        Skin::Lineman => include_bytes!("../../assets/survivors/lineman.png"),
        Skin::Officer => include_bytes!("../../assets/survivors/officer.png"),
        Skin::Trapper => include_bytes!("../../assets/survivors/trapper.png"),
        Skin::Welder => include_bytes!("../../assets/survivors/welder.png"),
        Skin::Student => include_bytes!("../../assets/survivors/student.png"),
        Skin::Hunter => include_bytes!("../../assets/survivors/hunter.png"),
        Skin::Miner => include_bytes!("../../assets/survivors/miner.png"),
        Skin::Hiker => include_bytes!("../../assets/survivors/hiker.png"),
        Skin::Drifter => include_bytes!("../../assets/survivors/drifter.png"),
    };
    Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::default(),
    )
    .expect("the sheets are part of the game")
}

/// Returns the picture and the place in it where they stand, in pixels of the world. As in every
/// solid picture the alpha is 255 minus the height above the floor.
pub fn cut(sheet: &Image, cell: Cell, band: Option<u8>) -> (Image, Vec2) {
    let texels = sheet.data.as_deref().unwrap_or_default();
    let texel = |column: u32, row: u32| -> [u8; 4] {
        let at = ((row * sheet.width() + cell.column * CELL.x + column) * 4) as usize;
        [texels[at], texels[at + 1], texels[at + 2], texels[at + 3]]
    };
    let mut pixels = Vec::with_capacity((CELL.x * CELL.y * 4) as usize);
    for row in 0..CELL.y {
        for column in 0..CELL.x {
            let column = if cell.mirrored {
                CELL.x - 1 - column
            } else {
                column
            };
            let [red, green, blue, alpha] = texel(column, row);
            if alpha == 0 {
                pixels.extend([0; 4]);
                continue;
            }
            let [grey, _, _, on_band] = texel(column, row + CELL.y);
            let color = match band {
                Some(who) if on_band > 0 => BANDS[who as usize]
                    .map(|channel| (channel * grey as f32 / BAND_GREY).min(255.0) as u8),
                _ => [red, green, blue],
            };
            pixels.extend(color);
            pixels.push(255 - height(cell, row));
        }
    }
    let feet = if cell.mirrored {
        CELL.x - FEET.x
    } else {
        FEET.x
    };
    (
        raster::image(CELL.x, CELL.y, pixels),
        Vec2::new(feet as f32, FEET.y as f32) / FINE,
    )
}

/// How high above the floor a row is, as if they were painted on a board that stands there.
fn height(cell: Cell, row: u32) -> u8 {
    if cell.column == FALLEN {
        return 5;
    }
    (FEET.y.saturating_sub(row) as f32 / FINE) as u8 + 1
}

/// What stands in the light in their place. It runs along the board they are painted on.
pub fn stand_in(cell: Cell) -> Model {
    let cloth = plain(DENIM);
    if cell.column == FALLEN {
        let lengthwise = if cell.mirrored { Vec3::Y } else { Vec3::X };
        return Model::new()
            .capsule(
                lengthwise * -13.0 + Vec3::Z * 4.0,
                lengthwise * 13.0 + Vec3::Z * 4.0,
                5.0,
                cloth,
            )
            .shadow([0.0, 0.0], [15.0, 15.0]);
    }
    let across = |half: f32, up: f32| [Vec3::new(-half, half, up), Vec3::new(half, -half, up)];
    let [left, right] = across(3.0, 3.0);
    let [left_hip, right_hip] = across(2.4, 14.0);
    let [left_hem, right_hem] = across(4.5, 19.0);
    let [left_shoulder, right_shoulder] = across(4.5, 29.0);
    Model::new()
        .capsule(left, left_hip, 3.0, cloth)
        .capsule(right, right_hip, 3.0, cloth)
        .capsule(left_hem, right_hem, 5.0, cloth)
        .capsule(left_shoulder, right_shoulder, 5.0, cloth)
        .ellipsoid([0.0, 0.0, 38.0], [4.5, 4.5, 6.0], cloth)
        .shadow([0.0, 0.0], [10.0, 10.0])
}
