//! A panorama of the hills beyond the railway. Paint strips of a height field from
//! the far side of the pass to the near side. Keep the slopes instead of their
//! colours so the same summits can catch the sun at either end of the day.

use bevy::{prelude::*, render::render_resource::TextureFormat};

use crate::art::raster::{blend, noise, passing_image};

const ROUND: i32 = 4096;
const HIGH: i32 = 256;

// All horizontal periods divide ROUND. The last gully wraps onto the first column.
fn fold(x: f32, y: f32, wide: i32) -> f32 {
    blend(x / wide as f32, y / wide as f32, |i, j| {
        noise(i.rem_euclid(ROUND / wide), j + wide * 7)
    }) - 0.5
}

// Look east to the double peak, north to a long broken escarpment, west to the
// saddle above the end of the line. The pass is lowest in the direction of dawn.
// Column, elevation, pitch of the flanks, and how far the spur leans into the valley.
const SUMMITS: &[(f32, f32, f32, f32)] = &[
    (82., 185., 0.67, -0.75),
    (151., 164., 1.03, 0.61),
    (522., 116., 0.56, 1.04),
    (966., 174., 0.83, -0.68),
    (1104., 153., 0.42, 0.71),
    (1289., 131., 0.53, 1.15),
    (1453., 164., 0.78, -0.87),
    (1781., 100., 0.32, 0.8),
    (2092., 157., 0.71, 0.8),
    (2282., 211., 0.58, -1.02),
    (2430., 144., 0.48, 1.25),
    (2692., 109., 0.36, -0.2),
    (3148., 87., 0.42, 0.84),
    (3420., 127., 0.52, -0.5),
    (3640., 192., 0.72, 0.86),
    (3767., 132., 0.68, 0.5),
];

fn height(col: i32, row: i32) -> f32 {
    let way = row as f32;
    let x = col as f32 + 26.0 * fold(col as f32, way * 0.73, 64);
    let mut peaks = 56.0;
    for &(crest, high, slope, lean) in SUMMITS {
        let arc = (x - crest - way * lean).abs();
        let distance = arc.min(ROUND as f32 - arc);
        peaks = f32::max(peaks, high - distance * slope);
    }
    // Long flutes down the rock faces cut across shorter horizontal ledges.
    let at = x + way * (0.52 + 1.68 * fold(x, way, 512));
    let gully = (fold(at, way, 32) + 0.25 * fold(at, way * 0.68, 8)).abs();
    let strata = way * 1.87 + fold(x, 0., 128) * 55.0;
    let ledge = fold(at, strata, 16);
    let scree = 6.8 * ledge + 2.5 * fold(at, strata, 4) + 1.8 * fold(at, way, 2);
    0.86 * peaks + 9.0 - 27.0 * gully + scree - way * 1.86
}

// R and G are the normal along the horizon and up. B is how much snow the
// ledge holds and A how much of it one can see through the valley mist.
fn peaks(pixels: &mut [[u8; 4]]) {
    let mut previous = vec![0.0; ROUND as usize];
    let mut next = previous.clone();
    for row in 0..128 {
        for col in 0..ROUND {
            next[col as usize] = height(col, row);
        }
        for col in 0..ROUND {
            let at = col as usize;
            let top = if row == 127 { 0.0 } else { next[at] };
            let across = next[((col + 1) % ROUND) as usize] - next[at];
            let down = previous[at] - top;
            let face = Vec3::new(-across, down * 0.35, 1.0).normalize();
            let grain = noise(col, row);
            let snow = (face.z * 2.3 + top * 0.0058 + grain * 0.29 - 1.64).clamp(0.0, 1.0);
            let opacity = (top * 0.0052).clamp(0.0, 0.52);
            let color = [face.x * 0.5 + 0.5, face.z, snow, opacity];
            let color = color.map(|part| (part * 255.0) as u8);
            let from = (top as i32).max(0);
            let to = (previous[at] as i32).min(HIGH);
            for up in from..to {
                pixels[(up * ROUND + col) as usize] = color;
            }
        }
        std::mem::swap(&mut previous, &mut next);
    }
}

/// Two lines of spruce emerge from the mist at the foot of the pass.
fn foothills(pixels: &mut [[u8; 4]], back: bool) {
    let (base, offset, density) = if back {
        (42.0, 19.0, 0.46)
    } else {
        (17.0, 157.0, 0.64)
    };
    for col in 0..ROUND {
        let x = col as f32;
        let hill = (base + fold(x, offset, 128) * 40.0 + fold(x, offset, 32) * 13.0).max(5.0);
        let tree = noise(col / 4, offset as i32);
        let point = 1.0 - (col.rem_euclid(4) as f32 - 2.0).abs() * 0.42;
        let high = hill + point * (4.0 + tree * 13.0) + noise(col, 39) * 4.0;
        for up in 0..high as i32 {
            let fog = (up as f32 / high).powi(2);
            let visible = density * fog * (0.76 + 0.24 * tree);
            pixels[(up * ROUND + col) as usize] = [128, 0, 0, (visible * 255.0) as u8];
        }
    }
}

pub(super) fn picture() -> Image {
    let mut pixels = vec![[0; 4]; (ROUND * HIGH) as usize];
    peaks(&mut pixels);
    foothills(&mut pixels, true);
    foothills(&mut pixels, false);
    // Two rows per turn, so the panorama also fits a 2048-wide WebGL texture.
    // high_country in light.wesl reads them in the same order.
    passing_image(
        UVec2::new(ROUND as u32 / 2, HIGH as u32 * 2),
        pixels.into_flattened(),
        TextureFormat::Rgba8Unorm,
    )
}
