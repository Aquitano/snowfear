//! Turns a model into sides with few corners and a picture that is painted on them, for the view
//! through one's own eyes. Start with the paint of the flat pictures, then give
//! each face coordinates for the finer grain seen up close.

use bevy::prelude::*;

use super::grain::Finish;
use super::{
    Area, Cut, Mark, Material, Model, Shape, Spot, Texture, main_axis, paint, smooth_noise,
};

/// What is drawn of a model: triangles, and the picture on them.
#[derive(Default)]
pub struct Shell {
    /// Corners in tiles, with y up.
    pub places: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// How far up each corner is, from the lowest one to the highest, 0 to 1, and how many smaller pictures
    /// follow the first one.
    pub shares: Vec<[f32; 2]>,
    /// Position along and across the grain, finish and wear (radius on a cut log).
    pub grain: Vec<[f32; 4]>,
    /// Smooth normals for the turned surfaces. An empty list leaves the
    /// normals to the shader, as on walls, boards and other flat faces.
    pub normals: Vec<[f32; 3]>,
    /// Optional end of the solid geometry, before adding cutouts.
    pub solid: Option<(usize, usize)>,
    pub indices: Vec<u32>,
    pub size: UVec2,
    /// Red, green, blue, and 0 where one sees through it or `GLOWS` where it is as bright as it is painted.
    pub pixels: Vec<u8>,
    /// The picture, and the same again half as large each time for what is far away.
    pub sizes: u32,
}

/// See `solid.wesl`.
const GLOWS: u8 = 200;
/// Pixels of model space to a tile.
const TILE: f32 = 16.0;
/// A picture has no more texels than this. What is larger gets coarser ones.
const MOST_TEXELS: f32 = 700_000.0;
/// Sides in the same plane would flicker, so whatever has been added later lies this much farther out.
const APART: f32 = 0.003;

/// Model space has z up and is left-handed. The space of the camera has y up.
pub fn upright(place: Vec3) -> Vec3 {
    place.xzy() / TILE
}

impl Shell {
    /// A picture that lies on the floor. `origin` is the texel at the place where it lies.
    pub fn flat(picture: &Image, origin: Vec2) -> Self {
        let size = picture.size();
        let mut pixels = picture.data.clone().unwrap_or_default();
        let sizes = add_smaller(&mut pixels, size);
        let corners = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        let places = corners.map(|corner| upright((corner * size.as_vec2() - origin).extend(0.0)));
        Self {
            places: places.map(|at| at.to_array()).into(),
            uvs: corners.map(|at| at.to_array()).into(),
            shares: vec![[0.0, sizes as f32 - 1.0]; 4],
            grain: corners
                .map(|uv| Finish::Ground.at(uv * size.as_vec2(), 0.))
                .into(),
            indices: vec![0, 2, 1, 0, 3, 2],
            size,
            pixels,
            sizes,
            ..default()
        }
    }
}

impl Shell {
    /// Thin sprays of needles grow out of the trunk. Each has two sides. All the
    /// branches share a few drawings, packed below the bark in the same picture.
    pub fn with_sprays(
        mut self,
        pictures: &[Vec<u8>],
        cell: UVec2,
        sprays: impl IntoIterator<Item = (usize, [Vec3; 4])>,
        height: f32,
    ) -> Self {
        let start = self.size.y.next_multiple_of(16);
        let width = self.size.x.max(cell.x * 2).next_multiple_of(16);
        let columns = width / cell.x;
        let size = UVec2::new(
            width,
            start + cell.y * (pictures.len() as u32).div_ceil(columns),
        );
        let mut pixels = vec![0; (size.element_product() * 4) as usize];
        let stride = width as usize * 4;
        for (row, old) in self
            .pixels
            .chunks_exact(self.size.x as usize * 4)
            .enumerate()
        {
            pixels[row * stride..][..old.len()].copy_from_slice(old);
        }
        let offset = |index: usize| {
            let n = index as u32;
            UVec2::new((n % columns) * cell.x, start + (n / columns) * cell.y)
        };
        for (index, picture) in pictures.iter().enumerate() {
            let at = offset(index);
            for (row, strip) in picture.chunks_exact(cell.x as usize * 4).enumerate() {
                let from = (row + at.y as usize) * stride + at.x as usize * 4;
                pixels[from..][..strip.len()].copy_from_slice(strip);
            }
        }
        for uv in &mut self.uvs {
            *uv = (Vec2::from(*uv) * self.size.as_vec2() / size.as_vec2()).into();
        }
        self.size = size;
        self.sizes = add_smaller(&mut pixels, size);
        self.pixels = pixels;
        self.solid = Some((self.places.len(), self.indices.len()));
        for (index, corners) in sprays {
            let first = self.places.len() as u32;
            for (at, uv) in corners
                .into_iter()
                .zip([Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])
            {
                let p = uv * cell.as_vec2();
                self.places.push(upright(at).into());
                self.uvs
                    .push(((offset(index).as_vec2() + p) / size.as_vec2()).into());
                self.shares.push([at.z / height, self.sizes as f32 - 1.0]);
                self.grain.push(Finish::Spray.at(p / 5.0, 0.0));
            }
            self.indices
                .extend([0, 1, 2, 0, 2, 3, 0, 2, 1, 0, 3, 2].map(|i| first + i));
        }
        self
    }

