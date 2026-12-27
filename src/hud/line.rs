//! The line on the page of routes: where the train has been, where it stands, and the ways on.

use bevy::prelude::*;

use super::enamel::draw;
use crate::{
    art::{palette::*, raster::tone},
    menu::Menu,
    run::Run,
    stops::Stop,
};

#[derive(Component)]
pub struct LineMap;

pub const SIZE: UVec2 = UVec2::new(276, 41);
const MIDDLE: i32 = 20;
/// Between the ways on and the way here.
const APART: i32 = 13;
const TRAIN: i32 = 158;
const PARTS_AT: i32 = 172;
const PARTED_AT: i32 = PARTS_AT + APART * 2;
const END: i32 = 262;
/// Pixels between two stops that lie behind.
const STOPS: i32 = 26;

pub fn blank() -> Image {
    draw(SIZE, |_| (0, 0))
}

pub fn draw_line(
    run: Res<Run>,
    menu: Res<Menu>,
    maps: Query<&ImageNode, With<LineMap>>,
    mut images: ResMut<Assets<Image>>,
    mut drawn: Local<Option<(u32, usize, Vec<Way>, AssetId<Image>)>>,
) {
    let Ok(node) = maps.single() else { return };
    let ways = run.forks.iter().take(4).map(|fork| match fork.stop {
        Stop::Station => Way::Facility,
        _ if fork.pencil => Way::Pencil,
        _ => Way::Rails,
    });
    let wanted = (
        run.trips,
        menu.cursor,
        ways.collect::<Vec<_>>(),
        node.image.id(),
    );
    if drawn.as_ref() == Some(&wanted) {
        return;
    }
    let picture = paint(run.trips as i32, menu.cursor, &wanted.2);
    *drawn = Some(wanted);
    let _ = images.insert(node.image.id(), picture);
}

/// What kind of way it is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way {
    Rails,
    Facility,
    Pencil,
}

/// How high the rail is that leads to the first or the second stop. The third one goes straight on.
fn rail(way: i32, x: i32) -> i32 {
    let aside = ((x - PARTS_AT) / 2).clamp(0, APART);
    match way {
        0 => MIDDLE - aside,
        1 => MIDDLE + aside,
        2 => MIDDLE,
        _ => MIDDLE + aside / 2,
    }
}

/// Somebody has drawn it in by hand: a sign that everybody knows, in the colour of nothing else.
fn warns(from_middle: IVec2) -> Option<(u32, u8)> {
    const SIGN: [&[u8]; 9] = [
        b"...###...",
        b".#######.",
        b".##.#.##.",
        b"##.....##",
        b"####.####",
        b"####.####",
        b"###...###",
        b".#.....#.",
        b"...###...",
    ];
    let row = SIGN.get(usize::try_from(from_middle.y + 4).ok()?)?;
    let cell = row.get(usize::try_from(from_middle.x + 4).ok()?)?;
    Some(match cell {
        b'#' => (0xb8e04a, 255),
        _ => (IRON[0], 255),
    })
}

fn paint(trips: i32, chosen: usize, ways: &[Way]) -> Image {
    draw(SIZE, |pixel| {
        let from_train = pixel - IVec2::new(TRAIN, MIDDLE);
        if from_train.x.abs() <= 9 && from_train.y.abs() <= 3 {
            let is_rim = from_train.x.abs() == 9 || from_train.y.abs() == 3;
            let is_window = from_train.x.rem_euclid(5) < 3 && from_train.y.abs() <= 1;
            return match (is_rim, is_window) {
                (true, _) => (IRON[0], 255),
                (_, true) => (tone(&LAMPLIGHT, 3.0), 255),
                _ => (tone(&HULL, 2.4), 255),
            };
        }
        let dot = |at: IVec2, lit: u32| {
            let away = (pixel - at).abs();
            match away.x.max(away.y).max(away.element_sum() - 2) {
                0..=2 => Some((lit, 255)),
                3 => Some((IRON[0], 255)),
                _ => None,
            }
        };
        // Only as many as fit are drawn, the rest is in the dark on the left.
        for back in 1..=trips.min((TRAIN - 12) / STOPS) {
            let at = IVec2::new(TRAIN - back * STOPS, MIDDLE);
            if let Some(color) = dot(at, tone(&STONE, 2.4)) {
                return color;
            }
        }
        let is_known = pixel.x > TRAIN - (trips * STOPS + 18).min(TRAIN - 6);
        if pixel.x <= PARTS_AT && is_known {
            return match (pixel.y - MIDDLE).abs() {
                0 => (tone(&STONE, 3.0), 255),
                1 => (IRON[0], 255),
                _ => (0, 0),
            };
        }
        if pixel.x <= PARTS_AT {
            return (0, 0);
        }
        // The chosen way is drawn over the other one.
        let others = (0..ways.len()).filter(|way| *way != chosen);
        for index in [chosen].into_iter().chain(others) {
            let Some(kind) = ways.get(index) else {
                continue;
            };
            let way = index as i32;
            let is_pencil = *kind == Way::Pencil;
            let lit = if is_pencil {
                tone(&EMBER, 2.8)
            } else if index == chosen {
                tone(&EMBER, 3.4)
            } else {
                tone(&PALE, 1.6)
            };
            let end = IVec2::new(END, rail(way, PARTED_AT));
            let is_drawn_in = *kind != Way::Rails;
            let mark = match is_drawn_in {
                true => warns(pixel - end),
                false => dot(end, lit),
            };
            if let Some(color) = mark {
                return color;
            }
            // Nobody maintains the way there, so it is only dashes.
            if pixel.x < END && !(is_drawn_in && pixel.x % 7 > 3) {
                match (pixel.y - rail(way, pixel.x)).abs() {
                    0 => return (lit, 255),
                    1 => return (IRON[0], 255),
                    _ => {}
                }
            }
        }
        (0, 0)
    })
}
