//! Paint and grit in the same coordinates as the site plan. Follow yellow from the
//! platform, copper to the turbine, blue to the cradle or green to the two pump rooms.

use super::{
    Door,
    site::{HALL, VESSEL},
};
use crate::art::{
    palette::*,
    raster::{Ramp, tone},
};
use bevy::prelude::*;

const AZURE: Ramp = [0x102034, 0x174063, 0x1476a3, 0x48bae1, 0xb7ecf6];
const JADE: Ramp = [0x12251e, 0x215943, 0x328565, 0x64ce8c, 0xc3ffbe];
const COPPER: Ramp = [0x311909, 0x834326, 0xb65a30, 0xe8994e, 0xffcb76];

/// Along a cell centreline. The arrow stops before a corner, so its tail never
/// appears to point the wrong way at a junction.
struct Line([i32; 2], [i32; 2], Ramp);

const LINES: &[Line] = &[
    Line([2, 12], [6, 12], LEMON),
    Line([6, 12], [6, 8], LEMON),
    Line([7, 12], [7, 35], LEMON),
    Line([7, 35], [18, 35], LEMON),
    Line([18, 35], [18, 33], LEMON),
    Line([18, 33], [18, 15], COPPER),
    Line([20, 15], [20, 17], AZURE),
    Line([20, 17], [19, 17], AZURE),
    Line([19, 17], [19, 27], AZURE),
    Line([19, 27], [29, 27], AZURE),
    Line([29, 27], [29, 18], AZURE),
    Line([29, 18], [48, 18], AZURE),
    Line([48, 18], [48, 16], AZURE),
    Line([29, 17], [29, 7], JADE),
    Line([29, 7], [19, 7], JADE),
    Line([19, 7], [19, 5], JADE),
    Line([29, 27], [29, 28], JADE),
    Line([29, 28], [38, 28], JADE),
    Line([38, 28], [38, 29], JADE),
    Line([38, 29], [54, 29], JADE),
    Line([54, 29], [54, 30], JADE),
    Line([52, 28], [52, 18], AZURE),
    Line([52, 18], [49, 18], AZURE),
];

/// The survey follows the very same paint as the stripes on the floor.
pub fn routes() -> impl Iterator<Item = (IVec2, u32)> {
    LINES.iter().flat_map(|&Line(from, to, ink)| {
        let start = IVec2::from_array(from);
        let span = IVec2::from_array(to) - start;
        (0..=span.abs().max_element()).map(move |d| (start + span.signum() * d, ink[3]))
    })
}

pub fn markings(at: Vec2, grit: f32) -> Option<u32> {
    let cell = (at / 16.0).as_ivec2();
    let local = at.rem_euclid(Vec2::splat(16.0)) - 8.0;
    for door in Door::ALL {
        let d = cell - door.cell();
        let (along, across, a, b) = if door.along_x() {
            (d.x, d.y, local.x, local.y)
        } else {
            (d.y, d.x, local.y, local.x)
        };
        if along.abs() <= 1 && across.abs() == 1 && (b * across as f32) < -1.0 {
            let yellow = (a - b * across as f32).rem_euclid(8.0) < 4.0;
            return Some(tone(if yellow { &OCHRE } else { &IRON }, 2.5 + grit));
        }
    }
    for &Line([x, y], [u, v], paint) in LINES {
        if cell.x < x.min(u) || cell.x > x.max(u) || cell.y < y.min(v) || cell.y > y.max(v) {
            continue;
        }
        let (length, width, since) = if x == u {
            (
                local.y * (v - y).signum() as f32,
                local.x.abs(),
                (cell.y - y).abs(),
            )
        } else {
            (
                local.x * (u - x).signum() as f32,
                local.y.abs(),
                (cell.x - x).abs(),
            )
        };
        if (since == 0 && length < -2.) || (cell == IVec2::new(u, v) && length > 2.) {
            continue;
        }
        let points = since % 3 == 2 && cell != IVec2::new(u, v);
        if points && (length + width - 2.).abs() < 1.8 && width <= 5.5 {
            return Some(tone(&paint, 3.3 + grit));
        }
        if width < 3.5 && (!points || length.abs() > 5.) {
            let fill = width < 1.9 && grit > 0.06;
            return Some(if fill {
                tone(&paint, 2.7 + grit)
            } else {
                tone(&RUBBER, 2.0)
            });
        }
    }
    None
}

