//! What moves on the table: the train, the signals, the bridge, the lamp above it and the bosses, side by
//! side on one sheet.

use std::f32::consts::TAU;

use super::{models::slab, *};
use crate::{
    art::raster::{Material, Texture, is_solid, mix, plain, textured, tone},
    stops::{BossKind, Stop, boss_kind},
};

/// The train has been painted from so many sides.
pub const HEADINGS: usize = 48;
pub const BRIDGE_POSES: usize = 10;
const SHEET_WIDTH: i32 = 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Engine(usize),
    Coach(usize),
    /// In one of the colours of `Tint`.
    Signal(usize),
    /// From raised to down.
    Bridge(usize),
    Lamp,
    Boss(usize),
    Fallen(usize),
}

/// Where a piece is on the sheet, and the pixel of it that stands on the table.
#[derive(Clone, Copy, Default, Debug)]
pub struct Cell {
    pub corner: IVec2,
    pub size: IVec2,
    pub foot: IVec2,
}

#[derive(Default)]
pub struct Atlas {
    cells: Vec<(Piece, Cell)>,
    /// Colour with the height, and normal with what shines.
    color: Vec<u8>,
    normal: Vec<u8>,
    /// Where the next one goes, and how high the row is.
    next: IVec2,
    row: i32,
}

impl Atlas {
    pub fn cell(&self, piece: Piece) -> Cell {
        let found = self.cells.iter().find(|(other, _)| *other == piece);
        found.map_or(Cell::default(), |(_, cell)| *cell)
    }

    pub fn images(&mut self) -> [Image; 2] {
        let high = (self.color.len() as i32 / 4 / SHEET_WIDTH).max(1);
        let size = IVec2::new(SHEET_WIDTH, high).as_uvec2();
        self.color.resize((size.element_product() * 4) as usize, 0);
        self.normal.resize(self.color.len(), 0);
        let color = std::mem::take(&mut self.color);
        let normal = std::mem::take(&mut self.normal);
        [
            passing_image(size, color, TextureFormat::Rgba8UnormSrgb),
            passing_image(size, normal, TextureFormat::Rgba8Unorm),
        ]
    }

    fn add(&mut self, piece: Piece, size: IVec2, foot: IVec2, at: impl Fn(IVec2) -> Option<Dot>) {
        if self.next.x + size.x + 1 > SHEET_WIDTH {
            self.next = IVec2::new(0, self.next.y + self.row + 1);
            self.row = 0;
        }
        let corner = self.next;
        self.next.x += size.x + 1;
        self.row = self.row.max(size.y);
        let bytes = ((self.next.y + self.row + 1) * SHEET_WIDTH * 4) as usize;
        if self.color.len() < bytes {
            self.color.resize(bytes, 0);
            self.normal.resize(bytes, 0);
        }
        for y in 0..size.y {
            for x in 0..size.x {
                let Some(dot) = at(IVec2::new(x, y)) else {
                    continue;
                };
                let index = (((corner.y + y) * SHEET_WIDTH + corner.x + x) * 4) as usize;
                let [_, red, green, blue] = dot.color.to_be_bytes();
                let color = [red, green, blue, packed(dot.height)];
                self.color[index..index + 4].copy_from_slice(&color);
                let way = (dot.normal * 127.0 + 128.0)
                    .to_array()
                    .map(|part| part as u8);
                let normal = [way[0], way[1], way[2], dot.shines as u8 * 16];
                self.normal[index..index + 4].copy_from_slice(&normal);
            }
        }
        self.cells.push((piece, Cell { corner, size, foot }));
    }

    fn add_model(&mut self, piece: Piece, model: &Model, shines: Shines) {
        let faces = model.faces();
        self.add(piece, faces.size, faces.origin, |at| {
            let face = faces.at(at)?;
            Some(Dot {
                color: face.color,
                normal: face.normal,
                height: face.height,
                shines: face.glows.map_or(Shines::Not, |_| shines),
            })
        });
    }
}

#[derive(Clone, Copy)]
struct Dot {
    color: u32,
    normal: Vec3,
    height: f32,
    shines: Shines,
}

