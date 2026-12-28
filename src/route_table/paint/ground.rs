//! The land on the table: hills, snow, the lakes, the gap before the plant, and the bed of the line.

use super::*;
use crate::{
    art::raster::{clouds, noise, smooth_noise, tone},
    stops::{Land, Stop},
};

/// Ice in the shape of an oval: its middle, and how far it reaches to the sides and to the front.
const ICE_SHEETS: [([i32; 2], Stop, [f32; 2]); 2] = [
    ([2, -17], Stop::Lake, [31.0, 9.5]),
    ([8, -8], Stop::Breakwater, [30.0, 9.0]),
];
/// Black water around the flooded station.
const WATER: ([i32; 2], Stop, [f32; 2]) = ([8, -11], Stop::Flooded, [31.0, 10.0]);
/// How wide the pieces are in which it is done.
const STRIP: i32 = 40;

/// Each place of the ground, a row for each two pixels of depth.
pub struct Ground {
    heights: Vec<f32>,
    /// How far the nearest track is, which one it is, how far along it that is, and how high it lies.
    tracks: Vec<(f32, u8, f32, f32)>,
}

fn cell(x: i32, y: i32) -> Option<usize> {
    let is_inside = (0..SIZE.x).contains(&x) && (0..ROWS).contains(&y);
    is_inside.then(|| (y * SIZE.x + x) as usize)
}

/// The number of the land there, with a border that winds, or 6 for the piece of the plant.
pub fn land_at(x: f32, y: f32) -> usize {
    if x > (GAP[0] - 4) as f32 {
        return 6;
    }
    let across = x + (clouds(y.abs() / 11.0 + 3.0, x / 40.0 + 5.0) - 0.5) * 46.0;
    let down = y + (clouds(x / 19.0 + 7.0, y.abs() / 30.0 + 2.0) - 0.5) * 26.0;
    let column = COLUMNS[1..3]
        .iter()
        .filter(|from| across >= **from as f32)
        .count();
    column * 2 + usize::from(down > super::super::BORDER as f32)
}

/// The number that `land_at` gives a land.
pub fn is_in(land: Land) -> usize {
    let (column, is_in_front) = super::super::spot_of(land);
    column * 2 + usize::from(is_in_front)
}

/// How far beyond the edge of the gap a place is, below zero inside it.
fn beyond_the_gap(x: f32, y: f32) -> f32 {
    let ragged = (clouds(y / 7.0 + 5.0, 3.0) - 0.5) * 13.0 + (clouds(y / 2.3, 9.0) - 0.5) * 5.0;
    let far = (clouds(y / 8.0 + 50.0, 4.0) - 0.5) * 12.0 + (clouds(y / 2.1, 19.0) - 0.5) * 4.0;
    (GAP[0] as f32 + ragged - x).max(x - GAP[1] as f32 - far)
}

fn hill(at: Vec2, middle: [f32; 2], reach: [f32; 2], height: f32) -> f32 {
    height * (1.0 - ((at - Vec2::from(middle)) / Vec2::from(reach)).length()).max(0.0)
}

/// From the middle of an oval to its rim, 1 at the rim.
fn in_oval(at: Vec2, (from, stop, reach): ([i32; 2], Stop, [f32; 2])) -> f32 {
    let middle = (super::super::at(stop) + IVec2::from(from)).as_vec2();
    ((at - middle) / Vec2::from(reach)).length()
}

fn in_a_basin(at: Vec2) -> f32 {
    let sheets = ICE_SHEETS.into_iter().chain([WATER]);
    sheets
        .map(|sheet| in_oval(at, sheet))
        .fold(f32::MAX, f32::min)
}

