//! All the slanted floors share a pixel lattice. Sample the same two
//! layers of noise once across the union of their sizes, then let each
//! stop use its own buildings, paths and colours. Drop it after startup.

use super::{Map, Stop, raster, raster::Seen};
use bevy::prelude::*;

pub(super) fn weather(x: f32, y: f32) -> [f32; 2] {
    [
        raster::clouds(x / 14., y / 14.),
        raster::clouds(x / 22. + 40., y / 22.),
    ]
}

pub struct Grain {
    depth: f32,
    stride: usize,
    layers: Vec<[f32; 2]>,
}

impl Grain {
    pub fn new() -> Self {
        let size = Stop::ALL
            .into_iter()
            .map(|stop| Map::of(stop).size())
            .fold(IVec2::ZERO, IVec2::max)
            .as_vec2()
            * 16.;
        let stride = size.element_sum() as usize;
        let mut layers = vec![[0.; 2]; stride * (stride / 2)];
        for (row, line) in layers.chunks_exact_mut(stride).enumerate() {
            let down = row as f32 + 0.5;
            for (column, pixel) in line.iter_mut().enumerate() {
                let across = (column as f32 + 0.5 - size.y) * 0.5;
                let x = down + across;
                let y = down - across;
                if (0.0..size.x).contains(&x) && (0.0..size.y).contains(&y) {
                    *pixel = weather(x, y);
                }
            }
        }
        Self {
            depth: size.y,
            stride,
            layers,
        }
    }

    pub(super) fn at(&self, x: f32, y: f32) -> [f32; 2] {
        let column = (x - y + self.depth) as usize;
        let row = ((x + y) * 0.5) as usize;
        self.layers[row * self.stride + column]
    }

    pub fn floor(&self, stop: Stop) -> (Image, Vec2) {
        super::paint_with_weather(Seen::Slanted, stop, Some(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stop_and_its_two_half_pixel_offsets_sample_the_same_weather() {
        let field = Grain::new();
        for stop in Stop::ALL {
            let size = Map::of(stop).size().as_vec2() * 16.;
            for (x, y) in [
                (0., 0.),
                (16., 32.),
                (size.x - 1., size.y - 1.),
                (size.x - 2., 0.),
            ] {
                for f in [0.25, 0.75] {
                    let (x, y) = (x + f, y + (1. - f));
                    assert_eq!(field.at(x, y), weather(x, y), "{stop:?} {x} {y}");
                }
            }
        }
    }

    #[test]
    #[ignore = "draws and compares all thirty maps twice"]
    fn compare_all_floor_pixels() {
        use std::time::{Duration, Instant};
        let now = Instant::now();
        let field = Grain::new();
        let mut cached = now.elapsed();
        let mut fresh = Duration::ZERO;
        for stop in Stop::ALL {
            let now = Instant::now();
            let a = super::super::colour_floor(Seen::Slanted, stop, None, true);
            fresh += now.elapsed();
            let now = Instant::now();
            let b = field.floor(stop);
            cached += now.elapsed();
            assert!(
                a.1 == b.1 && a.0.size() == b.0.size() && a.0.data == b.0.data,
                "{stop:?}"
            );
        }
        eprintln!("Fresh {fresh:?}, shared {cached:?}");
    }
}