/// Where a boss stands beside its place.
pub fn boss_at(stop: Stop) -> Option<Vec2> {
    let aside = match stop {
        Stop::Breakwater => IVec2::new(-21, 11),
        Stop::Flooded => IVec2::new(34, 10),
        Stop::Foundry | Stop::Observatory | Stop::Vault => IVec2::new(25, 2),
        _ => IVec2::new(25, 8),
    };
    boss_kind(stop).map(|_| (super::super::at(stop) + aside).as_vec2())
}

pub(super) fn plan(later: &mut VecDeque<Job>, bosses: Vec<(Image, Vec2)>) {
    for heading in 0..HEADINGS {
        later.push_back(Box::new(move |sheet| {
            let atlas = &mut sheet.atlas;
            atlas.add_model(Piece::Engine(heading), &engine(heading), Shines::Train);
            atlas.add_model(Piece::Coach(heading), &coach(heading), Shines::Train);
        }));
    }
    for (index, ramp) in [LAMPLIGHT, FLARE, MAP_LIGHT].into_iter().enumerate() {
        later.push_back(Box::new(move |sheet| {
            sheet
                .atlas
                .add_model(Piece::Signal(index), &signal(ramp), Shines::Train);
        }));
    }
    for pose in 0..BRIDGE_POSES {
        later.push_back(Box::new(move |sheet| {
            sheet
                .atlas
                .add_model(Piece::Bridge(pose), &bridge(pose), Shines::Bridge);
        }));
    }
    later.push_back(Box::new(|sheet| {
        sheet.atlas.add_model(Piece::Lamp, &lamp(), Shines::Lamp);
    }));
    for (index, (picture, _)) in bosses.into_iter().enumerate() {
        later.push_back(Box::new(move |sheet| {
            let high = match BossKind::ALL[index] {
                BossKind::Foundry | BossKind::Observatory => 40,
                BossKind::Vault | BossKind::Flooded => 38,
                _ => 42,
            };
            let small = shrunk(&picture, high, 1.25, 1.2);
            set_up(&mut sheet.atlas, index, &small);
        }));
    }
}

/// Which of the painted headings shows a way over the table.
pub fn heading_of(way: Vec2) -> usize {
    let turn = (way.y * 2.0).atan2(way.x) / TAU;
    (turn.rem_euclid(1.0) * HEADINGS as f32).round() as usize % HEADINGS
}

/// The same in the axes of the models. A little off, so that no side is exactly edge-on.
fn turn_of(heading: usize) -> f32 {
    let turn = heading as f32 / HEADINGS as f32 * TAU;
    (turn.sin() - turn.cos()).atan2(turn.sin() + turn.cos()) + 1e-3
}

const BODY: Material = textured(HULL, Texture::Plates(5.0, 4.0))
    .grimy(0.5)
    .rusty(0.25)
    .snowed(0.1);
const ROOF: Material = plain(SNOW).grimy(0.7);
const STRIPE: Material = plain(OCHRE).grimy(0.3);
const FRAME: Material = plain(IRON).grimy(0.7).rusty(0.45);
const SHINE: Material = textured(LAMPLIGHT, Texture::Glowing);
const FRONT_LAMP: Material = textured(COLD_LIGHT, Texture::Glowing);

fn engine(heading: usize) -> Model {
    let turn = turn_of(heading);
    let parts: [([f32; 3], [f32; 3], Material); 10] = [
        ([-8.0, -3.1, 1.0], [8.0, 3.1, 2.4], plain(COAL)),
        ([-8.0, -3.2, 2.4], [4.0, 3.2, 8.6], BODY),
        ([4.0, -3.2, 2.4], [8.4, 3.2, 6.2], BODY),
        ([-8.0, -3.35, 4.0], [8.5, 3.35, 4.8], STRIPE),
        ([-7.4, -2.4, 8.6], [2.8, 2.4, 9.6], ROOF),
        ([4.0, -2.4, 6.2], [4.6, 2.4, 8.2], SHINE),
        ([8.4, -2.4, 3.4], [9.2, -1.0, 5.0], FRONT_LAMP),
        ([8.4, 1.0, 3.4], [9.2, 2.4, 5.0], FRONT_LAMP),
        ([-6.0, -1.2, 9.6], [-3.6, 1.2, 11.6], FRAME),
        ([8.0, -3.2, 0.4], [9.8, 3.2, 2.0], plain(RED).grimy(0.4)),
    ];
    let add = |model, (from, to, material)| slab(model, from, to, turn, material);
    parts.into_iter().fold(Model::new(), add)
}