    /// Cloth that one sees from both sides: the left half of the picture is its outside, and the right half its
    /// inside. `at` says where each corner of its weave is, and how far down.
    pub fn cloth(
        picture: &Image,
        columns: usize,
        rows: usize,
        at: impl Fn(usize, usize) -> (Vec3, f32),
    ) -> Self {
        let size = picture.size();
        let mut pixels = picture.data.clone().unwrap_or_default();
        let sizes = add_smaller(&mut pixels, size);
        let mut shell = Self {
            size,
            pixels,
            sizes,
            ..default()
        };
        for inside in [0.0, 0.5] {
            let first = shell.places.len() as u32;
            for (row, column) in (0..=rows).flat_map(|row| (0..=columns).map(move |it| (row, it))) {
                let (place, down) = at(column, row);
                // A corner right on the edge would show the first texel of what lies beside it.
                let across = (column as f32 / columns as f32).clamp(0.002, 0.998);
                shell.places.push(place.to_array());
                shell.uvs.push([inside + across / 2.0, down.min(0.998)]);
                shell.shares.push([1.0 - down, sizes as f32 - 1.0]);
                shell
                    .grain
                    .push(Finish::Cloth.at(Vec2::new(across, down) * 32., 0.));
            }
            let wide = columns as u32 + 1;
            for (row, column) in
                (0..rows as u32).flat_map(|row| (0..columns as u32).map(move |it| (row, it)))
            {
                let corner = first + row * wide + column;
                let [a, b, c, d] = [corner, corner + 1, corner + wide, corner + wide + 1];
                shell.indices.extend(match inside == 0.0 {
                    true => [a, c, b, b, c, d],
                    false => [a, b, c, b, d, c],
                });
            }
        }
        shell
    }
}

/// Adds the smaller pictures behind the first one, and says how many there are then. Snow in the distance
/// would flicker without them.
pub(super) fn add_smaller(pixels: &mut Vec<u8>, size: UVec2) -> u32 {
    const MOST: u32 = 6;
    let (mut before, mut size, mut sizes) = (0, size, 1);
    while sizes < MOST && size.min_element() > 1 {
        let half = size / 2;
        let end = pixels.len();
        for (y, x) in (0..half.y).flat_map(|y| (0..half.x).map(move |x| (y, x))) {
            let mut sum = [0; 4];
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let from = before + ((y * 2 + dy) * size.x + x * 2 + dx) as usize * 4;
                for (sum, part) in sum.iter_mut().zip(&pixels[from..from + 4]) {
                    *sum += u32::from(*part);
                }
            }
            pixels.extend(sum.map(|sum| (sum / 4) as u8));
        }
        (before, size, sizes) = (end, half, sizes + 1);
    }
    sizes
}

struct Side {
    solid: usize,
    corners: Vec<Vec3>,
    normal: Vec3,
}

/// The two axes along which a side is painted, by the one it mostly faces.
fn across(normal: Vec3) -> [usize; 3] {
    match main_axis(normal) {
        0 => [1, 2, 0],
        1 => [0, 2, 1],
        _ => [0, 1, 2],
    }
}

/// The part of the picture that belongs to a side, in texels.
#[derive(Clone, Copy)]
struct Patch {
    /// Of its first texel, in texels of model space.
    from: Vec2,
    size: UVec2,
    at: UVec2,
}

impl Model {
    pub fn shell(&self) -> Shell {
        self.seen_up_close(false, !self.is_body)
    }

    /// Seen from below. The origin of a rail or a hanging load is up in the air.
    pub fn suspended(&self) -> Shell {
        self.seen_up_close(false, false)
    }

    /// The hands fill a large part of the screen and turn over when loading.
    pub fn in_hand(&self) -> Shell {
        self.seen_up_close(true, false)
    }

    fn seen_up_close(&self, held: bool, on_ground: bool) -> Shell {
        let extents: Vec<Extent> = self.solids.iter().map(|(it, _)| it.extent()).collect();
        let mut sides = Vec::new();
        for (solid, (shape, _)) in self.solids.iter().enumerate() {
            let middle = shape.middle();
            for corners in shape.sides(held) {
                let Some(normal) = facing(&corners, middle) else {
                    continue;
                };
                sides.push(Side {
                    solid,
                    corners,
                    normal,
                });
            }
        }
        sides.retain(|side| !self.is_hidden(side, on_ground, &extents));
        let texel = if held {
            0.4
        } else if self.is_body {
            0.55
        } else {
            1.0
        };
        paint_sides(self, &sides, &extents, texel)
    }

