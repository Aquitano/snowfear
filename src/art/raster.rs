//! Draws models built from simple solids as isometric pixel sprites.
//! Model space uses pixels: 16 units per tile along x and y, 1 unit per screen pixel along z.

mod footprint;
pub mod grain;
mod shell;

pub use footprint::{COLUMN, Column, Footprint, add_stretch};
pub use shell::{Shell, upright};

use super::palette::{COAL, GLASS, LINEN, RIME, RUST, SNOW, WOOD};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

/// Five colours from shadow to highlight, as 0xRRGGBB. Tones between them are mixed.
pub type Ramp = [u32; 5];

#[derive(Clone, Copy)]
pub enum Texture {
    Plain,
    /// Round timber. At eye level the cut ends show the growth rings.
    Log,
    /// Boards every `n` pixels along the given axis (0 = x, 1 = y, 2 = z), with grain.
    Planks(usize, f32),
    /// Riveted sheets of the given width and height.
    Plates(f32, f32),
    /// Corrugated metal, louvres and bellows with one fold every `n` pixels.
    Folds(f32),
    /// Paint that has come off in flakes and shows the given metal.
    Flaking(Ramp),
    Bricks,
    /// Concrete panels with one window each, of the given width and height.
    Panels(f32, f32),
    /// The hollow side of a bowl that faces +y, with its middle at this height and this radius.
    Bowl(f32, f32),
    /// Glass. One sees only the sky in it, in stripes that lie closer the smaller this is, and what
    /// stands behind it through the rest.
    Pane(i32),
    /// Snow that settles into the ground around it.
    Snow,
    /// Something wound or quilted around a body, with one seam every `n` pixels of height.
    Wound(f32),
    /// Cloth that has frozen stiff, in hard creases.
    Creased,
    /// Dead skin with dark veins under it.
    Veined,
    /// Eaten away in flakes that show something else, up to this share of it.
    Eaten(Ramp, f32),
    /// Strands of hair, fur and rope that hang down.
    Shaggy,
    /// Shade does not depend on the light, for lamps and embers.
    Glowing,
}

#[derive(Clone, Copy)]
pub struct Material {
    pub ramp: Ramp,
    pub texture: Texture,
    grime: f32,
    rust: f32,
    snow: f32,
    stains_from: f32,
    /// From where rime has settled on it. The longer, the more.
    rime: Vec3,
    /// How far up its lower edge is torn.
    torn: f32,
}

pub const fn plain(ramp: Ramp) -> Material {
    textured(ramp, Texture::Plain)
}

pub const fn textured(ramp: Ramp, texture: Texture) -> Material {
    Material {
        ramp,
        texture,
        grime: 0.25,
        rust: 0.0,
        snow: 0.0,
        stains_from: 0.0,
        rime: Vec3::ZERO,
        torn: 0.0,
    }
}

impl Material {
    /// Whether what lies behind shows in this pixel of a picture.
    fn is_clear(&self, column: i32, row: i32) -> bool {
        match self.texture {
            Texture::Pane(every) => !matches!((column + row).rem_euclid(every * 4), 0..3 | 5),
            _ => false,
        }
    }

    pub const fn coloured(self, ramp: Ramp) -> Self {
        Self { ramp, ..self }
    }

    /// Stains, run marks and chipped edges, 0 to 1.
    pub const fn grimy(self, grime: f32) -> Self {
        Self { grime, ..self }
    }

    pub const fn rusty(self, rust: f32) -> Self {
        Self { rust, ..self }
    }

    /// Snow lying on top and ice climbing up from the ground, 0 to 1.
    pub const fn snowed(self, snow: f32) -> Self {
        Self { snow, ..self }
    }

    /// Rime on whatever faces the sky, 0 to 1. Unlike snow it does not care how high above the ground that is, so
    /// it is for whatever moves.
    pub const fn frosted(self, rime: f32) -> Self {
        self.frosted_from([0.0, 0.0, rime])
    }

    /// The same for what does not stand upright.
    pub const fn frosted_from(self, rime: [f32; 3]) -> Self {
        Self {
            rime: Vec3::from_array(rime),
            ..self
        }
    }

    /// Ends in rags of about this length. Only `turned` solids can do that.
    pub const fn torn(self, torn: f32) -> Self {
        Self { torn, ..self }
    }

    /// Takes stains and snow from another place, so that equal pieces in a row do not repeat.
    pub const fn stained_from(self, stains_from: f32) -> Self {
        Self {
            stains_from,
            ..self
        }
    }
}

/// Keeps the side of a solid where `normal · point <= reach`.
#[derive(Clone, Copy)]
pub struct Cut {
    normal: Vec3,
    reach: f32,
}

/// A cut through the given point.
pub const fn cut(normal: [f32; 3], through: [f32; 3]) -> Cut {
    Cut {
        normal: Vec3::from_array(normal),
        reach: normal[0] * through[0] + normal[1] * through[1] + normal[2] * through[2],
    }
}

enum Shape {
    Cuboid {
        min: Vec3,
        max: Vec3,
        cuts: Vec<Cut>,
    },
    Ellipsoid {
        center: Vec3,
        radii: Vec3,
    },
    Cylinder {
        base: Vec3,
        axis: usize,
        radius: f32,
        length: f32,
    },
    Capsule {
        from: Vec3,
        to: Vec3,
        radius: f32,
    },
    /// Goes around the upright line through a place. Each ring is so deep, so wide and so high above it, from
    /// below. Both views interpolate the two radii independently.
    Turned {
        base: Vec3,
        rings: Vec<Vec3>,
    },
}

/// Something that is painted over a model where the flat pictures would not show it.
struct Mark {
    /// Which solids to paint, in the order they were added.
    on: std::ops::Range<usize>,
    area: Area,
}