/// Paired supply and return lines sit in sunken service trenches, flush
/// with the running surface. The access plates bridge both lines at intervals.
fn conduits(offset: Vec2, level: f32, grit: f32) -> Option<u32> {
    let [x, y] = offset.to_array();
    let (length, width) = if (-94. ..=-48.).contains(&x) && y.abs() <= 7. {
        (-x, y)
    } else if (-96. ..=7.).contains(&y) && (x + 96.).abs() <= 7. {
        (96. - y, x + 96.)
    } else if (-54. ..=-40.).contains(&y) && (0. ..=160.).contains(&x) {
        (x, y + 47.)
    } else if (54. ..=177.).contains(&x) && (y - 7.).abs() <= 7. {
        (x, y - 7.)
    } else if (0. ..=144.).contains(&y) && (x - 176.).abs() <= 7. {
        (176. + y, x - 176.)
    } else {
        return None;
    };
    let tint = if width > 0. { &AZURE } else { &COPPER };
    Some(if width.abs() > 5.5 {
        tone(&IRON, level + 0.6)
    } else if length.rem_euclid(21.) < 3.2 {
        let bolt = (width.abs() - 3.).abs() < 1. && grit < 0.7;
        tone(&PANEL, if bolt { level + 1. } else { level - 0.3 })
    } else {
        let rounded = (width.abs() - 2.8).abs();
        if rounded < 2.1 {
            tone(tint, 3.05 - rounded + grit * 0.42)
        } else {
            tone(&RUBBER, 0.65)
        }
    })
}

/// A stencilled trefoil marks the two spent-fuel pools.
fn warning_sign(delta: Vec2, grit: f32) -> Option<u32> {
    let r = delta.length();
    if r > 15. || grit > 0.94 {
        return None;
    }
    let turn = delta.y.atan2(delta.x) * (3. / std::f32::consts::TAU);
    let dark =
        r < 2.5 || ((4. ..12.).contains(&r) && (turn + 0.5).rem_euclid(1.) < 0.5) || r > 13.7;
    Some(if dark {
        tone(&RUBBER, 1.3 + grit)
    } else {
        tone(&OCHRE, 2.77 + grit)
    })
}

pub fn in_hall(cell: IVec2) -> bool {
    HALL.contains(cell)
}

pub fn floor(at: Vec2, level: f32, grit: f32) -> u32 {
    let cell = (at / 16.).as_ivec2();
    let edge = |period: f32| at.rem_euclid(Vec2::splat(period)).min_element();
    let seam = edge(16.) < 1.;
    if in_hall(cell) {
        let radial = at - VESSEL * 16.;
        let r = radial.length();
        if let Some(sign) = warning_sign(radial - Vec2::new(-72., 114.), grit)
            .or_else(|| warning_sign(radial - Vec2::new(148., -85.), grit))
        {
            return sign;
        }
        if r > 56.
            && let Some(paint) = conduits(radial, level, grit)
        {
            return paint;
        }
        let spoke = radial.y.atan2(radial.x) * (32.0 / std::f32::consts::TAU);
        let warning = (spoke * 2. + r / 8.).rem_euclid(1.) < 0.5;
        let level = level + 0.35;
        return match r {
            60.0..65.0 if warning => tone(&LEMON, level + 0.5),
            60.0..65.0 => tone(&RUBBER, level),
            66.0..67.5 | 82.0..84.0 | 112.0..114.0 => tone(&LAGGING, level + 0.6),
            68.0..80.0 if spoke.rem_euclid(0.25) < 0.09 => tone(&RUBBER, level - 0.8),
            68.0..80.0 => tone(&IRON, level + 0.6),
            0.0..114.0 if spoke.rem_euclid(1.) < 0.055 => tone(&IRON, 0.6),
            0.0..114.0 => tone(&HULL, level + 0.2),
            _ if edge(32.) < 1.2 => tone(&RUBBER, 1.4),
            _ => tone(&STONE, level - 0.45),
        };
    }
    if cell.x < 24 && (12..=20).contains(&cell.y) {
        if (at.x - 16.).rem_euclid(64.) < 8. {
            return tone(
                &IRON,
                if at.y.rem_euclid(4.) < 2. {
                    0.3
                } else {
                    level + 0.6
                },
            );
        }
        return tone(&HULL, if seam { 0.6 } else { level + 0.4 });
    }
    let pale = cell.y <= 10 && cell.x > 11;
    let base = if pale { &PANEL } else { &LINING };
    let scuff = if grit > 0.89 { -0.5 } else { 0.0 };
    tone(base, if seam { 0.5 } else { level + scuff })
}