    /// Whether nobody ever sees a side, because it lies on the ground or in something else.
    fn is_hidden(&self, side: &Side, on_ground: bool, extents: &[Extent]) -> bool {
        let highest = side.corners.iter().fold(f32::MIN, |top, at| top.max(at.z));
        if on_ground && side.normal.z < -0.9 && highest < 0.05 {
            return true;
        }
        let others = self.solids.iter().enumerate();
        others
            .filter(|(index, _)| *index != side.solid)
            .filter(|(index, _)| has(extents[*index], side.corners[0] + side.normal * 0.05))
            .filter(|(_, (_, material))| !material.has_holes())
            .any(|(_, (shape, _))| {
                let mut corners = side.corners.iter();
                corners.all(|corner| shape.holds(*corner + side.normal * 0.05))
            })
    }

    /// What can be where one looks from somewhere between two corners.
    fn near(&self, extents: &[Extent], among: &[usize], (low, high): Extent) -> Vec<usize> {
        let mut near = among.to_vec();
        near.retain(|index| {
            let (min, max) = extents[*index];
            (min - SLACK).cmple(high).all() && (max + SLACK).cmpge(low).all()
        });
        near
    }

    /// How much of the light from around is kept from a place by what stands close to it, 0 to 1.
    fn shade_at(&self, place: Vec3, looks: &[Vec3; 5], near: &[Vec<usize>; 5]) -> f32 {
        let taken = looks.iter().zip(near).filter(|(way, near)| {
            let at = place + **way;
            near.iter().any(|index| self.solids[*index].0.holds(at))
        });
        taken.count() as f32 / looks.len() as f32
    }
}

/// Lowest and highest corner.
type Extent = (Vec3, Vec3);

/// So that nothing is missed because of how numbers are rounded.
const SLACK: f32 = 0.01;

fn has((min, max): Extent, at: Vec3) -> bool {
    (min - SLACK).cmple(at).all() && (max + SLACK).cmpge(at).all()
}

/// Where somebody looks from a side to find what keeps the light from it.
fn looks_from(normal: Vec3) -> [Vec3; 5] {
    let side = normal.any_orthonormal_vector();
    let other = normal.cross(side);
    [
        normal * 5.0,
        normal * 2.0 + side * 3.5,
        normal * 2.0 - side * 3.5,
        normal * 2.0 + other * 3.5,
        normal * 2.0 - other * 3.5,
    ]
}

fn paint_sides(model: &Model, sides: &[Side], extents: &[Extent], mut texel: f32) -> Shell {
    if sides.is_empty() {
        return Shell::default();
    }
    let area = |texel: f32| -> f32 {
        sides
            .iter()
            .map(|side| patch_of(side, texel).size.as_vec2().element_product())
            .sum()
    };
    while area(texel) > MOST_TEXELS {
        texel *= 2.0;
    }
    let mut patches: Vec<Patch> = sides.iter().map(|side| patch_of(side, texel)).collect();
    let size = pack(&mut patches);

    let mut shell = Shell {
        size,
        pixels: vec![0; (size.element_product() * 4) as usize],
        sizes: 1,
        ..default()
    };
    let corners = || sides.iter().flat_map(|side| &side.corners);
    let low = corners().fold(f32::MAX, |low, at| low.min(at.z));
    let high = corners().fold(f32::MIN, |high, at| high.max(at.z));
    let round = model.is_body
        || texel < 0.99
        || model
            .solids
            .iter()
            .all(|(_, m)| matches!(m.texture, Texture::Snow));
    for (side, patch) in sides.iter().zip(&patches) {
        paint_side(model, side, extents, patch, texel, &mut shell);
        let first = shell.places.len() as u32;
        let [a, b, c] = across(side.normal);
        // All sides that meet in a corner have to move it alike, or there would be cracks between them.
        let (shape, material) = &model.solids[side.solid];
        let middle = shape.middle();
        // Board joints run across the grain coordinate. The relief follows them around the box.
        let mut along_b = matches!(material.texture, Texture::Planks(axis, _) if axis == a);
        let mut rings = None;
        let mut detail = material.grime * 0.28 + material.rust * 0.72;
        let finish = match (shape, material.finish()) {
            // Fibres run lengthwise on a log. The saw exposes growth rings on both ends.
            (Shape::Cylinder { axis, radius, .. }, Finish::Bark) => {
                along_b = *axis == b;
                if *axis == c {
                    // The split runs in a different direction on each log.
                    rings = Some(Vec2::from_angle(middle.dot(Vec3::new(0.39, 0.67, 1.77))));
                    detail = *radius;
                    Finish::EndGrain
                } else {
                    Finish::Bark
                }
            }
            (_, Finish::Brick) if b != 2 => Finish::Stone,
            (_, finish) => finish,
        };
        let lifted = APART * (side.solid as f32 + 1.0).sqrt();
        for corner in &side.corners {
            let way = (*corner - middle).map(|part| {
                if part.abs() < 0.01 {
                    0.0
                } else {
                    part.signum()
                }
            });
            shell.places.push(upright(*corner + way * lifted).into());
            if round {
                let rounded = shape
                    .normal_at(corner.lerp(middle, 0.02))
                    .filter(|n| n.dot(side.normal) > 0.61)
                    .unwrap_or(side.normal);
                shell
                    .normals
                    .push(side.normal.lerp(rounded, 0.76).normalize().xzy().into());
            }
            let on_patch = Vec2::new(corner[a], corner[b]) / texel - patch.from;
            let uv = (patch.at.as_vec2() + on_patch) / size.as_vec2();
            shell.uvs.push(uv.into());
            let share = (corner.z - low) / (high - low).max(0.01);
            shell.shares.push([share, 0.0]);
            let mut p = Vec2::new(corner[a], corner[b]);
            if let Some(turn) = rings {
                p = turn.rotate(p - Vec2::new(middle[a], middle[b]));
            }
            shell
                .grain
                .push(finish.at(if along_b { p.yx() } else { p }, detail));
        }
        // Seen from outside, its corners go round against the clock.
        let turns = |index: usize| upright(side.corners[index]);
        let way = (1..side.corners.len() - 1).fold(Vec3::ZERO, |sum, index| {
            sum + (turns(index) - turns(0)).cross(turns(index + 1) - turns(0))
        });
        let is_right_way = way.dot(upright(side.normal)) > 0.0;
        for index in 1..side.corners.len() as u32 - 1 {
            let (second, third) = match is_right_way {
                true => (index, index + 1),
                false => (index + 1, index),
            };
            (shell.indices).extend([first, first + second, first + third]);
        }
    }
    shell
}