enum Area {
    /// Whatever is in here is made of something else, up to a ragged edge.
    Patch {
        center: Vec3,
        radii: Vec3,
        material: Material,
    },
    /// A drawing with one letter for each texel, on the sides that face this way.
    Drawing {
        way: Vec3,
        /// Its left edge as seen from there, and its upper one.
        corner: Vec2,
        rows: &'static str,
        inks: fn(char) -> Option<Material>,
    },
}

#[derive(Default)]
pub struct Model {
    solids: Vec<(Shape, Material)>,
    marks: Vec<Mark>,
    is_body: bool,
    outline: bool,
    shadow: Option<(Vec2, Vec2)>,
    roof: Option<(Vec3, Vec3)>,
}

impl Shape {
    fn extent(&self) -> (Vec3, Vec3) {
        match *self {
            Shape::Cuboid { min, max, .. } => (min, max),
            Shape::Ellipsoid { center, radii } => (center - radii, center + radii),
            Shape::Cylinder {
                base,
                axis,
                radius,
                length,
            } => {
                let mut min = base - Vec3::splat(radius);
                let mut max = base + Vec3::splat(radius);
                min[axis] = base[axis];
                max[axis] = base[axis] + length;
                (min, max)
            }
            Shape::Capsule { from, to, radius } => (
                from.min(to) - Vec3::splat(radius),
                from.max(to) + Vec3::splat(radius),
            ),
            Shape::Turned { base, ref rings } => {
                let most = rings.iter().fold(Vec3::MIN, |most, ring| most.max(*ring));
                let least = rings.iter().fold(Vec3::MAX, |least, ring| least.min(*ring));
                (base + Vec3::new(-most.x, -most.y, least.z), base + most)
            }
        }
    }

    fn on_screen(&self) -> Rect {
        let (min, max) = self.extent();
        Rect::new(
            min.x - max.y,
            (min.x + min.y) / 2.0 - max.z,
            max.x - min.y,
            (max.x + max.y) / 2.0 - min.z,
        )
    }
}

struct Hit {
    along: f32,
    normal: Vec3,
}

impl Model {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a dark one pixel outline, for things the player should pick out at a glance.
    pub fn outlined(mut self) -> Self {
        self.outline = true;
        self
    }

    /// Somebody who turns and moves. The light is the same from all sides then, and what is round is painted
    /// round, however few sides it has.
    pub fn body() -> Self {
        Self {
            is_body: true,
            ..Self::default()
        }
    }

    /// Paints over everything so far with something else, in a ball with a ragged edge.
    pub fn patched(mut self, center: [f32; 3], radii: [f32; 3], material: Material) -> Self {
        let area = Area::Patch {
            center: center.into(),
            radii: radii.into(),
            material,
        };
        self.marks.push(Mark {
            on: 0..self.solids.len(),
            area,
        });
        self
    }

    /// Lays a drawing on everything so far, as seen from `way`. `middle` and `top` are where its middle and its
    /// upper edge are, and a letter without an ink leaves what is there.
    pub fn drawn(
        mut self,
        way: [f32; 3],
        (middle, top): (f32, f32),
        rows: &'static str,
        inks: fn(char) -> Option<Material>,
    ) -> Self {
        let wide = rows.lines().map(str::len).max().unwrap_or(0) as f32;
        let area = Area::Drawing {
            way: way.into(),
            corner: Vec2::new(middle - wide / 2.0, top),
            rows,
            inks,
        };
        self.marks.push(Mark {
            on: 0..self.solids.len(),
            area,
        });
        self
    }

    /// Like `drawn`, but only on the last piece. A picture on one wall
    /// must not show through on every wall facing the same way.
    pub fn printed(
        self,
        way: [f32; 3],
        at: (f32, f32),
        rows: &'static str,
        inks: fn(char) -> Option<Material>,
    ) -> Self {
        let mut model = self.drawn(way, at, rows, inks);
        let mark = model.marks.last_mut().unwrap();
        mark.on.start = mark.on.end.saturating_sub(1);
        model
    }

    pub fn shadow(mut self, center: [f32; 2], radii: [f32; 2]) -> Self {
        self.shadow = Some((center.into(), radii.into()));
        self
    }

    /// A roof that is cut away in the picture. It still keeps the sky out and casts a shadow.
    pub fn roofed(mut self, min: [f32; 3], max: [f32; 3]) -> Self {
        self.roof = Some((min.into(), max.into()));
        self
    }

    pub fn cuboid(self, min: [f32; 3], max: [f32; 3], material: Material) -> Self {
        self.carved(min, max, &[], material)
    }

    pub fn carved(
        mut self,
        min: [f32; 3],
        max: [f32; 3],
        cuts: &[Cut],
        material: Material,
    ) -> Self {
        let shape = Shape::Cuboid {
            min: min.into(),
            max: max.into(),
            cuts: cuts.to_vec(),
        };
        self.solids.push((shape, material));
        self
    }

    pub fn ellipsoid(
        mut self,
        center: impl Into<Vec3>,
        radii: [f32; 3],
        material: Material,
    ) -> Self {
        let shape = Shape::Ellipsoid {
            center: center.into(),
            radii: radii.into(),
        };
        self.solids.push((shape, material));
        self
    }

    pub fn cylinder(
        mut self,
        base: [f32; 3],
        axis: usize,
        radius: f32,
        length: f32,
        material: Material,
    ) -> Self {
        let shape = Shape::Cylinder {
            base: base.into(),
            axis,
            radius,
            length,
        };
        self.solids.push((shape, material));
        self
    }

    pub fn capsule(
        mut self,
        from: impl Into<Vec3>,
        to: impl Into<Vec3>,
        radius: f32,
        material: Material,
    ) -> Self {
        let shape = Shape::Capsule {
            from: from.into(),
            to: to.into(),
            radius,
        };
        self.solids.push((shape, material));
        self
    }

    /// Something round that stands upright, by its rings from below: how deep, how wide and how high.
    pub fn turned(mut self, base: [f32; 3], rings: &[[f32; 3]], material: Material) -> Self {
        let shape = Shape::Turned {
            base: base.into(),
            rings: rings.iter().copied().map(Vec3::from).collect(),
        };
        self.solids.push((shape, material));
        self
    }

