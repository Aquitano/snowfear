//! Paints the table once: its colours, which way everything faces, how high it is and what glows. The
//! light comes on top in `table.wesl`. All of it takes longer than a frame may last, so it is cut into
//! small jobs, and each frame does a few of them.

mod ground;
mod models;
mod pieces;
mod room;

use std::collections::VecDeque;

use bevy::{platform::time::Instant, prelude::*, render::render_resource::TextureFormat};

use super::{
    COLUMNS,
    tracks::{LINE, far},
};
use crate::art::{
    palette::*,
    raster::{Faces, Model, Ramp, passing_image},
};
use crate::stops::Stop;
use ground::Ground;
pub use ground::is_in;
pub use pieces::{Atlas, BRIDGE_POSES, Cell, PAWN, PAWN_FOOT, Piece, boss_at, heading_of, pawn};

/// So many columns, and so many rows of the ground and of the picture. The wall behind the table begins
/// above row 0 of the ground.
pub const SIZE: IVec2 = IVec2::new(1280, 768);
pub const ROWS: i32 = 400;
pub const WALL_ROWS: i32 = 192;
/// The edges of the table, and of the piece on which the plant stands.
pub const BACK: i32 = 108;
pub const FRONT: i32 = 292;
pub const LEFT: i32 = 108;
pub const RIGHT: i32 = 1171;
pub const GAP: [i32; 2] = [1022, 1051];
/// How deep the light looks. Everything lower counts as this deep.
pub const DEEPEST: f32 = 63.0;

/// What a pixel belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Kind {
    #[default]
    Nothing,
    Table,
    Wall,
    Front,
    Floor,
    Window,
}

/// What shines together. The picture says how brightly.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Shines {
    #[default]
    Not,
    /// Windows and lamps of a land.
    Homes,
    Bosses,
    Reactor,
    Bridge,
    Train,
    Lamp,
    Eyes,
}