fn coach(heading: usize) -> Model {
    let turn = turn_of(heading);
    let mut model = Model::new();
    model = slab(model, [-6.6, -2.6, 1.0], [6.6, 2.6, 2.2], turn, plain(COAL));
    model = slab(model, [-6.6, -3.0, 2.2], [6.6, 3.0, 7.6], turn, BODY);
    model = slab(model, [-6.2, -2.3, 7.6], [6.2, 2.3, 8.6], turn, ROOF);
    for window in [-5.0, -2.0, 1.0, 4.0] {
        let (from, to) = ([window, -3.2, 4.2], [window + 1.7, 3.2, 6.0]);
        model = slab(model, from, to, turn, SHINE);
    }
    slab(model, [-6.6, -3.1, 3.0], [6.6, 3.1, 3.6], turn, STRIPE)
}

fn signal(ramp: Ramp) -> Model {
    let light = textured(ramp, Texture::Glowing);
    Model::new()
        .cylinder([0.0; 3], 2, 0.7, 12.0, FRAME)
        .cuboid([-1.6, -1.6, 0.0], [1.6, 1.6, 1.4], FRAME)
        .cylinder([0.0, 0.0, 11.4], 2, 1.7, 3.6, light)
        .cylinder([0.0, 0.0, 15.0], 2, 2.2, 0.9, FRAME)
}

/// It hangs on the near pier and comes down to the right.
fn bridge(pose: usize) -> Model {
    let raised = 1.25 * (1.0 - pose as f32 / (BRIDGE_POSES - 1) as f32);
    let at = |along: f32, row: f32, up: f32| {
        let (sine, cosine) = raised.sin_cos();
        let across = along * cosine - up * sine;
        [
            across / 2.0 + row,
            row - across / 2.0,
            along * sine + up * cosine,
        ]
    };
    let mut model = Model::new();
    let tie = plain(DARK_WOOD).grimy(0.5).snowed(0.2);
    for step in 0..13 {
        let along = 1.0 + step as f32 * 2.6;
        model = model.capsule(at(along, -2.6, 0.0), at(along, 2.6, 0.0), 0.8, tie);
    }
    for row in [-3.4, 3.4] {
        model = model
            .capsule(at(0.0, row, 0.0), at(34.0, row, 0.0), 0.8, FRAME)
            .capsule(at(0.0, row, 6.0), at(30.0, row, 6.0), 0.6, FRAME);
        for bay in 0..5 {
            let along = bay as f32 * 6.0;
            let (low, high) = if bay % 2 == 0 { (0.0, 6.0) } else { (6.0, 0.0) };
            model = model
                .capsule(
                    at(along + low, row, 0.0),
                    at(along + high, row, 6.0),
                    0.45,
                    FRAME,
                )
                .capsule(
                    at(along + 6.0, row, 0.0),
                    at(along + 6.0, row, 6.0),
                    0.45,
                    FRAME,
                );
        }
    }
    let rail = plain(PALE).grimy(0.3);
    for row in [-0.85, 0.85] {
        model = model.capsule(at(0.0, row, 1.0), at(34.0, row, 1.0), 0.45, rail);
    }
    model
}

/// The shade over the table, on its cable.
fn lamp() -> Model {
    let shade = plain(GREEN).grimy(0.35).rusty(0.25);
    let mut model = Model::new();
    for step in 0..10 {
        let up = step as f32;
        let radius = 15.0 - up * 0.95 - (up / 10.0) * (up / 10.0) * 2.5;
        model = model.cylinder([0.0, 0.0, up], 2, radius, 1.0, shade);
    }
    model
        .cylinder([0.0, 0.0, -1.2], 2, 15.4, 1.4, SHINE)
        .cylinder([0.0, 0.0, 10.0], 2, 3.0, 4.0, plain(BRASS).grimy(0.4))
        .cylinder([0.0, 0.0, 14.0], 2, 0.8, 60.0, plain(COAL))
}