    /// The same in other colours. Whatever glows keeps its own.
    pub fn recoloured(mut self, change: impl Fn(Ramp) -> Ramp) -> Self {
        let patches = self
            .marks
            .iter_mut()
            .filter_map(|mark| match &mut mark.area {
                Area::Patch { material, .. } => Some(material),
                Area::Drawing { .. } => None,
            });
        let solids = self.solids.iter_mut().map(|(_, material)| material);
        for material in solids.chain(patches) {
            if !matches!(material.texture, Texture::Glowing) {
                material.ramp = change(material.ramp);
            }
        }
        self
    }

    /// Half a turn around the place where it stands.
    pub fn turned_around(mut self) -> Self {
        let turn = Vec3::new(-1.0, -1.0, 1.0);
        for (shape, _) in &mut self.solids {
            match shape {
                Shape::Cuboid { min, max, cuts } => {
                    let (a, b) = (*min * turn, *max * turn);
                    (*min, *max) = (a.min(b), a.max(b));
                    cuts.iter_mut().for_each(|cut| cut.normal *= turn);
                }
                Shape::Ellipsoid { center: at, .. } | Shape::Turned { base: at, .. } => {
                    *at *= turn;
                }
                Shape::Cylinder {
                    base, axis, length, ..
                } => {
                    *base *= turn;
                    if *axis < 2 {
                        base[*axis] -= *length;
                    }
                }
                Shape::Capsule { from, to, .. } => (*from, *to) = (*from * turn, *to * turn),
            }
        }
        self
    }

    fn bounds(&self) -> Rect {
        let origin = Rect::from_corners(Vec2::ZERO, Vec2::ZERO);
        let bounds =
            (self.solids.iter()).fold(origin, |bounds, (shape, _)| bounds.union(shape.on_screen()));
        Rect::from_corners(bounds.min.floor() - 2.0, bounds.max.ceil() + 2.0)
    }

    /// Returns the image and the pixel in it that shows model position (0, 0, 0). The alpha of a
    /// pixel is 255 minus its height above the floor, so the light pass knows where it is.
    pub fn draw(&self) -> (Image, Vec2) {
        self.draw_as(|height, [red, green, blue]| [red, green, blue, solid(height)])
    }

    /// The same, with other pixels made out of how high each of them is and its colour.
    pub fn draw_as(&self, pixel: impl Fn(f32, [u8; 3]) -> [u8; 4]) -> (Image, Vec2) {
        let faces = self.faces();
        let size = faces.size;
        let mut pixels = Vec::with_capacity(faces.all.len() * 4);
        for row in 0..size.y {
            for column in 0..size.x {
                let at = IVec2::new(column, row);
                let Some(face) = faces.at(at) else {
                    let beside = [IVec2::Y, IVec2::NEG_Y, IVec2::X, IVec2::NEG_X]
                        .into_iter()
                        .filter(|_| self.outline)
                        .find_map(|step| faces.at(at + step));
                    pixels.extend(match beside {
                        Some(face) => pixel(face.height, [8, 10, 16]),
                        None => [0; 4],
                    });
                    continue;
                };
                let [_, red, green, blue] = face.color.to_be_bytes();
                pixels.extend(pixel(face.height, [red, green, blue]));
            }
        }
        let picture = image(size.x as u32, size.y as u32, pixels);
        (picture, faces.origin.as_vec2())
    }

    /// What each pixel of the picture shows, for a light that wants to know more than its colour.
    pub fn faces(&self) -> Faces {
        let bounds = self.bounds();
        let (width, height) = (bounds.width() as i32, bounds.height() as i32);
        let mut hits: Vec<Option<(usize, Hit)>> = Vec::with_capacity((width * height) as usize);
        let start = |column: i32, row: i32| {
            let at = bounds.min + Vec2::new(column as f32 + 0.5, row as f32 + 0.5);
            Vec3::new(at.y + at.x / 2.0, at.y - at.x / 2.0, 0.0)
        };
        // A window frame or a cable can occupy only a handful of pixels on a large building.
        // Visit its own rectangle, keeping the nearest surface seen at each pixel. A later
        // detail painted flush with a wall wins ties, just as a cutout painted on top would.
        hits.resize_with((width * height) as usize, || None);
        for (index, (shape, material)) in self.solids.iter().enumerate() {
            let area = shape.on_screen().inflate(0.1);
            let from = (area.min - bounds.min).floor().as_ivec2();
            let to = (area.max - bounds.min).ceil().as_ivec2();
            for row in from.y..to.y {
                for column in from.x..to.x {
                    let pixel = bounds.min + Vec2::new(column as f32 + 0.5, row as f32 + 0.5);
                    if !area.contains(pixel) || material.is_clear(column, row) {
                        continue;
                    }
                    let Some(surface) = hit(shape, start(column, row)) else {
                        continue;
                    };
                    let here = &mut hits[(row * width + column) as usize];
                    if here
                        .as_ref()
                        .is_none_or(|(_, old)| surface.along.total_cmp(&old.along).is_ge())
                    {
                        *here = Some((index, surface));
                    }
                }
            }
        }

        let at = |column: i32, row: i32| {
            let inside = (0..width).contains(&column) && (0..height).contains(&row);
            inside
                .then(|| hits[(row * width + column) as usize].as_ref())
                .flatten()
        };
        // Pixels sink into shade where something close by stands in front of them.
        let occlusion = |column: i32, row: i32, along: f32| {
            const AROUND: [(i32, i32); 12] = [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (3, 0),
                (-3, 0),
                (0, 3),
                (0, -3),
                (2, 2),
                (-2, 2),
                (2, -2),
                (-2, -2),
            ];
            AROUND
                .iter()
                .filter_map(|(x, y)| at(column + x, row + y))
                .filter(|(_, other)| (1.5..16.0).contains(&(other.along - along)))
                .count() as f32
                / AROUND.len() as f32
        };
        let mut all = Vec::with_capacity(hits.len());
        for row in 0..height {
            for column in 0..width {
                let Some((index, hit)) = at(column, row) else {
                    all.push(None);
                    continue;
                };
                let (shape, material) = &self.solids[*index];
                let axis = main_axis(hit.normal);
                let meets = |column: i32, row: i32, axis: usize| {
                    at(column, row)
                        .is_some_and(|(other, hit)| other == index && main_axis(hit.normal) == axis)
                };
                let on_rim = matches!(shape, Shape::Cuboid { .. })
                    && ((axis == 2 && !meets(column, row + 1, 2))
                        || (axis == 1 && meets(column + 1, row, 0)));
                let spot = Spot::lit_from_the_corner(start(column, row) + hit.along, hit.normal);
                all.push(Some(Face {
                    color: paint(material, &spot, on_rim, occlusion(column, row, hit.along)),
                    normal: hit.normal,
                    height: hit.along,
                    glows: matches!(material.texture, Texture::Glowing).then_some(material.ramp),
                }));
            }
        }
        Faces {
            origin: (-bounds.min).as_ivec2(),
            size: IVec2::new(width, height),
            all,
        }
    }
}

