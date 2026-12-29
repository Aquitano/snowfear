//! Joined rings for turned metal, and for carving a stock through a set of
//! cross sections. Each has its own normals, so that a bevel can meet a
//! polished barrel sharply without a seam running the length of the barrel.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::art::raster::{Shell, grain::Finish, upright};

#[derive(Clone, Copy)]
pub(super) struct Ink(pub u32, pub Finish);

#[derive(Default)]
pub(super) struct Bench {
    shell: Shell,
}

type Point = [f32; 3];

impl Bench {
    pub fn finish(mut self) -> Shell {
        // Each paint needs only a swatch. The grain has its own coordinates.
        let shell = &mut self.shell;
        shell.sizes = 1;
        shell.size = UVec2::new(shell.pixels.len() as u32 / 4, 1);
        let mut bottom = f32::MAX;
        let mut top = f32::MIN;
        for &[_, y, _] in &shell.places {
            bottom = bottom.min(y);
            top = top.max(y);
        }
        for (&[_, y, _], uv) in shell.places.iter().zip(&mut shell.uvs) {
            uv[0] /= shell.size.x as f32;
            shell.shares.push([(y - bottom) / (top - bottom), 0.]);
        }
        self.shell
    }

    fn swatch(&mut self, ink: Ink) -> f32 {
        let [lit, r, g, b] = ink.0.to_be_bytes();
        let rgba = [r, g, b, if lit == 0 { 255 } else { 200 }];
        let pixels = &mut self.shell.pixels;
        if let Some(i) = pixels.as_chunks::<4>().0.iter().position(|p| *p == rgba) {
            return i as f32 + 0.5;
        }
        let x = (pixels.len() / 4) as f32 + 0.5;
        pixels.extend(rgba);
        x
    }

    fn add(&mut self, point: Vec3, normal: Vec3, uv: Vec2, ink: Ink, x: f32) {
        self.shell.places.push(upright(point).to_array());
        self.shell.normals.push(normal.xzy().to_array());
        self.shell.uvs.push([x, 0.5]);
        self.shell.grain.push(ink.1.at(uv, 0.));
    }

    /// The two small axes point across a ring and the large one along the piece.
    /// The change to camera space reverses the winding of the triangles.
    fn turn(
        &mut self,
        ink: Ink,
        axis: Vec3,
        sides: usize,
        sections: impl IntoIterator<Item = (Vec3, f32, f32)>,
        power: f32,
    ) {
        let u = if axis.z.abs() < 0.99 {
            Vec3::Z.cross(axis)
        } else {
            Vec3::X.cross(axis)
        }
        .normalize();
        let v = axis.cross(u);
        let rings = sections
            .into_iter()
            .map(|(center, w, h)| (center, u * w, v * h))
            .collect::<Vec<_>>();
        self.sweep(ink, sides, power, &rings);
    }

