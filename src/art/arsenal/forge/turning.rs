//! Joined rings for turned metal, and for carving a stock through a set of
//! cross sections. Each has its own normals, so that a bevel can meet a
//! polished barrel sharply without a seam running the length of the barrel.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::art::raster::{Shell, grain::Finish, upright};

#[derive(Clone, Copy)]
pub(super) struct Ink(pub u32, pub Finish);

/// Where a weapon is put together. Ahead is x, y goes to the right and z up.
pub(super) struct Bench {
    shell: Shell,
    /// -1 while the left half of a pair is made.
    side: f32,
}

/// What `Bench::with` begins. It lies along x.
pub(super) struct Piece<'a> {
    bench: &'a mut Bench,
    ink: Ink,
    y: f32,
    z: f32,
    power: f32,
    r: f32,
}

type Point = [f32; 3];

/// So many places evenly around a circle, as sine and cosine.
pub(super) fn around(count: usize) -> impl Iterator<Item = (f32, f32)> {
    (0..count).map(move |i| (TAU * i as f32 / count as f32).sin_cos())
}

impl Bench {
    pub fn make(build: impl FnOnce(&mut Self)) -> Shell {
        let mut bench = Self {
            shell: Shell::default(),
            side: 1.,
        };
        build(&mut bench);
        // Each paint needs only a swatch. The grain has its own coordinates.
        let mut shell = bench.shell;
        shell.sizes = 1;
        shell.size = UVec2::new(shell.pixels.len() as u32 / 4, 1);
        let heights = shell.places.iter().map(|&[_, y, _]| y);
        let bottom = heights.clone().fold(f32::MAX, f32::min);
        let top = heights.fold(f32::MIN, f32::max);
        for (&[_, y, _], uv) in shell.places.iter().zip(&mut shell.uvs) {
            uv[0] /= shell.size.x as f32;
            shell.shares.push([(y - bottom) / (top - bottom), 0.]);
        }
        shell
    }

    /// Builds something on the left and again on the right. It says how far from the middle it is.
    pub fn both_sides(&mut self, build: impl Fn(&mut Self)) {
        for side in [-1., 1.] {
            self.side = side;
            build(self);
        }
    }

    fn at(&self, [x, y, z]: Point) -> Vec3 {
        Vec3::new(x, y * self.side, z)
    }

    fn swatch(&mut self, ink: Ink) -> f32 {
        let [lit, r, g, b] = ink.0.to_be_bytes();
        let rgba = [r, g, b, if lit == 0 { 255 } else { 200 }];
        let pixels = &mut self.shell.pixels;
        let known = pixels.as_chunks::<4>().0.iter().position(|p| *p == rgba);
        let index = known.unwrap_or_else(|| {
            pixels.extend(rgba);
            pixels.len() / 4 - 1
        });
        index as f32 + 0.5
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

    fn sweep(&mut self, ink: Ink, sides: usize, power: f32, rings: &[(Vec3, Vec3, Vec3)]) {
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

    /// Begins a piece whose shape follows as a list, round and in the middle unless it is told otherwise.
    pub fn with(&mut self, ink: Ink) -> Piece<'_> {
        Piece {
            bench: self,
            ink,
            y: 0.,
            z: 0.,
            power: 1.,
            r: 1.,
        }
    }

    pub fn rod(&mut self, ink: Ink, a: Point, b: Point, r: f32) {
        let (a, b) = (self.at(a), self.at(b));
        let sides = if r < 0.5 {
            8
        } else if r < 1.6 {
            12
        } else {
            20
        };
        self.turn(ink, (b - a).normalize(), sides, [(a, r, r), (b, r, r)], 1.);
    }

    /// A band around the middle of the gun, at this height and from where to where along it.
    pub fn ring(&mut self, ink: Ink, z: f32, [from, to]: [f32; 2], r: f32) {
        self.band(ink, [from, 0., z], [to, 0., z], r);
    }

    /// A cylinder with broken edges at both ends.
    pub fn band(&mut self, ink: Ink, a: Point, b: Point, r: f32) {
        let (a, b) = (self.at(a), self.at(b));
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

    pub fn bead(&mut self, ink: Ink, at: Point, r: f32) {
        let at = self.at(at);
        self.turn(
            ink,
            Vec3::X,
            12,
            (-3..=3).map(|i| {
                let (s, c) = (i as f32 * 0.47).sin_cos();
                (at + Vec3::X * (s * r), r * c, r * c)
            }),
            1.,
        );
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

impl Piece<'_> {
    pub fn beside(self, y: f32) -> Self {
        Self { y, ..self }
    }

    pub fn up(self, z: f32) -> Self {
        Self { z, ..self }
    }

    /// 1 is oval. Lower numbers make squarer shoulders.
    pub fn square(self, power: f32) -> Self {
        Self { power, ..self }
    }

    pub fn thick(self, r: f32) -> Self {
        Self { r, ..self }
    }

    /// Each section says how far ahead it is, how high its middle is, and half its width and height.
    pub fn carve(self, sections: &[[f32; 4]]) {
        self.along(20, sections.iter().copied());
    }

    /// How far ahead, and the radius there.
    pub fn lathe(self, profile: &[[f32; 2]]) {
        self.along(24, profile.iter().map(|&[x, r]| [x, 0., r, r]));
    }

    fn along(self, sides: usize, sections: impl Iterator<Item = [f32; 4]>) {
        let middle = self.bench.at([0., self.y, self.z]);
        let sections = sections.map(|[x, z, w, h]| (middle + Vec3::new(x, 0., z), w, h));
        (self.bench).turn(self.ink, Vec3::X, sides, sections, self.power);
    }

    /// For a bar that turns a corner. Each ring is its middle and its two short axes.
    pub fn sweep(self, rings: &[(Vec3, Vec3, Vec3)]) {
        self.bench.sweep(self.ink, 16, self.power, rings);
    }

    pub fn wire(self, points: &[Point]) {
        for pair in points.windows(2) {
            self.bench.rod(self.ink, pair[0], pair[1], self.r);
        }
        for &p in &points[1..points.len() - 1] {
            self.bench.bead(self.ink, p, self.r);
        }
    }
}
