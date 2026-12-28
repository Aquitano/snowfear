//! What is behind and below the table: the wall of the car with its windows, the front board, the legs and
//! the floor. The night in the windows is painted by the light, because it goes past.

use super::*;
use crate::art::raster::{Material, Texture, clouds, noise, plain, textured, tone, wall_color};

const LINING_PLATES: Material = textured(TEAL, Texture::Plates(62.0, 34.0))
    .grimy(1.0)
    .rusty(0.35);
const DADO: Material = textured(DARK_WOOD, Texture::Planks(2, 9.0)).grimy(0.9);
const CEILING: Material = textured(DARK_WOOD, Texture::Planks(2, 11.0)).grimy(0.8);
const FRAME: Material = textured(WOOD, Texture::Planks(2, 40.0)).grimy(0.8);
const SILL: Material = plain(WOOD).grimy(0.5);
const RIB: Material = plain(IRON).grimy(0.7).rusty(0.4);
const RAIL: Material = plain(BRASS).grimy(0.8);
const DARK: Material = plain(COAL);
const EDGE: Material = textured(WOOD, Texture::Planks(2, 7.0)).grimy(0.7);
const LEG: Material = textured(WOOD, Texture::Planks(2, 60.0)).grimy(0.8);

/// From the left edge of a window to the next, and how wide the glass is.
const WINDOWS: [i32; 2] = [218, 178];
const FIRST_WINDOW: i32 = 22;
/// The wall stands as far back as a row of the ground would.
const WALL: f32 = 92.0;
/// The front board is so many rows high.
pub const BOARD: i32 = 15;

/// Paints rows of what no part of the table covers.
pub(super) fn plan(later: &mut VecDeque<Job>) {
    let rows = 6;
    for from in (0..SIZE.y).step_by(rows) {
        later.push_back(Box::new(move |sheet| {
            for y in from..(from + rows as i32).min(SIZE.y) {
                for x in 0..SIZE.x {
                    let Some(index) = index(IVec2::new(x, y)) else {
                        continue;
                    };
                    if sheet.pixels[index].kind == Kind::Nothing {
                        sheet.pixels[index] = behind(x, y - WALL_ROWS);
                    }
                }
            }
        }));
    }
}

fn behind(x: i32, row: i32) -> Pixel {
    let is_over_the_gap = (GAP[0] - 8..GAP[1] + 8).contains(&x);
    let has_board = (LEFT..RIGHT).contains(&x) && !is_over_the_gap;
    let normal = Vec3::new(0.64, 0.64, 0.42);
    match row {
        FRONT_FROM..FRONT_TO if has_board => {
            let up = (FRONT_TO - row) as f32;
            let color = match FRONT_TO - row {
                1 | 2 => tone(&DARK_WOOD, 0.8),
                _ => wall_color(&EDGE, x as f32, up),
            };
            Pixel {
                color,
                normal,
                height: (FRONT - row) as f32,
                kind: Kind::Front,
                ..default()
            }
        }
        // Down there it is as dark as at the bottom of the gap.
        118..FRONT_TO if is_over_the_gap && row > BACK => Pixel {
            color: tone(&COAL, 0.6),
            normal: Vec3::Z,
            height: -DEEPEST,
            kind: Kind::Table,
            ..default()
        },
        ..118 => {
            let (color, kind) = wall(x, row);
            Pixel {
                color,
                normal,
                height: WALL - row as f32,
                kind,
                ..default()
            }
        }
        _ => Pixel {
            color: below(x, row),
            normal,
            height: (WALL - row as f32).max(-DEEPEST),
            kind: Kind::Floor,
            ..default()
        },
    }
}

const FRONT_FROM: i32 = FRONT - 8;
const FRONT_TO: i32 = FRONT + BOARD;

fn wall(x: i32, row: i32) -> (u32, Kind) {
    let paint = |material: &Material| {
        (
            wall_color(material, x as f32, (300 - row) as f32),
            Kind::Wall,
        )
    };
    let dimmed = |(color, kind): (u32, Kind), share: f32| {
        let parts = color
            .to_be_bytes()
            .map(|part| (f32::from(part) * share) as u8);
        (u32::from_be_bytes(parts), kind)
    };
    let (window, across) = (
        (x - FIRST_WINDOW).div_euclid(WINDOWS[0]),
        (x - FIRST_WINDOW).rem_euclid(WINDOWS[0]),
    );
    let has_window = (0..5).contains(&window) || window == 5 && across < WINDOWS[1];
    let from_side = (WINDOWS[1] - 1 - across).min(across);
    if (82..86).contains(&row) {
        return paint(if row < 85 { &RIB } else { &DARK });
    }
    if (-150..84).contains(&row) && (WINDOWS[0] - 20..WINDOWS[0] - 16).contains(&across) {
        return paint(&RIB);
    }
    if has_window {
        let is_cross = (across - WINDOWS[1] / 2).abs() < 2 || (-8..-4).contains(&row);
        match row {
            73..78 if from_side >= -7 => return paint(&SILL),
            69 if from_side >= 0 => return (tone(&SNOW, 2.6), Kind::Wall),
            -60..69 if from_side >= 0 && !is_cross => return (tone(&GLASS, 0.0), Kind::Window),
            -66..76 if from_side >= -5 => return paint(&FRAME),
            _ => {}
        }
    }
    match row {
        ..-150 => dimmed(paint(&CEILING), 0.7),
        -150..-146 => paint(&RIB),
        -96..-90 => dimmed(paint(&RAIL), 0.8),
        -90..-88 => paint(&DARK),
        84.. => paint(&DADO),
        _ => paint(&LINING_PLATES),
    }
}

/// The legs of the table, the board between them and the floor.
fn below(x: i32, row: i32) -> u32 {
    let shaded = |color: u32, share: f32| {
        let parts = color
            .to_be_bytes()
            .map(|part| (f32::from(part) * share) as u8);
        u32::from_be_bytes(parts)
    };
    let down = row - FRONT;
    let legs = [LEFT + 8, 330, 560, 790, GAP[0] - 24, GAP[1] + 6, RIGHT - 20];
    let from_leg = legs.map(|leg| x - leg);
    let paint = |material: &Material| wall_color(material, x as f32, (600 - row) as f32);
    if down < 96 && from_leg.iter().any(|it| (0..13).contains(it)) {
        return shaded(paint(&LEG), 0.8);
    }
    if (94..99).contains(&down) && from_leg.iter().any(|it| (-2..15).contains(it)) {
        return paint(&RIB);
    }
    let is_under = (LEFT + 8..RIGHT - 8).contains(&x) && !(GAP[0] - 12..GAP[1] + 6).contains(&x);
    if (66..72).contains(&down) && is_under {
        return shaded(paint(&LEG), 0.7);
    }
    let plank = x / 26;
    let grain = clouds(
        x as f32 / 5.0,
        row as f32 / 40.0 + plank as f32 * 7.0 + 20.0,
    );
    let level = 1.1 + (noise(plank, 3) - 0.5) * 0.8 + grain * 0.9;
    let gap = if x % 26 < 1 { 0.4 } else { 1.0 };
    match down {
        // It lies in the shadow of the table there.
        ..58 => shaded(tone(&DARK_WOOD, level), 0.34),
        _ => shaded(tone(&DARK_WOOD, level), 0.8 * gap),
    }
}