fn patch_of(side: &Side, texel: f32) -> Patch {
    let [a, b, _] = across(side.normal);
    let flat = |corner: &Vec3| Vec2::new(corner[a], corner[b]) / texel;
    let low = side.corners.iter().map(flat).fold(Vec2::MAX, Vec2::min);
    let high = side.corners.iter().map(flat).fold(Vec2::MIN, Vec2::max);
    // One more all around, or the paint of the next side would show at the edges.
    let from = (low + 0.001).floor() - 1.0;
    let to = (high - 0.001).ceil() + 1.0;
    Patch {
        from,
        size: (to - from).max(Vec2::splat(3.0)).as_uvec2(),
        at: UVec2::ZERO,
    }
}

/// Lays the patches side by side in rows, the high ones first. Returns the size of the picture.
fn pack(patches: &mut [Patch]) -> UVec2 {
    let area: u32 = patches.iter().map(|it| it.size.element_product()).sum();
    let widest = patches.iter().map(|it| it.size.x).max().unwrap_or(1);
    let width = ((area as f32).sqrt() * 1.1).ceil() as u32;
    let width = width.max(widest).next_multiple_of(4);
    let mut order: Vec<usize> = (0..patches.len()).collect();
    order.sort_by_key(|index| std::cmp::Reverse(patches[*index].size.y));
    let (mut at, mut row) = (UVec2::ZERO, 0);
    for index in order {
        let size = patches[index].size;
        if at.x + size.x > width {
            at = UVec2::new(0, at.y + row);
            row = 0;
        }
        patches[index].at = at;
        at.x += size.x;
        row = row.max(size.y);
    }
    UVec2::new(width, at.y + row)
}