/// One pixel of a model.
#[derive(Clone, Copy)]
pub struct Face {
    pub color: u32,
    pub normal: Vec3,
    /// Above the floor. Of two on the same pixel the higher one is nearer.
    pub height: f32,
    /// The colours of what shines by itself.
    pub glows: Option<Ramp>,
}

pub struct Faces {
    /// The pixel that shows model position (0, 0, 0).
    pub origin: IVec2,
    pub size: IVec2,
    pub all: Vec<Option<Face>>,
}

impl Faces {
    pub fn at(&self, at: IVec2) -> Option<&Face> {
        let is_inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all();
        let index = is_inside.then(|| (at.y * self.size.x + at.x) as usize)?;
        self.all[index].as_ref()
    }
}

/// The colour of a place on a wall that faces the viewer.
pub fn wall_color(material: &Material, across: f32, up: f32) -> u32 {
    let point = Vec3::new(across, 0.0, up);
    let spot = Spot::lit_from_the_corner(point, Vec3::new(0.0, 0.9, 0.2));
    paint(material, &spot, false, 0.0)
}

/// Everything above this counts as being at this height.
const HIGHEST: u8 = 190;

fn solid(height: f32) -> u8 {
    255 - height.round().clamp(0.0, HIGHEST as f32) as u8
}

pub fn image(width: u32, height: u32, pixels: Vec<u8>) -> Image {
    image_of(width, height, pixels, TextureFormat::Rgba8UnormSrgb)
}

pub fn image_of(width: u32, height: u32, pixels: Vec<u8>, format: TextureFormat) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        format,
        // The pointer and its mark look at the pixels again.
        RenderAssetUsages::default(),
    )
}

/// A picture that is drawn again and again. Only the graphics card keeps it, so nobody has to copy it.
pub fn passing_image(size: UVec2, pixels: Vec<u8>, format: TextureFormat) -> Image {
    Image {
        asset_usage: RenderAssetUsages::RENDER_WORLD,
        ..image_of(size.x, size.y, pixels, format)
    }
}

const SOLID_FROM: u8 = 255 - HIGHEST;

fn alpha_at(image: &Image, at: IVec2) -> Option<u8> {
    let size = image.size().as_ivec2();
    let is_inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(size).all();
    let pixel = is_inside.then(|| (at.y * size.x + at.x) as usize)?;
    image.data.as_ref()?.get(pixel * 4 + 3).copied()
}

/// Whether a pixel of a picture belongs to the thing it shows.
pub fn is_solid(image: &Image, at: IVec2) -> bool {
    alpha_at(image, at).is_some_and(|alpha| alpha >= SOLID_FROM)
}

/// A line around a thing counts as this much higher, or the wall right behind it would hide it.
const NEARER: u8 = 3;

/// A white line, one pixel wide, around what a picture shows.
pub fn outline_of(picture: &Image) -> Image {
    let size = picture.size();
    let mut pixels = Vec::with_capacity((size.x * size.y * 4) as usize);
    for row in 0..size.y as i32 {
        for column in 0..size.x as i32 {
            let at = IVec2::new(column, row);
            let beside = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                .into_iter()
                .filter(|_| !is_solid(picture, at))
                .find(|step| is_solid(picture, at + *step))
                .and_then(|step| alpha_at(picture, at + step));
            pixels.extend(beside.map_or([0; 4], |alpha| [255, 255, 255, alpha - NEARER]));
        }
    }
    image(size.x, size.y, pixels)
}

/// The same thing as a drawing of itself: its edges, and thin lines across what lies between them.
pub fn blueprint_of(picture: &Image) -> Image {
    let size = picture.size();
    let data = picture.data.as_deref().unwrap_or_default();
    let brightness = |at: IVec2| {
        let index = ((at.y * size.x as i32 + at.x) * 4) as usize;
        data[index..index + 3]
            .iter()
            .map(|x| *x as i32)
            .sum::<i32>()
    };
    let mut pixels = Vec::with_capacity((size.x * size.y * 4) as usize);
    for row in 0..size.y as i32 {
        for column in 0..size.x as i32 {
            let at = IVec2::new(column, row);
            let Some(alpha) = alpha_at(picture, at).filter(|_| is_solid(picture, at)) else {
                pixels.extend([0; 4]);
                continue;
            };
            let is_edge = |step: IVec2| {
                let beside = at + step;
                !is_solid(picture, beside) || brightness(at) - brightness(beside) > 90
            };
            let is_line = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                .into_iter()
                .any(is_edge);
            pixels.extend(match (is_line, (row + column / 2) % 4) {
                (true, _) => [255, 255, 255, alpha],
                (_, 0) => [120, 130, 150, alpha],
                _ => [0; 4],
            });
        }
    }
    image(size.x, size.y, pixels)
}