/// A painted figure, so many pixels high.
struct Small {
    size: IVec2,
    colors: Vec<Option<[f32; 3]>>,
}

impl Small {
    fn at(&self, at: IVec2) -> Option<[f32; 3]> {
        let is_inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(self.size).all();
        is_inside.then(|| self.colors[(at.y * self.size.x + at.x) as usize])?
    }

    /// Dark along its edge, or it would melt into the land behind it.
    fn color(&self, at: IVec2) -> Option<u32> {
        let here = self.at(at)?;
        let around = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];
        let is_inner = around.iter().all(|step| self.at(at + *step).is_some());
        let share = if is_inner { 1.0 } else { 0.42 };
        let [red, green, blue] = here.map(|part| (part * share) as u8);
        Some(u32::from_be_bytes([0, red, green, blue]))
    }

    /// It is flat, and gets the light like something round.
    fn normal(&self, column: i32) -> Vec3 {
        let side = (column as f32 + 0.5) / self.size.x as f32 * 2.0 - 1.0;
        Vec3::new(0.45 + side * 0.45, 0.45 - side * 0.45, 0.62).normalize()
    }
}

/// Makes a picture smaller, brighter and more colourful.
fn shrunk(picture: &Image, high: i32, bright: f32, colourful: f32) -> Small {
    let empty = Small {
        size: IVec2::ZERO,
        colors: Vec::new(),
    };
    let Some(texels) = picture.data.as_deref() else {
        return empty;
    };
    let whole = picture.size().as_ivec2();
    let places = (0..whole.y).flat_map(|y| (0..whole.x).map(move |x| IVec2::new(x, y)));
    let painted = places.filter(|at| is_solid(picture, *at));
    let area = painted.fold(None, |area: Option<IRect>, at| {
        let here = IRect::from_corners(at, at + 1);
        Some(area.map_or(here, |area| area.union(here)))
    });
    let Some(area) = area else { return empty };
    let step = area.height() as f32 / high as f32;
    let size = IVec2::new((area.width() as f32 / step).round().max(1.0) as i32, high);
    let cell = |at: IVec2| {
        let from = (at.as_vec2() * step).floor().as_ivec2();
        let to = ((at + 1).as_vec2() * step)
            .ceil()
            .as_ivec2()
            .min(area.size());
        let (mut sum, mut there, mut all) = (Vec3::ZERO, 0.0, 0.0);
        for y in from.y..to.y {
            for x in from.x..to.x {
                all += 1.0;
                let at = area.min + IVec2::new(x, y);
                if is_solid(picture, at) {
                    let texel = ((at.y * whole.x + at.x) * 4) as usize;
                    sum += Vec3::from_array(std::array::from_fn(|part| {
                        f32::from(texels[texel + part])
                    }));
                    there += 1.0;
                }
            }
        }
        (there * 2.0 > all).then(|| {
            let color = sum / there;
            let grey = Vec3::splat(color.element_sum() / 3.0);
            let color = ((grey + (color - grey) * colourful) * bright).min(Vec3::splat(255.0));
            // Few colours, like everything else.
            ((color / 9.0).round() * 9.0)
                .clamp(Vec3::ZERO, Vec3::splat(255.0))
                .to_array()
        })
    };
    let places = (0..size.y).flat_map(|y| (0..size.x).map(move |x| IVec2::new(x, y)));
    Small {
        size,
        colors: places.map(cell).collect(),
    }
}