fn paint_side(
    model: &Model,
    side: &Side,
    extents: &[Extent],
    patch: &Patch,
    texel: f32,
    shell: &mut Shell,
) {
    let (shape, material) = &model.solids[side.solid];
    let [a, b, c] = across(side.normal);
    let reach = side.normal.dot(side.corners[0]);
    let low = side.corners.iter().fold(Vec3::MAX, |low, at| low.min(*at));
    let high = side
        .corners
        .iter()
        .fold(Vec3::MIN, |high, at| high.max(*at));
    let looks = looks_from(side.normal);
    let mut others: Vec<usize> = (0..model.solids.len()).collect();
    others.retain(|index| *index != side.solid);
    let near = looks.map(|way| model.near(extents, &others, (low + way, high + way)));
    let marks: Vec<&Mark> = (model.marks.iter())
        .filter(|mark| mark.on.contains(&side.solid) && mark.touches(low, high, side.normal))
        .collect();
    let (bottom, _) = shape.extent();
    let is_block = matches!(shape, Shape::Cuboid { .. });
    let lit = seen_from_everywhere(side.normal);
    let place_at = |cell: UVec2| {
        let flat = (patch.from + cell.as_vec2() + 0.5) * texel;
        let mut place = Vec3::ZERO;
        (place[a], place[b]) = (flat.x, flat.y);
        place[c] = (reach - side.normal.dot(place)) / side.normal[c];
        place
    };
    for row in 0..patch.size.y {
        // The places of a row lie between its two ends.
        let ends =
            [0, patch.size.x - 1].map(|column| place_at(UVec2::new(column, row)).clamp(low, high));
        let (from, to) = (ends[0].min(ends[1]), ends[0].max(ends[1]));
        let near: [Vec<usize>; 5] = std::array::from_fn(|look| {
            let way = looks[look];
            model.near(extents, &near[look], (from + way, to + way))
        });
        for column in 0..patch.size.x {
            let cell = UVec2::new(column, row);
            let place = place_at(cell);
            let texels = (patch.at.y + row) * shell.size.x + patch.at.x + column;
            let from = texels as usize * 4;
            if material.is_open(place, side.normal)
                || material.is_torn(place, bottom.z, side.normal)
            {
                continue;
            }
            // The upper edges of a block are worn, and one of the upright ones.
            let to_edge = |axis: usize| (place[axis] - low[axis]).min(high[axis] - place[axis]);
            let is_rim = is_block
                && match c {
                    2 => side.normal.z > 0.9 && to_edge(0).min(to_edge(1)) < texel,
                    1 => high[a] - place[a] < texel,
                    _ => false,
                };
            let shade = model.shade_at(place.clamp(low, high), &looks, &near);
            let spot = match model.is_body {
                false => Spot::lit_from_the_corner(place, lit),
                true => Spot {
                    point: place,
                    normal: shape.normal_at(place).unwrap_or(side.normal),
                    axis: c,
                    light: 0.0,
                }
                .lit_from_above(),
            };
            let over = marks.iter().rev().find_map(|mark| mark.at(place));
            // In first person the worn metal comes from the relief, at the scale
            // of a flake of paint. A second coat at sprite scale swamps the grain.
            let mut material = over.unwrap_or(*material);
            material.rust = 0.;
            material.grime *= 0.64;
            let color = paint(&material, &spot, is_rim, shade);
            let [_, red, green, blue] = color.to_be_bytes();
            let glow = matches!(material.texture, Texture::Glowing);
            let solid = if glow { GLOWS } else { 255 };
            shell.pixels[from..from + 4].copy_from_slice(&[red, green, blue, solid]);
        }
    }
}

/// The flat pictures only show three sides of anything, so the paint leaves all others black. Here they
/// are nearly as light as the ones across from them.
fn seen_from_everywhere(normal: Vec3) -> Vec3 {
    let turned = |part: f32, share: f32| if part < 0.0 { -part * share } else { part };
    Vec3::new(
        turned(normal.x, 0.7),
        turned(normal.y, 0.82),
        normal.z.max(-0.12),
    )
}

impl Spot {
    /// For somebody who turns, or the light would turn with them. What is upright is in the middle of its ramp.
    fn lit_from_above(self) -> Self {
        let light = 1.6 + self.normal.z * 1.35;
        Self { light, ..self }
    }
}

impl Mark {
    /// Whether it may lie on a side between these corners.
    fn touches(&self, low: Vec3, high: Vec3, normal: Vec3) -> bool {
        match &self.area {
            Area::Patch { center, radii, .. } => {
                let reach = *radii * 1.3;
                (center - reach).cmple(high).all() && (center + reach).cmpge(low).all()
            }
            Area::Drawing { way, .. } => normal.dot(*way) > 0.3,
        }
    }

    /// What is there instead of the paint below.
    fn at(&self, place: Vec3) -> Option<Material> {
        match &self.area {
            Area::Patch {
                center,
                radii,
                material,
            } => {
                let away = (place - center) / radii;
                // The noise below is never negative, and it is the slow part.
                if away.length_squared() > 2.5 {
                    return None;
                }
                let flat = place.x * 0.8 + place.y;
                let frays = smooth_noise(flat / 1.6 + 9.0, place.z / 2.6) * 0.7
                    + smooth_noise(flat / 0.9, place.z / 1.1 + 4.0) * 0.4;
                (away.length() + frays - 0.55 < 1.0).then_some(*material)
            }
            Area::Drawing {
                way,
                corner,
                rows,
                inks,
            } => {
                // To the right of whoever looks at it.
                let right = match main_axis(*way) {
                    0 => -place.y * way.x.signum(),
                    1 => place.x * way.y.signum(),
                    _ => -place.y,
                };
                let up = if way.z > 0.9 { place.x } else { place.z };
                let at = Vec2::new(right - corner.x, corner.y - up).floor();
                let row = rows.lines().nth(usize::try_from(at.y as i32).ok()?)?;
                inks(row.chars().nth(usize::try_from(at.x as i32).ok()?)?)
            }
        }
    }
}

impl Material {
    /// Whether one may see what is behind it.
    fn has_holes(&self) -> bool {
        matches!(self.texture, Texture::Pane(_)) || self.torn > 0.0
    }

    /// Whether this place is a gap between two rags at the lower edge of something around a body.
    fn is_torn(&self, place: Vec3, bottom: f32, normal: Vec3) -> bool {
        if self.torn == 0.0 {
            return false;
        }
        let strip = place.y.atan2(place.x) * 2.6 + 0.3 + self.stains_from;
        let teeth = (strip.rem_euclid(1.0) - 0.5).abs() * 2.0;
        let long = 0.35 + 0.65 * (strip.floor() * 2.4 + self.stains_from).sin().abs();
        let gap = self.torn * (1.0 - long + teeth.powf(1.4) * long);
        normal.z < -0.9 || place.z < bottom + gap
    }

