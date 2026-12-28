//! The two railway views, before boarding and on the way home, share a
//! small pixel surface. A pixel here is one step on the same grid as the
//! letters beside it. All the effects are local to the person looking.

use crate::art::raster;
use bevy::prelude::*;

pub(super) fn dimensions(window: &Window, scale: &UiScale) -> IVec2 {
    let pixel = scale.0 * window.scale_factor();
    (window.physical_size().as_vec2() / pixel)
        .round()
        .as_ivec2()
        .clamp(IVec2::new(280, 180), IVec2::new(960, 500))
}

pub(super) struct Scene {
    pub(super) pixels: Vec<u8>,
    pub(super) width: i32,
    pub(super) height: i32,
}

pub(super) fn mix(a: u32, b: u32, by: f32) -> u32 {
    let t = (by.clamp(0., 1.) * 256.) as u32;
    let r = 256 - t;
    let rb = ((a & 0xff00ff) * r + (b & 0xff00ff) * t) >> 8 & 0xff00ff;
    let g = ((a & 0xff00) * r + (b & 0xff00) * t) >> 8 & 0xff00;
    rb | g
}

pub(super) fn hash(i: i32) -> i32 {
    let x = (i as u32).wrapping_mul(0x9e3779b9);
    let x = (x ^ (x >> 15)).wrapping_mul(0x21f0aaad);
    ((x ^ (x >> 16)) & 0x7fff_ffff) as i32
}

impl Scene {
    pub(super) fn paint(self, texture: &mut Image) {
        let w = self.width as u32;
        let h = self.height as u32;
        if texture.size() == UVec2::new(w, h) {
            texture.data = Some(self.pixels);
        } else {
            *texture = raster::image(w, h, self.pixels);
        }
    }

    pub(super) fn new(size: IVec2) -> Self {
        Self {
            pixels: vec![255; 4 * size.element_product() as usize],
            width: size.x,
            height: size.y,
        }
    }

    pub(super) fn ink(&mut self, x: i32, y: i32, colour: u32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        self.pixels[i..i + 3].copy_from_slice(&colour.to_be_bytes()[1..]);
    }

    pub(super) fn tint(&mut self, x: i32, y: i32, colour: u32, by: f32) {
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let old = u32::from_be_bytes([0, self.pixels[i], self.pixels[i + 1], self.pixels[i + 2]]);
        self.ink(x, y, mix(old, colour, by));
    }

    pub(super) fn bar(&mut self, x: i32, y: i32, w: i32, h: i32, colour: u32) {
        let left = x.max(0);
        let right = (x + w).min(self.width);
        if left >= right {
            return;
        }
        let p = (colour << 8 | 255).to_be_bytes();
        for row in y.max(0)..(y + h).min(self.height) {
            let at = (row * self.width + left) as usize * 4;
            let end = at + (right - left) as usize * 4;
            self.pixels[at..end].as_chunks_mut::<4>().0.fill(p);
        }
    }

    pub(super) fn light(&mut self, x: i32, y: i32, r: i32, colour: u32, power: f32) {
        for dy in -r..=r {
            for dx in -r..=r {
                let inside = r * r - dx * dx - dy * dy;
                if inside > 0 {
                    let f = inside as f32 / (r * r) as f32;
                    self.tint(x + dx, y + dy, colour, f * f * power);
                }
            }
        }
    }

    pub(super) fn pine(&mut self, at: i32, base: i32, height: i32, dark: u32, rim: u32) {
        self.bar(at, base - height, 1, height, dark);
        for i in 0..height - 2 {
            // Uneven boughs catch the snow along the outer edges.
            let band_height = (height / 10).clamp(4, 15);
            let band = (i + height / 5) % band_height;
            let inches = hash((i / 3) * 331 + height) % 3;
            let full = (i + 2) * 3 / 13;
            let r = ((full * (band_height * 2 + band)) / (3 * band_height) + inches - 1).max(0);
            self.bar(at - r, base - height + i, 2 * r + 1, 1, dark);
            if band <= 3 && inches != 0 {
                self.bar(
                    at - r,
                    base - height + i,
                    (r / 3 + inches - 1).max(1),
                    1,
                    rim,
                );
            }
        }
    }
}