    /// The bar turns a corner. Give each ring its own two short axes.
    pub fn sweep(&mut self, ink: Ink, sides: usize, power: f32, rings: &[(Vec3, Vec3, Vec3)]) {
        let swatch = self.swatch(ink);
        let full = |f: f32| {
            if f.abs() < 1e-5 {
                0.
            } else {
                f.signum() * f.abs().powf(power)
            }
        };
        let mut around = Vec::with_capacity(sides + 1);
        let (_, u, v) = rings[0];
        let mut last = u;
        let mut width = 0.;
        for i in 0..=sides {
            let (s, c) = (TAU * i as f32 / sides as f32).sin_cos();
            let (s, c) = (full(s), full(c));
            let here = u * c + v * s;
            width += here.distance(last);
            last = here;
            around.push((s, c, width));
        }
        let point = |ring: usize, side: usize| {
            let (center, u, v) = rings[ring];
            let (s, c, _) = around[side];
            center + u * c + v * s
        };
        let mut length = 0.;
        for j in 0..rings.len() - 1 {
            let at = self.shell.places.len() as u32;
            let next = length + rings[j + 1].0.distance(rings[j].0);
            for (i, &(_, _, across)) in around.iter().enumerate() {
                let along = point(j + 1, i) - point(j, i);
                for (k, distance) in [(j, length), (j + 1, next)] {
                    let p = point(k, i);
                    let tangent = (point(k, (i + 1) % sides) - p).normalize()
                        + (p - point(k, (i + sides - 1) % sides)).normalize();
                    let n = tangent.cross(along).normalize();
                    self.add(p, n, Vec2::new(distance, across), ink, swatch);
                }
                if i < sides {
                    let a = at + 2 * i as u32;
                    self.shell
                        .indices
                        .extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
                }
            }
            length = next;
        }
        for j in [0, rings.len() - 1] {
            let (_, u, v) = rings[j];
            let axis = u.cross(v).normalize();
            let facing = if j == 0 { -axis } else { axis };
            let at = self.shell.places.len() as u32;
            for i in 0..sides {
                let p = point(j, i);
                self.add(
                    p,
                    facing,
                    Vec2::new(p.dot(u.normalize()), p.dot(v.normalize())),
                    ink,
                    swatch,
                );
            }
            for i in 1..sides as u32 - 1 {
                let a = at + i;
                if j == 0 {
                    self.shell.indices.extend([at, a, a + 1]);
                } else {
                    self.shell.indices.extend([at, a + 1, a]);
                }
            }
        }
    }

    /// A section is distance ahead, height of the centre, half width, half height.
    /// Power 1 is oval. Lower numbers make squarer shoulders.
    pub fn carve(&mut self, ink: Ink, y: f32, power: f32, sections: &[[f32; 4]]) {
        self.turn(
            ink,
            Vec3::X,
            20,
            sections
                .iter()
                .map(|&[x, z, w, h]| (Vec3::new(x, y, z), w, h)),
            power,
        );
    }

    pub fn lathe(&mut self, ink: Ink, y: f32, z: f32, profile: &[[f32; 2]]) {
        self.turn(
            ink,
            Vec3::X,
            24,
            profile.iter().map(|&[x, r]| (Vec3::new(x, y, z), r, r)),
            1.,
        );
    }

    pub fn rod(&mut self, ink: Ink, a: Point, b: Point, r: f32) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let sides = if r < 0.5 {
            8
        } else if r < 1.6 {
            12
        } else {
            20
        };
        self.turn(ink, (b - a).normalize(), sides, [(a, r, r), (b, r, r)], 1.);
    }

    /// A cylinder with broken edges at both ends.
    pub fn band(&mut self, ink: Ink, a: Point, b: Point, r: f32) {
        let (a, b) = (Vec3::from(a), Vec3::from(b));
        let axis = (b - a).normalize();
        let bevel = (r * 0.12).min(a.distance(b) * 0.28);
        let step = axis * bevel;
        self.turn(
            ink,
            axis,
            20,
            [
                (a, r - bevel, r - bevel),
                (a + step, r, r),
                (b - step, r, r),
                (b, r - bevel, r - bevel),
            ],
            1.,
        );
    }

    pub fn bead(&mut self, ink: Ink, [x, y, z]: Point, r: f32) {
        self.turn(
            ink,
            Vec3::X,
            12,
            (-3..=3).map(|i| {
                let (s, c) = (i as f32 * 0.47).sin_cos();
                (Vec3::new(x + s * r, y, z), r * c, r * c)
            }),
            1.,
        );
    }

    pub fn wire(&mut self, ink: Ink, r: f32, points: &[Point]) {
        for pair in points.windows(2) {
            self.rod(ink, pair[0], pair[1], r);
        }
        for &p in &points[1..points.len() - 1] {
            self.bead(ink, p, r);
        }
    }

    pub fn facet(&mut self, ink: Ink, [a, b, c]: [Vec3; 3]) {
        let n = (b - a).cross(c - a).normalize();
        let x = self.swatch(ink);
        let at = self.shell.places.len() as u32;
        for p in [a, c, b] {
            self.add(p, n, p.xy(), ink, x);
        }
        self.shell.indices.extend([at, at + 1, at + 2]);
    }
}