    /// Whether one sees through a place of it. The flat pictures have stripes across the screen there.
    fn is_open(&self, place: Vec3, normal: Vec3) -> bool {
        let Texture::Pane(every) = self.texture else {
            return false;
        };
        let [a, b, _] = across(normal);
        let along = (place[a] + place[b]).floor() as i32;
        !matches!(along.rem_euclid(every * 4), 0..3 | 5)
    }
}

/// Which way a side faces. Everything here is convex, so that is away from the middle. Nothing for a side
/// that has no area.
fn facing(corners: &[Vec3], middle: Vec3) -> Option<Vec3> {
    let first = *corners.first()?;
    let area = (1..corners.len().max(2) - 1).fold(Vec3::ZERO, |sum, index| {
        sum + (corners[index] - first).cross(corners[index + 1] - first)
    });
    let normal = area.try_normalize().filter(|_| area.length() > 1e-3)?;
    Some(normal * (first - middle).dot(normal).signum())
}

impl Shape {
    fn middle(&self) -> Vec3 {
        match self {
            Shape::Cuboid { min, max, cuts } if !cuts.is_empty() => {
                let sides = carve(*min, *max, cuts);
                let corners: Vec<Vec3> = sides.into_iter().flatten().collect();
                corners.iter().sum::<Vec3>() / corners.len().max(1) as f32
            }
            _ => {
                let (min, max) = self.extent();
                (min + max) / 2.0
            }
        }
    }

    /// Which way it faces there, if it is round.
    fn normal_at(&self, at: Vec3) -> Option<Vec3> {
        let normal = match *self {
            Shape::Cuboid { .. } => return None,
            Shape::Ellipsoid { center, radii } => (at - center) / (radii * radii),
            Shape::Cylinder {
                base,
                axis,
                radius,
                length,
            } => {
                let mut from = at - base;
                let along = std::mem::take(&mut from[axis]);
                if !(0.05..length - 0.05).contains(&along) || from.length() < radius * 0.6 {
                    return None;
                }
                from
            }
            Shape::Capsule { from, to, .. } => at - nearest_on(from, to, at),
            Shape::Turned { base, ref rings } => {
                let from = at - base;
                let (below, above) = ring_pair(rings, from.z)?;
                let [low, high] = [below, above].map(|ring| (ring.x + ring.y) / 2.0);
                let slope = (low - high) / (above.z - below.z).max(0.1);
                let around = Vec2::new(from.x / below.x.max(0.5), from.y / below.y.max(0.5));
                around.normalize_or(Vec2::X).extend(slope)
            }
        };
        normal.try_normalize()
    }

    /// Whether a place lies in it.
    fn holds(&self, at: Vec3) -> bool {
        match *self {
            Shape::Cuboid { min, max, ref cuts } => {
                at.cmpge(min).all()
                    && at.cmple(max).all()
                    && cuts.iter().all(|cut| cut.normal.dot(at) <= cut.reach)
            }
            Shape::Ellipsoid { center, radii } => ((at - center) / radii).length_squared() < 1.0,
            Shape::Cylinder {
                base,
                axis,
                radius,
                length,
            } => {
                let mut from = at - base;
                let along = std::mem::take(&mut from[axis]);
                (0.0..length).contains(&along) && from.length_squared() < radius * radius
            }
            Shape::Capsule { from, to, radius } => {
                at.distance_squared(nearest_on(from, to, at)) < radius * radius
            }
            Shape::Turned { base, ref rings } => {
                let from = at - base;
                ring_pair(rings, from.z).is_some_and(|(below, above)| {
                    let share = (from.z - below.z) / (above.z - below.z).max(1e-4);
                    let ring = below.lerp(above, share).truncate().max(Vec2::splat(1e-3));
                    (from.truncate() / ring).length_squared() < 1.0
                })
            }
        }
    }