/// The land as it would be without the line.
fn wild(at: Vec2) -> f32 {
    let Vec2 { x, y } = at;
    let mut height = clouds(x / 30.0 + 7.0, y / 14.0 + 2.0) * 7.0 - 1.0
        + clouds(x / 9.0 + 1.0, y / 5.0 + 4.0) * 2.0;
    let ridge = ((126.0 - y) / 18.0).clamp(0.0, 1.0);
    height += ridge * ridge * (8.0 + clouds(x / 22.0 + 31.0, 2.0) * 24.0);
    let rough = 0.7 + clouds(x / 6.0, y / 3.0) * 0.7;
    for column in 0..COLUMNS.len() - 1 {
        let from = COLUMNS[column] as f32;
        let wide = (COLUMNS[column + 1] - COLUMNS[column]) as f32 / 290.0;
        for (index, (across, row, reach, high)) in [
            (92.0, 197.0, [34.0, 11.0], 18.0),
            (134.0, 199.0, [34.0, 10.0], 15.0),
            (182.0, 197.0, [38.0, 12.0], 21.0),
            (228.0, 198.0, [26.0, 9.0], 13.0),
        ]
        .into_iter()
        .enumerate()
        {
            let lot = noise(column as i32 * 7 + 3, index as i32 * 5 + 1);
            let middle = [from + across * wide + lot * 18.0 - 9.0, row];
            height += hill(at, middle, reach, high * (0.75 + lot * 0.5)) * rough;
        }
        if column > 0 {
            height += hill(at, [from + 6.0, 150.0], [24.0, 24.0], 13.0);
            height += hill(at, [from + 8.0, 248.0], [24.0, 24.0], 12.0);
        }
    }
    let flat = (1.25 - in_a_basin(at)).clamp(0.0, 0.3) / 0.3;
    height.lerp(1.0, flat)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Ground {
    pub fn new() -> Self {
        let count = (SIZE.x * ROWS) as usize;
        Self {
            heights: Vec::with_capacity(count),
            tracks: Vec::with_capacity(count),
        }
    }

    /// Makes room for this share of it.
    pub fn make_room(&mut self, share: f32) {
        let count = ((SIZE.x * ROWS) as f32 * share) as usize;
        self.heights.resize(count, -DEEPEST);
        self.tracks.resize(count, (f32::MAX, 0, 0.0, 0.0));
    }

    pub fn height(&self, at: Vec2) -> f32 {
        cell(at.x as i32, at.y as i32).map_or(-DEEPEST, |cell| self.heights[cell])
    }

    pub fn beside_track(&self, at: Vec2) -> f32 {
        cell(at.x as i32, at.y as i32).map_or(0.0, |cell| self.tracks[cell].0)
    }

    /// Notes for everything near a track how far away it is.
    fn lay(&mut self, number: usize) {
        /// Farther than anything asks.
        const REACH: i32 = 26;
        let track = &LINE.tracks[number];
        // The bed only follows the large hills.
        let every = 6;
        let wild: Vec<f32> = (track.points.iter().step_by(every))
            .map(|(at, _)| wild(*at))
            .collect();
        let smooth = |index: usize| {
            let middle = (index / every) as i32;
            let around = (middle - 7..=middle + 7).map(|at| at.clamp(0, wild.len() as i32 - 1));
            let sum: f32 = around.map(|at| wild[at as usize]).sum();
            (sum / 15.0 * 0.35 + 2.2).clamp(2.0, 5.5)
        };
        for (index, &(point, along)) in track.points.iter().enumerate().step_by(2) {
            let high = smooth(index);
            let middle = point.floor().as_ivec2();
            for y in middle.y - REACH / 2..=middle.y + REACH / 2 {
                for x in middle.x - REACH..=middle.x + REACH {
                    let Some(cell) = cell(x, y) else { continue };
                    let away = far(point, Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                    if away < self.tracks[cell].0 {
                        self.tracks[cell] = (away, number as u8 + 1, along, high);
                    }
                }
            }
        }
    }

    fn raise(&mut self, columns: std::ops::Range<i32>) {
        for x in columns {
            for y in BACK..=FRONT {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let Some(cell) = cell(x, y) else { continue };
                let (away, _, _, bed) = self.tracks[cell];
                self.heights[cell] = match away {
                    ..7.0 => bed,
                    _ => bed.lerp(wild(at), ease((away - 7.0) / 15.0)),
                };
            }
        }
    }

    /// Makes room for something, and says nothing about the slopes around it.
    fn flatten(&mut self, middle: Vec2, reach: f32) {
        let high = self.height(middle).min(7.0);
        let far_out = (reach * 1.6) as i32;
        let from = middle.as_ivec2();
        for y in from.y - far_out / 2..=from.y + far_out / 2 {
            for x in from.x - far_out..=from.x + far_out {
                let Some(cell) = cell(x, y) else { continue };
                let away = far(middle, Vec2::new(x as f32 + 0.5, y as f32 + 0.5));
                let share = ((away - reach) / (reach * 0.6)).clamp(0.0, 1.0);
                self.heights[cell] = high.lerp(self.heights[cell], share);
            }
        }
    }

    /// Cuts the table out of the land, with its rim and the gap.
    fn trim(&mut self, columns: std::ops::Range<i32>) {
        for x in columns {
            for y in 0..ROWS {
                let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let Some(cell) = cell(x, y) else { continue };
                let height = &mut self.heights[cell];
                let from_edge = from_edge(at);
                let gap = beyond_the_gap(at.x, at.y);
                if from_edge < 0.0 {
                    *height = -DEEPEST;
                    continue;
                }
                if gap < 0.0 {
                    let floor = -46.0 - clouds(at.x / 5.0, at.y / 4.0) * 6.0;
                    *height = (*height + gap * 9.0 - 3.0).max(floor);
                } else if from_edge < 3.2 {
                    *height = 4.5;
                } else if from_edge < 4.0 {
                    *height = height.min(1.5 + from_edge * 2.0);
                }
            }
        }
    }

    fn slope(&self, x: i32, y: i32) -> Vec2 {
        let height = |x: i32, y: i32| cell(x, y).map_or(0.0, |cell| self.heights[cell]);
        Vec2::new(
            (height(x + 1, y) - height(x - 1, y)) / 2.0,
            (height(x, y + 1) - height(x, y - 1)) / 4.0,
        )
    }
}

/// Pixels to the nearest edge of the table, below zero beside it.
fn from_edge(at: Vec2) -> f32 {
    let low = at - Vec2::new(LEFT as f32, BACK as f32);
    let high = Vec2::new(RIGHT as f32, FRONT as f32) - at;
    low.min_element().min(high.min_element())
}

pub(super) fn plan(later: &mut VecDeque<Job>) {
    let strips = || {
        (LEFT..=RIGHT)
            .step_by(STRIP as usize)
            .map(|from| from..from + STRIP)
    };
    for number in 0..LINE.tracks.len() {
        later.push_back(Box::new(move |sheet| sheet.ground.lay(number)));
    }
    for columns in strips() {
        later.push_back(Box::new(move |sheet| sheet.ground.raise(columns)));
    }
    later.push_back(Box::new(|sheet| {
        for stop in Stop::ALL.into_iter().filter(|stop| *stop != Stop::Station) {
            let at = super::super::at(stop).as_vec2();
            let reach = match stop {
                Stop::Lake | Stop::Breakwater | Stop::Flooded => 4.0,
                _ => 17.0,
            };
            sheet.ground.flatten(at + Vec2::new(2.0, -14.0), reach);
            if let Some(there) = pieces::boss_at(stop) {
                sheet.ground.flatten(there, 12.0);
            }
        }
        let gate = super::super::at(Stop::Station).as_vec2();
        for (x, y, reach) in [
            (44.0, -47.0, 34.0),
            (-6.0, -59.0, 26.0),
            (22.0, -9.0, 34.0),
            (54.0, 7.0, 22.0),
            (50.0, 35.0, 14.0),
        ] {
            sheet.ground.flatten(gate + Vec2::new(x, y), reach);
        }
    }));
    for columns in strips() {
        later.push_back(Box::new(move |sheet| sheet.ground.trim(columns)));
    }
    for columns in strips().flat_map(|all| [all.start..all.start + 20, all.start + 20..all.end]) {
        later.push_back(Box::new(move |sheet| sheet.paint_ground(columns)));
    }
}

impl Sheet {
    /// Goes from the back to the front, so whatever is nearer covers what lies behind it.
    fn paint_ground(&mut self, columns: std::ops::Range<i32>) {
        for x in columns.filter(|x| (LEFT..RIGHT).contains(x)) {
            let mut before: Option<f32> = None;
            for y in BACK..FRONT {
                let middle = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let height = self.ground.height(middle);
                let row = middle.y - height;
                let last = before.replace(row).unwrap_or(row);
                let (from, to) = (row.min(last).floor() as i32, row.max(last).floor() as i32);
                let pixel = self.ground_at(x, y, height);
                for row in from..=to {
                    let Some(index) = index(IVec2::new(x, row + WALL_ROWS)) else {
                        continue;
                    };
                    let height = middle.y - row as f32 - 0.5;
                    self.pixels[index] = Pixel { height, ..pixel };
                }
            }
        }
    }

    fn ground_at(&self, x: i32, y: i32, height: f32) -> Pixel {
        let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        let slope = self.ground.slope(x, y);
        let normal = Vec3::new(-slope.x - slope.y, slope.x - slope.y, 1.0).normalize();
        let mut pixel = Pixel {
            normal,
            height,
            kind: Kind::Table,
            is_ground: true,
            ..default()
        };
        let cell = cell(x, y).map(|cell| self.ground.tracks[cell]);
        let (away, number, along, _) = cell.unwrap_or((f32::MAX, 0, 0.0, 0.0));
        let gap = beyond_the_gap(at.x, at.y);
        let grit = noise(x, y * 2);
        let patch = clouds(at.x / 5.0 + 9.0, at.y / 2.6 + 4.0);
        let from_edge = from_edge(at);
        pixel.color = match () {
            () if from_edge < 3.4 && gap >= 0.0 => rim(at, grit, patch),
            () if gap < 0.0 => chasm(at, height, patch, grit),
            () if away < 8.6 + patch * 2.4 => {
                let is_rail = (2.3..4.3).contains(&away);
                if away < 4.6 {
                    pixel.track = number;
                    pixel.along = (along / 2.0).min(255.0) as u8;
                    pixel.is_rail = is_rail;
                }
                match along.rem_euclid(5.2) < 2.5 && away < 6.0 {
                    _ if is_rail => tone(&PALE, 1.9 + grit * 0.3),
                    true => tone(&DARK_WOOD, 1.5 + grit * 0.9),
                    false => tone(&SOOT, 0.8 + patch * 1.7 + grit * 0.6),
                }
            }
            () => land_color(at, normal, away, patch, grit),
        };
        pixel
    }
}

/// The board around the table, with brass on its corners.
fn rim(at: Vec2, grit: f32, patch: f32) -> u32 {
    let across = (at.x - LEFT as f32).min(RIGHT as f32 - at.x);
    let down = (at.y - BACK as f32).min(FRONT as f32 - at.y);
    if across < 13.0 && down < 7.0 {
        return tone(&BRASS, 2.3 + patch * 1.4);
    }
    let along = if down < 3.4 { at.x } else { at.y * 2.0 };
    if along % 46.0 < 1.0 {
        return tone(&WOOD, 0.4);
    }
    let board = noise((along / 46.0) as i32, 3) - 0.5;
    let grain = smooth_noise(along / 9.0, (across + down) * 1.4);
    tone(&WOOD, 1.7 + board * 0.6 + grain * 1.1 + grit * 0.1)
}

fn chasm(at: Vec2, height: f32, patch: f32, grit: f32) -> u32 {
    let layer = (height / 5.0 + clouds(at.x / 13.0 + 60.0, at.y / 7.0 + 60.0) * 4.0).floor() as i32;
    match () {
        () if height < -38.0 => tone(&COAL, 0.6 + patch),
        () if layer.rem_euclid(3) == 0 => tone(&SOIL, (1.9 + height / 26.0 + patch).max(0.0)),
        () => tone(
            &STONE,
            (1.5 + height / 22.0 + patch * 1.3 + grit * 0.2).max(0.0),
        ),
    }
}

fn land_color(at: Vec2, normal: Vec3, beside_track: f32, patch: f32, grit: f32) -> u32 {
    let Vec2 { x, y } = at;
    let field = clouds(x / 13.0 + 60.0, y / 7.0 + 60.0);
    let snow = tone(&SNOW, 1.15 + field * 1.5 + patch * 0.5 + grit * 0.1);
    for sheet in ICE_SHEETS {
        let share = in_oval(at, sheet);
        let crack = (clouds(x / 9.0 + 3.0, y / 4.0 + 3.0) - 0.5).abs() < 0.018;
        match share {
            ..0.97 if field > 0.6 => return tone(&SNOW, 1.9 + patch),
            ..0.97 if crack => return tone(&ICE, 3.0),
            ..0.97 => return tone(&ICE, 0.9 + patch * 1.1),
            ..1.07 => return tone(&SNOW, 2.6 + grit * 0.6),
            _ => {}
        }
    }
    match in_oval(at, WATER) {
        // Only thin ice floats on it.
        ..0.97 if patch > 0.62 => return tone(&ICE, 0.7 + field),
        ..0.97 => return tone(&GLASS, 0.5 + patch * 1.6),
        ..1.07 => return tone(&SNOW, 2.3 + grit * 0.6),
        _ => {}
    }
    let crevasse = super::super::at(Stop::Crevasse).as_vec2();
    let crack = crevasse.y - 3.0 + (x / 6.0).sin() * 2.0 + (clouds(x / 4.0, 7.0) - 0.5) * 5.0;
    if (y - crack).abs() < 2.2 && (x - crevasse.x).abs() < 24.0 && beside_track > 8.0 {
        return tone(&GLASS, 0.2 + grit * 0.4);
    }
    // The axes of the models, for whatever is laid in rows.
    let (along, across) = (x / 2.0 + y + 640.0, y - x / 2.0 + 640.0);
    let steep = 1.0 - normal.z;
    let color = match land_at(x, y) {
        0 => match field * 0.6 + patch * 0.5 {
            ..0.42 => tone(&SOIL, 0.8 + patch * 1.6 + grit * 0.4),
            ..0.50 => tone(&GREEN, 0.7 + patch * 1.6 + grit * 0.4),
            _ => snow,
        },
        1 => match (field + patch) * 0.5 {
            ..0.40 => tone(&RUST, 0.5 + patch * 1.6 + grit * 0.3),
            ..0.56 => tone(&SOOT, 0.6 + patch * 1.9 + grit * 0.4),
            _ => snow,
        },
        2 => match along % 13.0 < 1.2 || across % 15.0 < 1.2 {
            true => tone(&STONE, 0.4 + grit * 0.3),
            false if patch < 0.62 => tone(&STONE, 0.9 + field * 1.2 + grit * 0.35),
            false => snow,
        },
        3 => {
            let ripple = ((along + across * 0.6) / 2.6 + field * 8.0).sin() > 0.88;
            match field * 0.55 + patch * 0.5 {
                _ if ripple && patch < 0.6 => tone(&SOIL, 2.8 + grit * 0.4),
                ..0.44 => tone(&WOOD, 1.0 + patch * 1.5 + grit * 0.3),
                ..0.60 => tone(&SOIL, 1.3 + patch * 1.9 + grit * 0.4),
                _ => snow,
            }
        }
        4 => match ((along - across * 0.4) / 3.2 + field * 9.0).sin() > 0.86 {
            true => tone(&SNOW, 2.8 + grit * 0.5),
            false if field * 0.5 + patch * 0.6 > 0.62 => tone(&SNOW, 2.1 + patch * 1.2),
            false => tone(&SNOW, 1.4 + field * 1.1 + patch * 0.5),
        },
        5 if patch < 0.66 => match along % 9.0 < 1.0 || across % 9.0 < 1.0 {
            true => tone(&PANEL, 1.0 + grit * 0.2),
            false => tone(&PANEL, 1.6 + field * 1.2 + grit * 0.2),
        },
        6 if patch > 0.58 => tone(&SNOW, 1.0 + patch * 1.3),
        6 => tone(&STONE, 0.8 + field * 1.6 + grit * 0.4),
        _ => snow,
    };
    match steep > 0.4 {
        true if patch > 0.60 => tone(&SNOW, 2.2 + field),
        true => tone(&STONE, 1.0 + patch * 1.8 + grit * 0.5),
        false => color,
    }
}
