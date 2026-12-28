//! What a model covers seen from above, for shadows.

use bevy::prelude::*;

use super::{HIGHEST, Model, Shape, Texture};

/// Pixels of model space along one side of a column.
pub const COLUMN: f32 = 2.0;
/// Wires and struts thinner than this cast no shadow. Everything else is at least two columns wide,
/// or its shadow would break up into dots.
const THINNEST: f32 = 0.75;
const THIN: f32 = 2.1;

/// Everything above one small square of ground.
#[derive(Clone, Copy, Default)]
pub struct Column {
    /// Bottom and top of up to two solid stretches, from low to high.
    pub solid: [[u8; 2]; 2],
    /// How dark the floor is right under and beside a thing.
    pub contact: u8,
    pub roofed: bool,
}

impl Column {
    /// What is solid here without the roof, which is always the upper stretch.
    pub fn walls(&self) -> [[u8; 2]; 2] {
        if self.roofed {
            [self.solid[0], [0; 2]]
        } else {
            self.solid
        }
    }
}

/// Adds a solid stretch above a column. Of three stretches the two closest become one.
pub fn add_stretch(solid: &mut [[u8; 2]; 2], [bottom, top]: [u8; 2]) {
    if top <= bottom {
        return;
    }
    let mut parts = [solid[0], solid[1], [bottom, top]];
    parts.sort_unstable_by_key(|part| if part[1] == 0 { u8::MAX } else { part[0] });
    let mut joined = [[0; 2]; 3];
    let mut count = 0;
    for part in parts.into_iter().filter(|part| part[1] > 0) {
        if count > 0 && part[0] <= joined[count - 1][1] {
            joined[count - 1][1] = joined[count - 1][1].max(part[1]);
        } else {
            joined[count] = part;
            count += 1;
        }
    }
    let [a, b, c] = joined;
    *solid = match count {
        3 if b[0] - a[1] <= c[0] - b[1] => [[a[0], b[1]], c],
        3 => [a, [b[0], c[1]]],
        _ => [a, b],
    };
}

/// The columns of a model, `size.x` to a row.
#[derive(Clone)]
pub struct Footprint {
    /// First column, counted from where the model stands.
    pub corner: IVec2,
    pub size: IVec2,
    pub columns: Vec<Column>,
}

impl Model {
    pub fn footprint(&self) -> Footprint {
        let mut bounds = Rect::EMPTY;
        let mut add = |min: Vec3, max: Vec3| {
            bounds = bounds.union(Rect::from_corners(min.truncate(), max.truncate()));
        };
        for (shape, _) in &self.solids {
            let (min, max) = shape.extent();
            add(min, max);
        }
        if let Some((min, max)) = self.roof {
            add(min, max);
        }
        if let Some((center, radii)) = self.shadow {
            add((center - radii).extend(0.0), (center + radii).extend(0.0));
        }
        let corner = (bounds.min / COLUMN).floor().as_ivec2();
        let size = (bounds.max / COLUMN).ceil().as_ivec2() - corner;
        let mut columns = vec![Column::default(); size.element_product() as usize];
        let height = |z: f32| z.round().clamp(0.0, HIGHEST as f32) as u8;
        let center = |x, y| (corner + IVec2::new(x, y)).as_vec2() * COLUMN + COLUMN / 2.0;
        // Project each piece onto just the columns under it. Thin struts throw a slightly
        // wider shadow. Glass casts none. Keep the order when joining overlapping spans.
        for (shape, material) in &self.solids {
            if matches!(material.texture, Texture::Pane(_)) {
                continue;
            }
            let (min, max) = shape.extent();
            let from =
                (((min.truncate() - THIN) / COLUMN).floor().as_ivec2() - corner).max(IVec2::ZERO);
            let to = (((max.truncate() + THIN) / COLUMN).ceil().as_ivec2() - corner).min(size);
            for y in from.y..to.y {
                for x in from.x..to.x {
                    let column = &mut columns[(y * size.x + x) as usize];
                    shape.stretches(center(x, y), &mut |(bottom, top)| {
                        add_stretch(&mut column.solid, [height(bottom), height(top)])
                    });
                }
            }
        }
        if self.roof.is_some() || self.shadow.is_some() {
            for y in 0..size.y {
                for x in 0..size.x {
                    let column = &mut columns[(y * size.x + x) as usize];
                    let at = center(x, y);
                    if let Some((min, max)) = self.roof
                        && Rect::from_corners(min.truncate(), max.truncate()).contains(at)
                    {
                        add_stretch(&mut column.solid, [height(min.z), height(max.z)]);
                        column.roofed = true;
                    }
                    if let Some((middle, radii)) = self.shadow {
                        column.contact = match ((at - middle) / radii).length() {
                            ..0.7 => 130,
                            ..1.0 => 70,
                            _ => 0,
                        };
                    }
                }
            }
        }
        Footprint {
            corner,
            size,
            columns,
        }
    }
}