    /// Its sides, each with its corners in order.
    fn sides(&self, held: bool) -> Vec<Vec<Vec3>> {
        // A scope a few inches from the eye takes up more space than a smokestack at the station.
        let around = |radius| corners_around(if held { radius * 5.0 } else { radius });
        match *self {
            Shape::Cuboid { min, max, ref cuts } => carve(min, max, cuts),
            Shape::Ellipsoid { center, radii } => {
                let count = if radii.max_element() < 3.0 { 4 } else { 6 };
                // Its flat sides would lie inside it otherwise.
                let grown = radii * 1.03;
                let rings: Vec<Vec3> = (0..=count)
                    .map(|ring| {
                        let turn = std::f32::consts::PI * ring as f32 / count as f32;
                        grown * Vec3::new(turn.sin(), turn.sin(), -turn.cos())
                    })
                    .collect();
                let around = around(radii.truncate().max_element());
                turn(center, UPRIGHT, &rings, around)
            }
            Shape::Cylinder {
                base,
                axis,
                radius,
                length,
            } => {
                let mut along = Vec3::ZERO;
                along[axis] = 1.0;
                let mut side = Vec3::ZERO;
                side[(axis + 1) % 3] = 1.0;
                let around = around(radius);
                let grown = radius * grows(around);
                let rings = [ring(grown, 0.0), ring(grown, length)];
                turn(base, [side, along.cross(side), along], &rings, around)
            }
            Shape::Capsule { from, to, radius } => {
                let bone = to - from;
                let along = bone.try_normalize().unwrap_or(Vec3::Z);
                let side = along.any_orthonormal_vector();
                let around = around(radius);
                let (length, grown) = (bone.length(), radius * grows(around));
                // Of a thin one nobody sees the round ends.
                let rings: &[Vec3] = match radius < if held { 0.9 } else { 1.4 } {
                    true => &[
                        ring(grown, -radius * 0.7),
                        ring(grown, length + radius * 0.7),
                    ],
                    false => &[
                        ring(0.0, -radius),
                        ring(grown * 0.72, -radius * 0.72),
                        ring(grown, 0.0),
                        ring(grown, length),
                        ring(grown * 0.72, length + radius * 0.72),
                        ring(0.0, length + radius),
                    ],
                };
                turn(from, [side, along.cross(side), along], rings, around)
            }
            Shape::Turned { base, ref rings } => {
                let widest = rings
                    .iter()
                    .fold(0.0f32, |most, ring| most.max(ring.x).max(ring.y));
                let around = around(widest);
                let grown = grows(around);
                let rings: Vec<Vec3> = (rings.iter())
                    .map(|ring| Vec3::new(ring.x * grown, ring.y * grown, ring.z))
                    .collect();
                turn(base, UPRIGHT, &rings, around)
            }
        }
    }
}

/// The place on a line between two others that lies closest to one.
fn nearest_on(from: Vec3, to: Vec3, at: Vec3) -> Vec3 {
    let bone = to - from;
    let share = (at - from).dot(bone) / bone.length_squared().max(1e-4);
    from + bone * share.clamp(0.0, 1.0)
}

/// The rings below and above a height.
fn ring_pair(rings: &[Vec3], height: f32) -> Option<(Vec3, Vec3)> {
    let pair = |pair: &&[Vec3; 2]| (pair[0].z..=pair[1].z).contains(&height);
    rings
        .array_windows::<2>()
        .find(pair)
        .map(|pair| (pair[0], pair[1]))
}

/// Few enough that one sees the corners.
fn corners_around(radius: f32) -> usize {
    match radius {
        ..1.4 => 4,
        1.4..3.0 => 6,
        3.0..10.0 => 8,
        10.0..20.0 => 10,
        20.0..40.0 => 14,
        _ => 18,
    }
}

/// A shape with corners has to be a little larger to look as thick as the round one.
fn grows(around: usize) -> f32 {
    let half = std::f32::consts::PI / around as f32;
    0.5 + 0.5 / half.cos()
}

const UPRIGHT: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// A round one, so far along the axis.
const fn ring(radius: f32, along: f32) -> Vec3 {
    Vec3::new(radius, radius, along)
}

/// The sides between rings around the last of three axes, and a lid on each end. Each ring says how far it goes
/// along the other two, and where on the axis it is.
fn turn(base: Vec3, axes: [Vec3; 3], rings: &[Vec3], around: usize) -> Vec<Vec<Vec3>> {
    let [side, other, along] = axes;
    let corner = |ring: Vec3, index: usize| {
        let turn = std::f32::consts::TAU * (index as f32 + 0.5) / around as f32;
        base + side * ring.x * turn.cos() + other * ring.y * turn.sin() + along * ring.z
    };
    let is_open = |ring: Vec3| ring.x > 1e-4;
    let mut sides = Vec::new();
    for &[from, to] in rings.array_windows::<2>() {
        for index in 0..around {
            let mut corners = vec![corner(from, index)];
            if is_open(from) {
                corners.push(corner(from, index + 1));
            }
            if is_open(to) {
                corners.push(corner(to, index + 1));
            }
            corners.push(corner(to, index));
            sides.push(corners);
        }
    }
    for end in [rings[0], rings[rings.len() - 1]] {
        if is_open(end) {
            sides.push((0..around).map(|index| corner(end, index)).collect());
        }
    }
    sides
}