/// From where flat ground is painted.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Seen {
    /// Like everything else in the flat pictures.
    Slanted,
    /// Straight from above, one texel to each pixel of model space, to be laid on the floor.
    FromAbove,
}

impl Seen {
    /// The pixel that shows a place on ground of this depth.
    pub fn pixel_of(self, depth: f32, place: Vec2) -> Vec2 {
        match self {
            Seen::Slanted => Vec2::new(place.x - place.y + depth, place.element_sum() / 2.0),
            Seen::FromAbove => place,
        }
    }
}

/// Paints flat ground. `color` receives model x and y and returns 0xRRGGBB, or None to leave a hole.
/// Returns the image and the pixel that shows (0, 0).
pub fn ground(
    seen: Seen,
    width: f32,
    depth: f32,
    color: impl Fn(f32, f32) -> Option<u32>,
) -> (Image, Vec2) {
    let size = match seen {
        Seen::Slanted => Vec2::new(width + depth, (width + depth) / 2.0),
        Seen::FromAbove => Vec2::new(width, depth),
    };
    let size = size.as_uvec2();
    let mut pixels = Vec::with_capacity((size.element_product() * 4) as usize);
    for row in 0..size.y {
        for column in 0..size.x {
            let at = Vec2::new(column as f32 + 0.5, row as f32 + 0.5);
            let (x, y) = match seen {
                Seen::Slanted => {
                    let across = (at.x - depth) / 2.0;
                    (at.y + across, at.y - across)
                }
                Seen::FromAbove => (at.x, at.y),
            };
            let inside = (0.0..width).contains(&x) && (0.0..depth).contains(&y);
            pixels.extend(match inside.then(|| color(x, y)).flatten() {
                Some(color) => {
                    let [_, red, green, blue] = color.to_be_bytes();
                    [red, green, blue, 255]
                }
                None => [0; 4],
            });
        }
    }
    (
        image(size.x, size.y, pixels),
        seen.pixel_of(depth, Vec2::ZERO),
    )
}

pub fn noise(x: i32, y: i32) -> f32 {
    let mut hash = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    hash = (hash ^ (hash >> 13)).wrapping_mul(1_274_126_177);
    ((hash ^ (hash >> 16)) & 0xffff) as f32 / 65_536.0
}

