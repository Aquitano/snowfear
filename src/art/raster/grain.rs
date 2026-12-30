//! Detail for looking at things close up. Four repeating reliefs share one small picture.
//! Red is value, green and blue are the slopes along and across the grain. Alpha picks
//! out a second pigment, such as the oxide under the paint on a plate of steel.

use bevy::{prelude::*, render::render_resource::TextureFormat};

use super::{Material, Texture, blend, noise, passing_image, shell::add_smaller};
use crate::art::{ice, palette::*};

const SIDE: i32 = 256;

/// The order of the four squares, then the finishes that reuse them. See solid.wesl.
#[derive(Clone, Copy)]
pub(in crate::art) enum Finish {
    Iron,
    Timber,
    Stone,
    Snow,
    Cloth,
    Ground,
    Brass,
    Matt,
    Spray,
    Brick,
    Blued,
    Varnish,
    Lens,
    Glacier,
    Bark,
    EndGrain,
}

impl Material {
    pub(super) fn finish(self) -> Finish {
        match self.texture {
            Texture::Log => Finish::Bark,
            Texture::Planks(..) => Finish::Timber,
            Texture::Bricks => Finish::Brick,
            Texture::Panels(..) => Finish::Stone,
            Texture::Snow => Finish::Snow,
            Texture::Wound(_) | Texture::Creased | Texture::Shaggy => Finish::Cloth,
            _ if self.ramp == BRASS => Finish::Brass,
            _ if matches!(self.ramp, STONE | PANEL | BRICK | SOIL) => Finish::Stone,
            _ if matches!(self.ramp, WOOD | DARK_WOOD) => Finish::Timber,
            _ if self.ramp == ice::GLACIER => Finish::Glacier,
            _ if matches!(self.ramp, SNOW | RIME | ICE | ice::FIRN) => Finish::Snow,
            _ if matches!(self.ramp, LINEN | LEATHER | DENIM | LAGGING) => Finish::Cloth,
            Texture::Plates(..) | Texture::Flaking(_) | Texture::Pane(_) => Finish::Iron,
            _ if matches!(self.ramp, IRON | RUST | HULL | GLASS) || self.rust > 0. => Finish::Iron,
            _ => Finish::Matt,
        }
    }
}

impl Finish {
    /// Coordinates belong to the object, independent of how the faces fit on its picture.
    pub(in crate::art) fn at(self, point: Vec2, detail: f32) -> [f32; 4] {
        [point.x, point.y, self as u8 as f32, detail]
    }
}

/// Opposite edges must meet both in colour and in slope. All periods divide SIDE.
fn patches(p: Vec2, across: i32, up: i32, seed: i32) -> f32 {
    let at = p * Vec2::new(across as f32, up as f32) / SIDE as f32;
    blend(at.x, at.y, |x, y| {
        noise((x & (across - 1)) + seed, (y & (up - 1)) - seed)
    }) - 0.5
}

fn grain_at(x: i32, y: i32) -> [[f32; 2]; 4] {
    let p = Vec2::new(x as f32, y as f32);
    let dot = noise(x, y) - 0.5;
    let large = patches(p, 4, 4, 37);
    let smudge = patches(p, 16, 16, 63);
    let grit = patches(p, 64, 64, 94);
    let scuff = patches(p, 128, 128, 8);
    let fleck = dot * 0.39 + scuff * 0.4 + grit * 0.45;

    // Water leaves a trail down the wall. Sharp flakes of paint stand above the corroded metal.
    let streak = patches(p, 64, 4, 24);
    let pits = large * 0.55 + smudge * 0.45 + streak * 0.26 + fleck * 0.68;
    let oxide = (pits * 4. - 0.18).clamp(0., 1.);
    let mill = patches(p, 8, 128, 9);
    let iron = fleck * 0.65 + streak * 0.16 + mill * 0.12 - 0.15 * oxide;

    // The lines bend together round knots, then split into individual fibres.
    let bend = patches(p, 4, 8, 27);
    let bent = p + Vec2::Y * (bend * 12. + smudge * 1.8 + grit * 0.6);
    let rings = patches(bent, 4, 64, 128);
    let threads = patches(bent, 16, 128, 82);
    let checks = (-rings * 4. - 1.2 + smudge).clamp(0., 1.);
    let wood = rings * 0.52 + threads * 0.38 + dot * 0.28 + mill * 0.16 - checks * 0.25;

    // Broken seams, with loose grains along the lip rather than a black drawn line.
    let broken = (smudge + large * 0.62 + grit * 0.17 + scuff * 0.08).abs();
    let crack = (1. - broken * 29.).max(0.) * (0.5 + large);
    let stone = smudge * 0.26 + fleck * 0.72 + 0.13 * large - crack * 0.4;

    // The lee side of each wind ripple gathers loose powder.
    let lee = patches(p + Vec2::Y * (large * 22. + smudge * 2.4), 4, 32, 7);
    let frost = lee * 0.36 + fleck * 0.38 + smudge * 0.18;
    [
        [iron, oxide],
        [wood, 0.5 + rings + threads * 0.35],
        [stone, 0.5 + large + grit * 0.4],
        [frost, (dot + 0.5).powi(8)],
    ]
}

pub fn picture() -> Image {
    let side = SIDE as usize;
    let field: Vec<_> = (0..SIDE)
        .flat_map(|y| (0..SIDE).map(move |x| grain_at(x, y)))
        .collect();
    let size = UVec2::splat(SIDE as u32 * 2);
    let mut pixels = Vec::with_capacity(side * side * 22);
    for row in 0..side * 2 {
        for col in 0..side * 2 {
            let square = row / side * 2 + col / side;
            let at = |x: usize, y: usize| field[(y % side) * side + x % side][square];
            let [value, pigment] = at(col, row);
            let across = at(col + side - 1, row)[0] - at(col + 1, row)[0];
            let up = at(col, row + side - 1)[0] - at(col, row + 1)[0];
            pixels.extend(
                [value + 0.5, across + 0.5, up + 0.5, pigment].map(|v| (v * 255. + 0.5) as u8),
            );
        }
    }
    let mut image = passing_image(size, pixels, TextureFormat::Rgba8Unorm);
    image.texture_descriptor.mip_level_count = add_smaller(image.data.as_mut().unwrap(), size);
    image
}