/// The sides of a block after everything beyond the cuts is gone.
fn carve(min: Vec3, max: Vec3, cuts: &[Cut]) -> Vec<Vec<Vec3>> {
    let mut sides = Vec::new();
    for axis in 0..3 {
        let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
        for end in [min, max] {
            let corner = |u: f32, v: f32| {
                let mut at = end;
                (at[a], at[b]) = (u, v);
                at
            };
            sides.push(vec![
                corner(min[a], min[b]),
                corner(max[a], min[b]),
                corner(max[a], max[b]),
                corner(min[a], max[b]),
            ]);
        }
    }
    for cut in cuts {
        let above = |at: Vec3| cut.normal.dot(at) - cut.reach;
        let mut rim: Vec<Vec3> = Vec::new();
        for corners in &mut sides {
            let mut kept = Vec::new();
            for index in 0..corners.len() {
                let (from, to) = (corners[index], corners[(index + 1) % corners.len()]);
                let (here, there) = (above(from), above(to));
                if here <= 1e-4 {
                    kept.push(from);
                }
                if here.abs() <= 1e-4 {
                    rim.push(from);
                } else if (here < 0.0) != (there < 0.0) && there.abs() > 1e-4 {
                    let at = from.lerp(to, here / (here - there));
                    kept.push(at);
                    rim.push(at);
                }
            }
            *corners = kept;
        }
        sides.retain(|corners| corners.len() > 2);
        sides.extend(lid(rim, cut.normal));
    }
    sides
}

/// Closes the hole that a cut leaves, from the corners around it in any order.
fn lid(mut rim: Vec<Vec3>, normal: Vec3) -> Option<Vec<Vec3>> {
    let middle = rim.iter().sum::<Vec3>() / rim.len().max(1) as f32;
    let side = normal.try_normalize()?.any_orthonormal_vector();
    let other = normal.normalize().cross(side);
    let turn = |at: &Vec3| (*at - middle).dot(other).atan2((*at - middle).dot(side));
    rim.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
    rim.dedup_by(|a, b| a.distance_squared(*b) < 1e-4);
    if rim.len() > 1 && rim[0].distance_squared(rim[rim.len() - 1]) < 1e-4 {
        rim.pop();
    }
    (rim.len() > 2).then_some(rim)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::{
        palette::{IRON, WOOD},
        raster::{cut, plain, textured},
    };

    /// Six times the volume that the triangles close in. It is only right if all of them face outwards and
    /// none is missing.
    fn volume(shell: &Shell) -> f32 {
        let at = |index: u32| Vec3::from(shell.places[index as usize]);
        let (triangles, _) = shell.indices.as_chunks::<3>();
        let sum: f32 = triangles
            .iter()
            .map(|[a, b, c]| at(*a).dot(at(*b).cross(at(*c))))
            .sum();
        sum / 6.0
    }

    #[test]
    fn every_solid_is_closed_and_faces_outwards() {
        let wood = plain(WOOD);
        // Off the ground, because a side that lies on it is left out.
        let slope = cut([1.0, 0.0, 1.0], [16.0, 0.0, 24.0]);
        let solids = [
            (
                Model::new().cuboid([0.0, 0.0, 8.0], [16.0, 32.0, 24.0], wood),
                2.0,
            ),
            // The same without its upper edge.
            (
                Model::new().carved([0.0, 0.0, 8.0], [16.0, 32.0, 24.0], &[slope], wood),
                2.0,
            ),
            (
                Model::new().carved(
                    [0.0, 0.0, 8.0],
                    [16.0, 32.0, 24.0],
                    &[cut([1.0, 0.0, 1.0], [16.0, 0.0, 8.0])],
                    wood,
                ),
                1.0,
            ),
            (
                Model::new().cylinder([0.0, 0.0, 8.0], 2, 16.0, 16.0, wood),
                3.1,
            ),
            (
                Model::new().cylinder([0.0, 0.0, 40.0], 0, 16.0, 16.0, wood),
                3.1,
            ),
            (
                Model::new().ellipsoid([0.0, 0.0, 40.0], [16.0; 3], wood),
                4.1,
            ),
            (
                Model::new().capsule([0.0, 0.0, 40.0], [30.0, 9.0, 60.0], 16.0, wood),
                11.0,
            ),
        ];
        for (index, (model, wanted)) in solids.iter().enumerate() {
            let found = volume(&model.shell());
            let is_close = (found / wanted - 1.0).abs() < 0.12;
            assert!(is_close, "solid {index} holds {found} and not {wanted}");
        }
    }

    #[test]
    fn every_corner_lies_on_paint() {
        let iron = textured(IRON, Texture::Plates(8.0, 8.0));
        let model = Model::new()
            .cuboid([-7.3, -4.0, 0.0], [7.0, 5.5, 9.2], iron)
            .capsule([0.0, 0.0, 9.0], [4.0, 3.0, 30.0], 2.4, iron)
            .ellipsoid([0.0, 0.0, 30.0], [6.0, 4.0, 5.0], iron);
        let shell = model.shell();
        assert_eq!(shell.pixels.len() as u32, shell.size.element_product() * 4);
        for uv in &shell.uvs {
            let texel = (Vec2::from(*uv) * shell.size.as_vec2()).as_uvec2();
            let from = ((texel.y * shell.size.x + texel.x) * 4) as usize;
            assert_eq!(shell.pixels[from + 3], 255, "at {texel}");
        }
    }
}