/// Noise without hard steps, between 0 and 1.
pub fn smooth_noise(x: f32, y: f32) -> f32 {
    blend(x, y, noise)
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Mixes the values at the four grid points around a position.
pub fn blend(x: f32, y: f32, value: impl Fn(i32, i32) -> f32) -> f32 {
    let (column, row) = (x.floor(), y.floor());
    let (right, down) = (ease(x - column), ease(y - row));
    let (column, row) = (column as i32, row as i32);
    let upper = value(column, row).lerp(value(column + 1, row), right);
    let lower = value(column, row + 1).lerp(value(column + 1, row + 1), right);
    upper.lerp(lower, down)
}

/// Scale, place and weight of each layer of the clouds.
const CLOUDS: [(f32, Vec2, f32); 3] = [
    (1.0, Vec2::ZERO, 0.55),
    (2.1, Vec2::new(17.0, 5.0), 0.3),
    (4.3, Vec2::new(41.0, 23.0), 0.15),
];

/// Three layers of smooth noise, between 0 and 1.
pub fn clouds(x: f32, y: f32) -> f32 {
    let layers = CLOUDS.into_iter().map(|(scale, place, weight)| {
        let at = Vec2::new(x, y) * scale + place;
        smooth_noise(at.x, at.y) * weight
    });
    layers.sum()
}

/// The same for each pixel of a picture, row by row, at a quarter of the cost. Nothing may be negative.
pub fn cloud_field(size: UVec2, from: Vec2, step: Vec2) -> Vec<f32> {
    let width = size.x as usize;
    let mut field = vec![0.0; width * size.y as usize];
    for (scale, place, weight) in CLOUDS {
        let along = |index: usize, axis: usize| {
            let at = (index as f32 * step[axis] + from[axis]) * scale + place[axis];
            (at as i32, ease(at.fract()))
        };
        let columns: Vec<_> = (0..width).map(|x| along(x, 0)).collect();
        let across = |row| -> Vec<f32> {
            let mixed = |&(column, right)| noise(column, row).lerp(noise(column + 1, row), right);
            columns.iter().map(mixed).collect()
        };
        // Several rows of pixels lie between the same two rows of the grid.
        let (mut above, mut upper, mut lower) = (-1, vec![], vec![]);
        for (y, line) in field.chunks_mut(width).enumerate() {
            let (row, down) = along(y, 1);
            if row != above {
                (above, upper, lower) = (row, across(row), across(row + 1));
            }
            for ((value, upper), lower) in line.iter_mut().zip(&upper).zip(&lower) {
                *value += upper.lerp(*lower, down) * weight;
            }
        }
    }
    field
}

/// The colour at a level between 0 and 4, in thirds of a step so that few colours are in use.
pub fn tone(ramp: &Ramp, level: f32) -> u32 {
    let level = whole(level.clamp(0.0, 4.0) * 3.0) as f32 / 3.0;
    let index = (level as usize).min(3);
    mix(ramp[index], ramp[index + 1], level - index as f32)
}

pub fn mix(from: u32, to: u32, share: f32) -> u32 {
    let (from, to) = (from.to_be_bytes(), to.to_be_bytes());
    u32::from_be_bytes(std::array::from_fn(|channel| {
        whole((from[channel] as f32).lerp(to[channel] as f32, share))
    }))
}

/// Rounds what is not negative. `round` is a slow call on most computers.
fn whole(value: f32) -> u8 {
    (value + 0.5) as u8
}

/// The digits as 3 by 5 blocks, read from the top left.
pub const DIGITS: [u16; 10] = [
    0b111_101_101_101_111,
    0b010_110_010_010_111,
    0b111_001_111_100_111,
    0b111_001_011_001_111,
    0b101_101_111_001_001,
    0b111_100_111_001_111,
    0b111_100_111_101_111,
    0b111_001_010_010_010,
    0b111_101_111_101_111,
    0b111_101_111_001_111,
];

fn main_axis(normal: Vec3) -> usize {
    normal.abs().max_position()
}

/// A place on a solid.
struct Spot {
    point: Vec3,
    normal: Vec3,
    /// The axis that the side faces on which it lies.
    axis: usize,
    /// How bright it is there, in steps of a ramp.
    light: f32,
}

impl Spot {
    fn lit_from_the_corner(point: Vec3, normal: Vec3) -> Self {
        Self {
            point,
            normal,
            axis: main_axis(normal),
            light: 0.45 + normal.dot(Vec3::new(0.9, 1.6, 2.5)),
        }
    }
}

fn paint(material: &Material, spot: &Spot, on_rim: bool, occlusion: f32) -> u32 {
    let Spot {
        point,
        normal,
        axis,
        light,
    } = *spot;
    let (across, up) = match axis {
        0 => (point.y, point.z),
        1 => (point.x + 57.0, point.z),
        _ => (point.x, point.y),
    };
    if let Texture::Glowing = material.texture {
        return tone(&material.ramp, 2.6 + clouds(across / 4.0, up / 4.0) * 1.8);
    }
    let upright = axis != 2;
    let mut level = light - occlusion * 1.3;
    let mut ramp = &material.ramp;
    let cell = |width: f32, height: f32| {
        let shift = (up / height).floor() * width * 0.5;
        (
            ((across + shift) / width).floor() as i32,
            (up / height).floor() as i32,
        )
    };
    level += match &material.texture {
        Texture::Plain | Texture::Log | Texture::Glowing | Texture::Pane(_) => 0.0,
        Texture::Planks(along, every) => {
            let gap = axis != *along && point[*along].rem_euclid(*every) < 1.0;
            let board = (point[*along] / every).floor();
            let length = if *along == 0 { point.y } else { point.x };
            let grain = smooth_noise(
                length / 9.0 + point.z / 9.0,
                board * 7.3 + point[*along] / 1.5,
            );
            if gap { -1.0 } else { grain * 0.9 - 0.5 }
        }
        Texture::Plates(width, height) => {
            let (column, row) = cell(*width, *height);
            let shift = row as f32 * width * 0.5;
            let from_side = (across + shift).rem_euclid(*width);
            let from_below = up.rem_euclid(*height);
            let rivet = (from_side - 2.5).abs() < 0.6 && from_below.rem_euclid(5.0) < 1.0;
            if from_side < 1.0 || from_below < 1.0 {
                -0.8
            } else if rivet || from_below > height - 1.0 {
                0.5
            } else {
                noise(column * 5 + axis as i32, row) * 0.7 - 0.35
            }
        }
        Texture::Folds(every) => {
            let at = (if upright { across } else { up }).rem_euclid(*every) / every;
            if at < 0.35 { -0.8 } else { 0.3 }
        }
        Texture::Flaking(metal) => {
            if clouds(across / 5.0 + 3.0, up / 3.0) > 0.52 {
                ramp = metal;
            }
            0.0
        }
        Texture::Bricks => {
            let course = (point.z / 4.0).floor();
            let along = (if axis == 0 { point.y } else { point.x }) + course * 4.0;
            let joint = along.rem_euclid(8.0) < 1.0 || point.z.rem_euclid(4.0) < 1.0;
            match (upright, joint) {
                (true, true) => -0.8,
                (true, false) => noise((along / 8.0).floor() as i32, course as i32) - 0.4,
                _ => 0.0,
            }
        }
        Texture::Panels(width, height) => {
            let (column, row) = (
                (across / width).floor() as i32,
                (up / height).floor() as i32,
            );
            let (from_side, from_below) = (across.rem_euclid(*width), up.rem_euclid(*height));
            let (left, right) = (width * 0.25, width * 0.75);
            let (sill, lintel) = (height * 0.32, height * 0.8);
            let in_window = upright
                && (left..right).contains(&from_side)
                && (sill..lintel).contains(&from_below);
            let state = noise(column * 7 + axis as i32, row * 5);
            if in_window {
                let framed = from_side - left < 1.0 || lintel - from_below < 1.0;
                let bar = (from_side - width * 0.5).abs() < 0.5;
                (ramp, level) = match state {
                    ..0.16 => (&WOOD, 0.9 + noise(up as i32 / 3, column) * 0.7),
                    0.16..0.24 => (&LINEN, 0.5 + from_side / width),
                    0.24..0.42 => (&COAL, 0.2),
                    _ => (&GLASS, 0.6 + from_below / height * 1.6),
                };
                if framed || bar { -0.7 } else { 0.0 }
            } else if upright
                && from_below < sill
                && sill - from_below < 1.5
                && (left - 1.0..right + 1.0).contains(&from_side)
            {
                ramp = &SNOW;
                0.2
            } else if from_side < 1.0 || from_below < 1.0 {
                -0.9
            } else {
                state * 0.8 - 0.4
            }
        }
        Texture::Bowl(middle, radius) if axis == 1 => {
            let hollow = Vec3::new(-point.x, 0.0, middle - point.z) / *radius;
            level = 0.1
                + (hollow + Vec3::Y * 0.75)
                    .normalize()
                    .dot(Vec3::new(0.7, 1.2, 2.3));
            let ring = (hollow.length() * 5.0).fract() < 0.07;
            if ring { -0.5 } else { 0.0 }
        }
        Texture::Bowl(..) => 0.0,
        Texture::Snow => {
            let settled = 1.0 - (point.z / 5.0).clamp(0.0, 1.0);
            let ridge = clouds(
                (point.x - point.y) / 26.0,
                (point.x + point.y) / 9.0 + point.z / 5.0,
            );
            level = 1.7 + normal.dot(Vec3::new(-0.3, 0.5, 1.0)) - occlusion;
            level = level.lerp(2.4, settled);
            ridge * 1.2 - 0.6
        }
        Texture::Wound(every) => {
            // Each turn catches the light above, and sinks into the seam below it.
            let sags = smooth_noise(across / 5.0, 7.0) * 1.6;
            let share = ((point.z + sags) / every).rem_euclid(1.0);
            let seam = 1.0 / every;
            match share {
                share if share < seam => -1.3,
                share if share > 1.0 - seam => 0.45,
                share => (share - 0.5) * 0.5,
            }
        }
        Texture::Creased => {
            let way = across / 4.6 + up / 7.0 + 1.3 * smooth_noise(across / 4.5, up / 4.5);
            match way.rem_euclid(1.0) {
                ..0.2 => -0.8,
                0.2..0.42 => 0.5,
                _ => noise(across.floor() as i32, up.floor() as i32) * 0.24 - 0.12,
            }
        }
        Texture::Veined => {
            let vein = across / 2.6 + 1.5 * (up / 2.2).sin() + smooth_noise(across / 2.0, up / 3.0);
            let is_dark = vein.rem_euclid(4.0) < 0.5;
            let blot = smooth_noise(across / 1.7 + 5.0, up / 1.9) * 0.9 - 0.45;
            if is_dark { blot - 0.7 } else { blot }
        }
        Texture::Eaten(by, share) => {
            let flake = smooth_noise(across / 2.4 + 13.0, up / 2.0) * 0.65
                + noise(across.floor() as i32, up.floor() as i32) * 0.35;
            if flake > 1.0 - share {
                ramp = by;
            }
            smooth_noise(across / 1.5, up / 1.5 + 9.0) * 0.8 - 0.4
        }
        Texture::Shaggy => {
            let strand = noise(
                (across / 1.2).floor() as i32,
                (up / 3.0 + across).floor() as i32,
            );
            strand * 1.3 - 0.75
        }
    };

    let across = across + material.stains_from;
    let grime = material.grime;
    level += (clouds(across / 12.0, up / 12.0) - 0.5) * (0.5 + grime * 1.6);
    if upright {
        let run = smooth_noise(across / 1.8, up / 30.0) - 0.5;
        level -= run.max(0.0) * grime * 2.6;
    }
    if on_rim && noise((across + up) as i32, axis as i32) > grime * 0.5 {
        level += 0.7;
    }
    let mut color = tone(ramp, level);

    if material.rust > 0.0 {
        let run = if upright { 16.0 } else { 7.0 };
        let patch = clouds(across / 6.0 + 31.0, up / run + 7.0);
        let share = ((patch - 0.80 + material.rust * 0.34) * 9.0).clamp(0.0, 0.85);
        color = mix(color, tone(&RUST, level + 0.5), (share * 4.0).round() / 4.0);
    }
    if material.snow > 0.0 {
        let cover = clouds(across / 10.0 + 11.0, up / 10.0);
        let share = if normal.z > 0.45 {
            (material.snow * 1.25 - cover) * 7.0
        } else {
            let climb = material.snow * (6.0 + 26.0 * smooth_noise(across / 5.0, 3.0));
            let ice = smooth_noise(across / 1.6 + 9.0, up / 40.0) - 0.98 + material.snow * 0.3;
            ((climb - point.z) / 9.0).max(ice * 4.0).min(0.8)
        };
        let share = (share.clamp(0.0, 1.0) * 4.0).round() / 4.0;
        color = mix(color, tone(&SNOW, level * 0.6 + 1.0 + cover), share);
    }
    if material.rime != Vec3::ZERO {
        let amount = material.rime.length();
        let up_there = normal.dot(material.rime) / amount;
        let grain = noise(across.floor() as i32 + 31, up.floor() as i32);
        let grains = grain * 0.3 + smooth_noise(across / 2.6, up / 2.6 + 3.0) * 1.1 - 0.7;
        let crust = up_there + grains - 1.12 + amount;
        if crust > 0.0 {
            color = tone(&RIME, level * 0.4 + crust * 2.6 + grain - 0.4);
        }
    }
    color
}

/// The view ray through `start` runs along (1, 1, 1). A larger `along` is closer to the viewer.
fn hit(shape: &Shape, start: Vec3) -> Option<Hit> {
    match *shape {
        Shape::Turned { base, ref rings } => turned_hit(rings, start - base),
        Shape::Cuboid { min, max, ref cuts } => {
            let enter = max - start;
            let mut along = enter.min_element();
            let mut leave = (min - start).max_element();
            let mut normal = Vec3::ZERO;
            normal[enter.min_position()] = 1.0;
            for cut in cuts {
                let speed = cut.normal.element_sum();
                let at = (cut.reach - cut.normal.dot(start)) / speed;
                if speed < 0.0 {
                    leave = leave.max(at);
                } else if at < along {
                    along = at;
                    normal = cut.normal.normalize();
                }
            }
            (along > leave).then_some(Hit { along, normal })
        }
        Shape::Ellipsoid { center, radii } => {
            let direction = Vec3::ONE / radii;
            let offset = (start - center) / radii;
            let along = larger_root(
                direction.length_squared(),
                offset.dot(direction),
                offset.length_squared() - 1.0,
            )?;
            let normal = ((start + along - center) / (radii * radii)).normalize();
            Some(Hit { along, normal })
        }
        Shape::Cylinder {
            base,
            axis,
            radius,
            length,
        } => {
            let mut across = Vec3::ONE;
            across[axis] = 0.0;
            let offset = (start - base) * across;
            let cap = base[axis] + length - start[axis];
            if (offset + cap * across).length() <= radius {
                let mut normal = Vec3::ZERO;
                normal[axis] = 1.0;
                return Some(Hit { along: cap, normal });
            }
            let along = larger_root(
                2.0,
                offset.dot(across),
                offset.length_squared() - radius * radius,
            )?;
            let reach = start[axis] + along - base[axis];
            (0.0..=length).contains(&reach).then(|| Hit {
                along,
                normal: ((offset + along * across) / radius).normalize(),
            })
        }
        Shape::Capsule { from, to, radius } => {
            let bone = to - from;
            let offset = start - from;
            let bone_sq = bone.length_squared().max(1e-4);
            let (ray_on_bone, offset_on_bone) =
                (bone.element_sum() / bone_sq, offset.dot(bone) / bone_sq);
            let direction = Vec3::ONE - bone * ray_on_bone;
            let across = offset - bone * offset_on_bone;
            let side = larger_root(
                direction.length_squared(),
                across.dot(direction),
                across.length_squared() - radius * radius,
            )
            .filter(|along| (0.0..=1.0).contains(&(offset_on_bone + along * ray_on_bone)));
            let ends = [from, to].map(|center| {
                let offset = start - center;
                larger_root(
                    3.0,
                    offset.element_sum(),
                    offset.length_squared() - radius * radius,
                )
            });
            let along = [side, ends[0], ends[1]]
                .into_iter()
                .flatten()
                .max_by(f32::total_cmp)?;
            let point = start + along;
            let on_bone = ((point - from).dot(bone) / bone_sq).clamp(0.0, 1.0);
            Some(Hit {
                along,
                normal: (point - from - bone * on_bone).normalize(),
            })
        }
    }
}

/// A stack of elliptical sections. Walk from the cap towards the ground, at
/// most half a pixel per step. Only the part where the ray lies inside the
/// bounding box of the current pair of rings can contain a visible surface.
/// This handles elliptical tapers and even overhanging flanges.
fn turned_hit(rings: &[Vec3], origin: Vec3) -> Option<Hit> {
    let offset = origin.truncate() - origin.z;
    for &[lo, hi] in rings.array_windows::<2>().rev() {
        let bound = lo.max(hi).truncate();
        let first = hi.z.min((bound - offset).min_element());
        let last = lo.z.max((-bound - offset).max_element());
        if first < last || hi.z <= lo.z {
            continue;
        }
        let slope = (hi - lo).truncate() / (hi.z - lo.z);
        let steps = ((first - last) * 2.).ceil().max(1.);
        for i in 0..=steps as u32 {
            let z = first - (first - last) * i as f32 / steps;
            let radius = (lo.truncate() + (z - lo.z) * slope).max(Vec2::splat(1e-3));
            let point = (offset + z) / radius;
            if point.length_squared() <= 1. {
                let side = point / radius;
                let normal = if i == 0 && first == hi.z && rings.last() == Some(&hi) {
                    Vec3::Z
                } else {
                    side.extend(-side.dot(point * slope)).normalize_or(Vec3::Z)
                };
                return Some(Hit {
                    along: z - origin.z,
                    normal,
                });
            }
        }
    }
    None
}

/// Larger solution of a t^2 + 2 b t + c = 0.
fn larger_root(a: f32, b: f32, c: f32) -> Option<f32> {
    let discriminant = b * b - a * c;
    (a > 1e-6 && discriminant >= 0.0).then(|| (discriminant.sqrt() - b) / a)
}

#[cfg(test)]
mod profile_tests {
    use super::*;

    #[test]
    fn a_flush_detail_wins_ties_and_a_pane_leaves_gaps() {
        let panel =
            |model: Model, material| model.cuboid([-4.4, -7.5, 2.], [8.2, 4.5, 19.], material);
        let red = [0xff0000; 5];
        let blue = [0x0000ff; 5];
        let base = || panel(Model::new(), plain(red));
        let board = base().draw().0;
        let pane = textured(blue, Texture::Pane(3));
        let window = panel(base(), pane).draw().0;
        let width = window.width() as usize;
        let board = board.data.unwrap();
        for (i, rgba) in window.data.unwrap().as_chunks::<4>().0.iter().enumerate() {
            assert_eq!(rgba[3], board[i * 4 + 3]);
            if rgba[3] != 0 {
                let clear = pane.is_clear((i % width) as i32, (i / width) as i32);
                assert_eq!(rgba[..3], if clear { [255, 0, 0] } else { [0, 0, 255] });
            }
        }
    }

    #[test]
    fn only_a_strut_casts_a_shadow_across_a_glass_roof() {
        let footprint = Model::new()
            .cuboid(
                [-6., -6., 0.],
                [6., 6., 8.],
                textured(GLASS, Texture::Pane(4)),
            )
            .cylinder([-1., -6., 4.], 1, 0.8, 12., plain(COAL))
            .roofed([-6., -6., 20.], [6., 6., 21.])
            .shadow([-1., -1.], [4., 4.])
            .footprint();
        assert_eq!(footprint.corner, IVec2::splat(-3));
        assert_eq!(footprint.size, IVec2::splat(6));
        for (i, column) in footprint.columns.iter().enumerate() {
            assert!(column.roofed);
            if (1..=3).contains(&(i % 6)) {
                assert!(column.solid[0][0] < 4 && column.solid[0][1] > 4);
                assert_eq!(column.solid[1], [20, 21]);
            } else {
                assert_eq!(column.solid, [[20, 21], [0, 0]]);
            }
        }
        assert_eq!(footprint.columns[14].contact, 130);
        assert_eq!(footprint.columns[0].contact, 0);
    }

    #[test]
    fn tapered_buildings_have_caps_sides_and_clear_sky_in_the_cutaway() {
        let rings = [Vec3::new(8., 6., 0.), Vec3::new(6., 4., 40.)];
        let cap = turned_hit(&rings, Vec3::new(-40., -40., 0.)).unwrap();
        assert_eq!((cap.normal, cap.along), (Vec3::Z, 40.));
        let side = turned_hit(&rings, Vec3::new(-20., -20., 0.)).unwrap();
        assert!((23.5..24.5).contains(&side.along));
        assert!(side.normal.y > side.normal.x && side.normal.z > 0.);
        assert!(turned_hit(&rings, Vec3::new(2., 16., 0.)).is_none());
    }
}