impl Shape {
    /// Calls `add` with the heights between which the shape is solid above a point.
    fn stretches(&self, at: Vec2, add: &mut impl FnMut((f32, f32))) {
        match *self {
            Shape::Turned { base, ref rings } => {
                let offset = at - base.truncate();
                for &[lo, hi] in rings.array_windows::<2>() {
                    let inside = |t| {
                        let radius = lo.lerp(hi, t).truncate().max(Vec2::splat(1e-3));
                        (offset / radius).length_squared() <= 1.
                    };
                    let (bottom, top) = (inside(0.), inside(1.));
                    if bottom && top {
                        add((base.z + lo.z, base.z + hi.z));
                    } else if bottom || top {
                        let (mut a, mut b) = (0., 1.);
                        for _ in 0..8 {
                            let mid = 0.5 * (a + b);
                            if inside(mid) == bottom {
                                a = mid;
                            } else {
                                b = mid;
                            }
                        }
                        let edge = base.z + lo.lerp(hi, (a + b) * 0.5).z;
                        if bottom {
                            add((base.z + lo.z, edge));
                        } else {
                            add((edge, base.z + hi.z));
                        }
                    }
                }
            }
            Shape::Cuboid { min, max, ref cuts } => {
                if at.cmplt(min.truncate()).any() || at.cmpge(max.truncate()).any() {
                    return;
                }
                let (mut bottom, mut top) = (min.z, max.z);
                for cut in cuts {
                    let left = cut.reach - cut.normal.truncate().dot(at);
                    match cut.normal.z {
                        0.0 if left < 0.0 => return,
                        0.0 => {}
                        up if up > 0.0 => top = top.min(left / up),
                        down => bottom = bottom.max(left / down),
                    }
                }
                add((bottom, top));
            }
            Shape::Ellipsoid { center, radii } => {
                let inside = 1.0 - ((at - center.truncate()) / radii.truncate()).length_squared();
                if radii.max_element() > THINNEST && inside > 0.0 {
                    let half = radii.z * inside.sqrt();
                    add((center.z - half, center.z + half));
                }
            }
            Shape::Cylinder {
                base,
                axis: 2,
                radius,
                length,
            } => {
                if radius > THINNEST && at.distance(base.truncate()) < radius.max(THIN) {
                    add((base.z, base.z + length));
                }
            }
            Shape::Cylinder {
                base,
                axis,
                radius,
                length,
            } => {
                let along = at[axis] - base[axis];
                let aside = at[1 - axis] - base[1 - axis];
                let wide = radius.max(THIN);
                if radius > THINNEST && (0.0..length).contains(&along) && aside.abs() < wide {
                    let half = (wide * wide - aside * aside).sqrt();
                    add((base.z - half, base.z + half));
                }
            }
            Shape::Capsule { from, to, radius } => {
                if radius < THINNEST {
                    return;
                }
                let wide = radius.max(THIN);
                let beads = (from.distance(to) / wide).ceil().max(1.0);
                for bead in 0..=beads as i32 {
                    let center = from.lerp(to, bead as f32 / beads);
                    let inside = wide * wide - at.distance_squared(center.truncate());
                    if inside > 0.0 {
                        add((center.z - inside.sqrt(), center.z + inside.sqrt()));
                    }
                }
            }
        }
    }
}