/// On a red base, and lying beside it for whoever has been beaten.
fn set_up(atlas: &mut Atlas, index: usize, small: &Small) {
    if small.size == IVec2::ZERO {
        return;
    }
    let base = Model::new()
        .cylinder([0.0; 3], 2, 8.0, 3.0, plain(RED).grimy(0.2))
        .cylinder([0.0, 0.0, 3.0], 2, 6.6, 0.6, plain(DARK_WOOD).grimy(0.5))
        .faces();
    let above = small.size.y;
    let wide = small.size.x.max(base.size.x) + 2;
    let foot = IVec2::new(wide / 2, above + 4);
    let size = IVec2::new(wide, foot.y + base.size.y - base.origin.y);
    // What glows on it in its own colour also shows in the dark: eyes, embers and lamps.
    let is_hot = |[red, green, blue]: [f32; 3]| {
        let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
        most > 125.0 && (most - least) / most > 0.42
    };
    atlas.add(Piece::Boss(index), size, foot, |at| {
        let on_it = at - IVec2::new(foot.x - small.size.x / 2, foot.y - 3 - above);
        if let Some(color) = small.color(on_it) {
            return Some(Dot {
                color,
                normal: small.normal(on_it.x),
                height: 5.5 + (above - 1 - on_it.y) as f32,
                shines: match small.at(on_it).is_some_and(is_hot) {
                    true => Shines::Eyes,
                    false => Shines::Not,
                },
            });
        }
        base.at(at - foot + base.origin).map(|face| Dot {
            color: face.color,
            normal: face.normal,
            height: face.height,
            shines: Shines::Not,
        })
    });
    let size = small.size.yx();
    atlas.add(Piece::Fallen(index), size, size / 2, |at| {
        let upright = IVec2::new(small.size.x - 1 - at.y, at.x);
        let color = small.color(upright)?;
        Some(Dot {
            color: mix(color, tone(&COAL, 1.0), 0.45),
            normal: Vec3::new(0.3, 0.3, 0.9).normalize(),
            height: 3.0,
            shines: Shines::Not,
        })
    });
}

pub const PAWN: UVec2 = UVec2::new(28, 36);
/// Where it stands in its picture.
pub const PAWN_FOOT: IVec2 = IVec2::new(14, 32);

/// The player as a small figure on a brass base, from the pictures of the legs and of the body with the
/// places where they stand. The alpha of the picture is the height.
pub fn pawn(halves: [(&Image, Vec2); 2]) -> Image {
    let base = Model::new()
        .cylinder([0.0; 3], 2, 5.2, 2.0, plain(OCHRE).grimy(0.2))
        .faces();
    let whole = together(halves);
    let small = shrunk(&whole, 26, 1.5, 1.35);
    let mut pixels = Vec::with_capacity((PAWN.element_product() * 4) as usize);
    for y in 0..PAWN.y as i32 {
        for x in 0..PAWN.x as i32 {
            let at = IVec2::new(x, y);
            let corner = PAWN_FOOT - IVec2::new(small.size.x / 2, small.size.y + 1);
            let on_it = small.color(at - corner).map(|color| {
                let height = 4 + PAWN_FOOT.y - at.y;
                (color, height as f32)
            });
            let below = || {
                let face = base.at(at - PAWN_FOOT + base.origin)?;
                Some((face.color, face.height))
            };
            pixels.extend(match on_it.or_else(below) {
                Some((color, height)) => {
                    let [_, red, green, blue] = color.to_be_bytes();
                    [red, green, blue, packed(height)]
                }
                None => [0; 4],
            });
        }
    }
    passing_image(PAWN, pixels, TextureFormat::Rgba8UnormSrgb)
}

/// Lays the second picture over the first one, so that both stand at the same place.
fn together([legs, body]: [(&Image, Vec2); 2]) -> Image {
    let size = IVec2::splat(144);
    let middle = IVec2::new(72, 120);
    let texel = |(image, foot): (&Image, Vec2), at: IVec2| {
        let at = at - middle + foot.as_ivec2();
        let index =
            is_solid(image, at).then(|| (at.y * image.width() as i32 + at.x) as usize * 4)?;
        let texels = image.data.as_deref()?.get(index..index + 4)?;
        <[u8; 4]>::try_from(texels).ok()
    };
    let places = (0..size.y).flat_map(|y| (0..size.x).map(move |x| IVec2::new(x, y)));
    let pixels = places
        .flat_map(|at| {
            texel(body, at)
                .or_else(|| texel(legs, at))
                .unwrap_or_default()
        })
        .collect();
    crate::art::raster::image(size.x as u32, size.y as u32, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_train_that_runs_to_the_right_is_painted_that_way() {
        assert_eq!(heading_of(Vec2::X), 0);
        assert_eq!(heading_of(Vec2::Y), HEADINGS / 4);
        assert_eq!(heading_of(Vec2::NEG_X), HEADINGS / 2);
        // To the right on the screen is along x and against y.
        assert!((turn_of(0) + TAU / 8.0).abs() < 0.01);
    }
}