impl Shines {
    fn of(ramp: Ramp) -> Self {
        match ramp {
            FLARE => Shines::Bosses,
            MAP_LIGHT => Shines::Reactor,
            _ => Shines::Homes,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Pixel {
    color: u32,
    normal: Vec3,
    height: f32,
    kind: Kind,
    shines: Shines,
    /// The number of a track plus one, half of how far along it this is, and whether it is a rail.
    track: u8,
    along: u8,
    is_rail: bool,
    is_ground: bool,
}

type Job = Box<dyn FnOnce(&mut Sheet) + Send + Sync>;

/// The picture while it is being painted.
struct Sheet {
    pixels: Vec<Pixel>,
    ground: Ground,
    later: VecDeque<Job>,
    atlas: Atlas,
    /// The highest row of the model of each place.
    tops: Vec<(Stop, i32)>,
    chimneys: Vec<Vec2>,
    packed: Packed,
}

/// The same as the light wants it. See `Painted`.
struct Packed {
    color: Vec<u8>,
    normal: Vec<u8>,
    marks: Vec<u8>,
    tops: Vec<u8>,
}

/// What is left of it after painting: how high the ground is, and what stands on it.
pub struct Heights {
    ground: Ground,
    tops: Vec<(Stop, i32)>,
    chimneys: Vec<Vec2>,
}

impl Heights {
    pub fn at(&self, there: Vec2) -> f32 {
        self.ground.height(there)
    }

    pub fn top_of(&self, stop: Stop) -> f32 {
        let mine = self.tops.iter().filter(|(other, _)| *other == stop);
        let highest = mine.map(|(_, row)| *row).min();
        let boss = boss_at(stop).map(|at| (at.y - self.at(at)) as i32 - 46);
        let row = highest.into_iter().chain(boss).min();
        row.unwrap_or(super::at(stop).y - 40) as f32
    }

    /// Where smoke comes out of the chimneys of the works, as places in the picture.
    pub fn smokes(&self) -> impl Iterator<Item = Vec2> {
        self.chimneys.iter().copied()
    }
}

/// The finished table, as the light wants it.
pub struct Painted {
    /// Colour, and the height above the table.
    pub color: Image,
    /// Where it faces, and what shines with it.
    pub normal: Image,
    /// Track, how far along it, how brightly it glows, and what it belongs to with the number of the land.
    pub marks: Image,
    /// The highest thing over each place of the ground.
    pub tops: Image,
    pub atlas: Atlas,
    pub heights: Heights,
}

pub struct Painting(Sheet);

fn index(at: IVec2) -> Option<usize> {
    let is_inside = at.cmpge(IVec2::ZERO).all() && at.cmplt(SIZE).all();
    is_inside.then(|| (at.y * SIZE.x + at.x) as usize)
}

/// A height as the light reads it. Nothing at all is 0.
pub(super) fn packed(height: f32) -> u8 {
    (height + 64.0).round().clamp(1.0, 255.0) as u8
}

impl Sheet {
    /// Sets a model on the table, with its middle at this place and height.
    fn put(&mut self, faces: &Faces, at: Vec2, height: f32) {
        let corner = IVec2::new(
            at.x.floor() as i32 - faces.origin.x,
            (at.y - height).floor() as i32 + WALL_ROWS - faces.origin.y,
        );
        for row in 0..faces.size.y {
            for column in 0..faces.size.x {
                let step = IVec2::new(column, row);
                let (Some(face), Some(index)) = (faces.at(step), index(corner + step)) else {
                    continue;
                };
                let pixel = &mut self.pixels[index];
                let height = face.height + height;
                if pixel.kind == Kind::Table && pixel.height >= height {
                    continue;
                }
                *pixel = Pixel {
                    color: face.color,
                    normal: face.normal,
                    height,
                    kind: Kind::Table,
                    shines: face.glows.map_or(Shines::Not, Shines::of),
                    ..default()
                };
            }
        }
    }

    /// The same where the ground is as high as it is there.
    fn stand(&mut self, model: &Model, at: Vec2) {
        let height = self.ground.height(at);
        self.put(&model.faces(), at, height);
    }

    /// What stands close in front of something darkens it, and a thing has a line around it where the
    /// next one lies far behind.
    fn shaded(&self, at: IVec2) -> u32 {
        const AROUND: [IVec2; 12] = [
            IVec2::new(1, 0),
            IVec2::new(-1, 0),
            IVec2::new(0, 1),
            IVec2::new(0, -1),
            IVec2::new(3, 0),
            IVec2::new(-3, 0),
            IVec2::new(0, 3),
            IVec2::new(0, -3),
            IVec2::new(2, 2),
            IVec2::new(-2, 2),
            IVec2::new(2, -2),
            IVec2::new(-2, -2),
        ];
        let Some(here) = index(at).map(|index| self.pixels[index]) else {
            return 0;
        };
        if here.kind != Kind::Table || here.shines != Shines::Not {
            return here.color;
        }
        let nearer = |step: &IVec2| {
            let there = index(at + *step).map(|index| self.pixels[index])?;
            (there.kind == Kind::Table).then_some(there.height - here.height)
        };
        let share = match here.is_ground {
            true => {
                let close = AROUND.iter().filter_map(nearer);
                let close = close.filter(|above| (1.0..12.0).contains(above)).count();
                1.0 - 0.5 * close as f32 / AROUND.len() as f32
            }
            false => match AROUND[..4].iter().filter_map(nearer).any(|it| it > 4.0) {
                true => 0.55,
                false => 1.0,
            },
        };
        let [_, red, green, blue] = here.color.to_be_bytes();
        let [red, green, blue] = [red, green, blue].map(|part| (f32::from(part) * share) as u8);
        u32::from_be_bytes([0, red, green, blue])
    }
}

impl Sheet {
    fn pack(&mut self, rows: std::ops::Range<i32>) {
        for y in rows {
            for x in 0..SIZE.x {
                let pixel = self.pixels[(y * SIZE.x + x) as usize];
                let [_, red, green, blue] = self.shaded(IVec2::new(x, y)).to_be_bytes();
                let height = packed(pixel.height.max(-DEEPEST));
                self.packed.color.extend([red, green, blue, height]);
                let way = (pixel.normal * 127.0 + 128.0).to_array();
                let [a, b, c] = way.map(|part| part as u8);
                self.packed
                    .normal
                    .extend([a, b, c, pixel.shines as u8 * 16]);
                let row = y as f32 + pixel.height - WALL_ROWS as f32;
                // Only what glows asks for its land.
                let land = match pixel.shines {
                    Shines::Not => 0,
                    _ => ground::land_at(x as f32, row) as u8,
                };
                self.packed.marks.extend([
                    pixel.track,
                    pixel.along,
                    u8::from(pixel.is_rail) * 255,
                    pixel.kind as u8 + 8 * land,
                ]);
                // Whatever is up there is seen from above, so its picture says how high each place is.
                if pixel.kind == Kind::Table && (0..ROWS).contains(&(row as i32)) {
                    let top = &mut self.packed.tops[(row as i32 * SIZE.x + x) as usize];
                    *top = height.max(*top);
                }
            }
        }
    }
}

impl Painting {
    /// `bosses` are the pictures of them, in the order of `BossKind::ALL`.
    pub fn new(bosses: Vec<(Image, Vec2)>) -> Self {
        const PARTS: usize = 24;
        let mut later: VecDeque<Job> = VecDeque::new();
        let count = SIZE.element_product() as usize;
        // To fill that much memory at once takes as long as a frame.
        for part in 1..=PARTS {
            later.push_back(Box::new(move |sheet| {
                sheet.pixels.resize(count * part / PARTS, Pixel::default());
                sheet.ground.make_room(part as f32 / PARTS as f32);
            }));
        }
        ground::plan(&mut later);
        models::plan(&mut later);
        room::plan(&mut later);
        pieces::plan(&mut later, bosses);
        for from in (0..SIZE.y).step_by(8) {
            later.push_back(Box::new(move |sheet| {
                sheet.pack(from..(from + 8).min(SIZE.y))
            }));
        }
        let empty = || Vec::with_capacity(count * 4);
        Self(Sheet {
            pixels: Vec::with_capacity(count),
            ground: Ground::new(),
            later,
            atlas: Atlas::default(),
            tops: Vec::new(),
            chimneys: Vec::new(),
            packed: Packed {
                color: empty(),
                normal: empty(),
                marks: empty(),
                tops: vec![packed(-DEEPEST); (SIZE.x * ROWS) as usize],
            },
        })
    }

    /// Goes on for so many seconds, or until it is done. At least one job is done each time.
    pub fn go_on(&mut self, seconds: f32) -> bool {
        let begun = Instant::now();
        while let Some(job) = self.0.later.pop_front() {
            job(&mut self.0);
            if begun.elapsed().as_secs_f32() > seconds {
                break;
            }
        }
        self.0.later.is_empty()
    }

    pub fn finish(self) -> Painted {
        let Sheet {
            ground,
            atlas,
            tops,
            chimneys,
            packed,
            ..
        } = self.0;
        let size = SIZE.as_uvec2();
        let plain = TextureFormat::Rgba8Unorm;
        Painted {
            color: passing_image(size, packed.color, TextureFormat::Rgba8UnormSrgb),
            normal: passing_image(size, packed.normal, plain),
            marks: passing_image(size, packed.marks, plain),
            tops: passing_image(
                UVec2::new(size.x, ROWS as u32),
                packed.tops,
                TextureFormat::R8Unorm,
            ),
            atlas,
            heights: Heights {
                ground,
                tops,
                chimneys,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "only prints how long painting takes"]
    fn how_long_the_table_takes() {
        let blank = || (crate::art::raster::image(1, 1, vec![0; 4]), Vec2::ZERO);
        let bosses = crate::stops::BossKind::ALL.map(|_| blank());
        let ms = |since: Instant| since.elapsed().as_secs_f64() * 1000.0;
        let line = Instant::now();
        assert!(!LINE.tracks.is_empty());
        println!("the tracks {:.1} ms", ms(line));
        let begun = Instant::now();
        let mut painting = Painting::new(bosses.into());
        println!("the beginning {:.1} ms", ms(begun));
        let mut took = Vec::new();
        loop {
            let job = Instant::now();
            // One at a time.
            let is_done = painting.go_on(0.0);
            took.push((ms(job), took.len()));
            if is_done {
                break;
            }
        }
        let last = Instant::now();
        let painted = painting.finish();
        println!("the end {:.1} ms", ms(last));
        println!("{} jobs in {:.0} ms", took.len(), ms(begun));
        took.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("the longest, with their numbers: {:.1?}", &took[..8]);
        assert!(painted.color.data.is_some());
    }
}
