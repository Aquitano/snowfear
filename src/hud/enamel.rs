//! Plates, key caps and the marker, drawn pixel by pixel at the size they are shown.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{InPlay, fine};
use crate::art::{
    palette::*,
    raster::{self, Ramp, clouds, tone},
    trim::Trim,
};

/// What a node is made of.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Plate {
    /// Dark glass with a thin line of brass around it, for all that shows while one plays.
    Glass,
    /// Dark enamel with a pale line around it, for pages.
    Page,
    /// The same in a brass frame, for the one card that would be taken.
    Prize,
    /// The timber behind the station sign, and the two chains it hangs from.
    Board,
    Chain,
    /// Dark enamel, for cards and tabs.
    Note,
    /// White enamel, like the signs on a platform.
    Sign,
    /// The same, but the rust keeps to the edge. For a small sign, where it would eat the letters.
    Name,
    /// Red, for what one should not touch lightly.
    Alarm,
    Braid(Trim),
    Socket,
    Cap(CapState),
    /// A small mouse with one of its buttons lit.
    Mouse {
        is_right: bool,
        state: CapState,
    },
    Row {
        lit: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CapState {
    Ready,
    Hovered,
    Down,
    /// The key does nothing useful right now.
    Dead,
}

impl Plate {
    pub fn node(self) -> impl Bundle {
        (
            self,
            ImageNode {
                image_mode: NodeImageMode::Stretch,
                visual_box: VisualBox::BorderBox,
                ..default()
            },
        )
    }

    /// The colour at a pixel and how solid it is, 0 to 255.
    fn pixel(self, at: IVec2, size: IVec2, stains: f32) -> (u32, u8) {
        let from_end = size - 1 - at;
        let edge = at.min_element().min(from_end.min_element());
        let cut_corner = at.min(from_end).element_sum() == 0;
        if cut_corner && !matches!(self, Plate::Mouse { .. }) {
            return (0, 0);
        }
        let upper = at.min_element() <= from_end.min_element();
        let point = at.as_vec2();
        // Most pixels lie inside, and nobody asks there.
        let is_chipped = |hold: f32| {
            let flakes = clouds(point.x * 0.31 + size.x as f32 * 1.7, point.y * 0.33);
            flakes - edge.min(5) as f32 * 0.05 > hold
        };
        let bevel = |ramp: &Ramp, level: f32, step: f32| {
            tone(ramp, if upper { level + step } else { level - step })
        };
        let frame = if self == Plate::Prize { &OCHRE } else { &HULL };
        match self {
            Plate::Chain => {
                // Count from the board so the last link always meets the iron fitting.
                let link = CHAIN[from_end.y as usize % CHAIN.len()];
                match link[at.x as usize % link.len()] {
                    b'#' => (IRON[0], 255),
                    b'+' => (IRON[4], 255),
                    b'=' => (IRON[2], 255),
                    _ => (0, 0),
                }
            }
            Plate::Board => {
                let side = at.x.min(from_end.x);
                let hook = (side - CHAIN_INSET - CHAIN_WIDTH / 2).abs();
                let colour = match edge {
                    0 => IRON[0],
                    _ if hook <= 1 && (3..=4).contains(&at.y) => BRASS[4],
                    _ if hook <= 4 && at.y <= 7 => match (hook, at.y) {
                        (4, _) | (_, 7) => IRON[0],
                        (3, _) | (_, 6) => IRON[3],
                        _ => IRON[1],
                    },
                    _ if let Some(level) = rivet(at, size, 3) => tone(&BRASS, level),
                    1 => bevel(&BRASS, 2.5, 1.0),
                    _ if side <= 5 => bevel(&IRON, 1.8, 0.4),
                    2..=5 => tone(&WOOD, 1.6 + stains * 1.8),
                    6 => DARK_WOOD[0],
                    _ => match at.y % 20 {
                        0 => DARK_WOOD[0],
                        1 => WOOD[2],
                        _ => tone(&WOOD, 0.6 + stains * 1.7),
                    },
                };
                (colour, 255)
            }
            Plate::Glass => match edge {
                0 => (tone(&BRASS, 1.0), 120),
                _ => (tone(&GLASS, 0.3), 160),
            },
            Plate::Page | Plate::Prize => match edge {
                0 => (IRON[0], 255),
                1 => (bevel(frame, 2.4, 0.9), 255),
                2 | 3 => (tone(frame, 1.7), 255),
                4 => (bevel(frame, 0.7, -0.6), 255),
                _ => match rivet(at, size, 7) {
                    Some(level) => (tone(frame, level), 255),
                    None if edge == 6 && !is_chipped(0.36) => (tone(&LINEN, 1.5), 255),
                    None => (tone(&GLASS, 0.5 + stains * 0.7), 246),
                },
            },
            Plate::Note => match edge {
                0 => (IRON[0], 255),
                1 => (bevel(&HULL, 1.8, 0.5), 255),
                _ => (tone(&GLASS, 0.5 + stains * 0.7), 240),
            },
            Plate::Sign => match edge {
                0 => (IRON[0], 255),
                _ if is_chipped(0.56) => (tone(&RUST, 0.7 + stains * 1.2), 255),
                1 => (bevel(&PALE, 2.6, 0.5), 255),
                _ => (tone(&PALE, 2.5 + stains * 0.6), 255),
            },
            Plate::Name => match edge {
                0 => (IRON[0], 255),
                1 if is_chipped(0.52) => (tone(&RUST, 0.7 + stains * 1.2), 255),
                1 => (bevel(&PALE, 2.6, 0.5), 255),
                _ => (tone(&PALE, 2.7 + stains * 0.3), 255),
            },
            Plate::Alarm => match edge {
                0 => (IRON[0], 255),
                1 if is_chipped(0.52) => (tone(&IRON, 1.2 + stains), 255),
                1 => (bevel(&RED, 2.4, 0.7), 255),
                _ => (tone(&RED, 1.5 + stains * 0.5), 255),
            },
            Plate::Braid(trim) => {
                let across = at.x - size.x / 2;
                let colour = match edge {
                    0 => IRON[0],
                    1 => bevel(&BRASS, 2.4, 1.0),
                    _ if let Some(thread) = trim.inlay(across) => thread,
                    _ => tone(&trim.colours(), 2.6 + stains - at.y as f32 * 0.12),
                };
                (colour, 255)
            }
            Plate::Socket => match edge {
                0 => (bevel(&HULL, 1.4, -1.2), 255),
                _ => (tone(&COAL, 1.0 + stains * 0.5), 235),
            },
            Plate::Cap(state) => {
                let (face, thick) = match state {
                    CapState::Ready => (PALE, 2),
                    CapState::Hovered => (LAMPLIGHT, 2),
                    CapState::Down => (LAMPLIGHT, 1),
                    CapState::Dead => (STONE, 2),
                };
                let below = from_end.y;
                match edge {
                    0 => (IRON[0], 255),
                    _ if below <= thick => (tone(&face, 1.1), 255),
                    1 if upper => (tone(&face, 3.4), 255),
                    _ => (tone(&face, 2.6), 255),
                }
            }
            Plate::Mouse { is_right, state } => {
                let (lit, face) = match state {
                    CapState::Ready => (tone(&OCHRE, 3.2), PALE),
                    CapState::Hovered | CapState::Down => (tone(&LAMPLIGHT, 3.4), LAMPLIGHT),
                    CapState::Dead => (tone(&STONE, 3.2), STONE),
                };
                match MOUSE[at.y as usize % MOUSE.len()][at.x as usize % MOUSE_SIZE.x as usize] {
                    b'#' => (IRON[0], 255),
                    b'l' if !is_right => (lit, 255),
                    b'r' if is_right => (lit, 255),
                    b'l' | b'r' => (tone(&face, 1.2), 255),
                    b'o' => (tone(&face, 2.6), 255),
                    _ => (0, 0),
                }
            }
            Plate::Row { lit: false } => (tone(&GLASS, 1.6), if edge == 0 { 0 } else { 110 }),
            Plate::Row { lit: true } => match edge {
                0 => (tone(&OCHRE, 3.2), 255),
                _ => (tone(&OCHRE, 1.0 + stains * 0.4), 255),
            },
        }
    }

    /// Pixels keep their size, so where the node is not a whole number of them, a seam in the
    /// middle takes up the rest.
    fn draw(self, screen: UVec2, zoom: f32) -> Image {
        let size = (screen.as_vec2() / zoom).ceil().as_ivec2();
        let from = Vec2::new(size.x as f32, 0.0);
        let step = match self {
            Plate::Board => Vec2::new(0.026, 0.65),
            _ => Vec2::new(0.11, 0.17),
        };
        let stains = raster::cloud_field(size.as_uvec2(), from, step);
        let small = draw(size.as_uvec2(), |at| {
            self.pixel(at, size, stains[(at.y * size.x + at.x) as usize])
        });
        let small = small.data.unwrap_or_default();
        let (small, _) = small.as_chunks::<4>();
        // Along a side without a seam the graphics card enlarges the pixels just the same.
        let is_even =
            (size.as_vec2() * zoom).cmpeq(screen.as_vec2()) & BVec2::splat(zoom % 1.0 == 0.0);
        let screen = UVec2::select(is_even, size.as_uvec2(), screen);
        let zoom = Vec2::select(is_even, Vec2::ONE, Vec2::splat(zoom));
        let columns = stretched(screen.x, size.x, zoom.x);
        let mut pixels = Vec::with_capacity((screen.x * screen.y * 4) as usize);
        let mut last = None;
        for row in stretched(screen.y, size.y, zoom.y) {
            // On a large screen a page has millions of pixels, and most rows are like the one above.
            if last == Some(row) {
                pixels.extend_from_within(pixels.len() - columns.len() * 4..);
                continue;
            }
            last = Some(row);
            let row = &small[row * size.x as usize..][..size.x as usize];
            pixels.extend(columns.iter().flat_map(|column| row[*column]));
        }
        raster::image(screen.x, screen.y, pixels)
    }
}

/// Which pixel of a side each pixel of the screen shows, counted from the nearer end.
fn stretched(screen: u32, size: i32, zoom: f32) -> Vec<usize> {
    let pixel = |at: u32| {
        let from_end = screen - 1 - at;
        match at < from_end {
            true => (at as f32 / zoom) as i32,
            false => size - 1 - (from_end as f32 / zoom) as i32,
        }
    };
    (0..screen).map(|at| pixel(at) as usize).collect()
}

/// Two by two pixels in each corner, lit from the upper left.
fn rivet(at: IVec2, size: IVec2, inset: i32) -> Option<f32> {
    if size.min_element() < inset * 2 + 6 {
        return None;
    }
    let within = |at: i32, size: i32| [at - inset, at - (size - inset - 2)];
    let column = within(at.x, size.x)
        .into_iter()
        .find(|c| (0..2).contains(c))?;
    let row = within(at.y, size.y)
        .into_iter()
        .find(|r| (0..2).contains(r))?;
    Some(3.4 - (column + row) as f32 * 1.4)
}

pub fn draw(size: UVec2, color: impl Fn(IVec2) -> (u32, u8)) -> Image {
    let mut pixels = Vec::with_capacity((size.x * size.y * 4) as usize);
    for y in 0..size.y as i32 {
        for x in 0..size.x as i32 {
            let (rgb, alpha) = color(IVec2::new(x, y));
            let [_, r, g, b] = rgb.to_be_bytes();
            pixels.extend([r, g, b, alpha]);
        }
    }
    raster::image(size.x, size.y, pixels)
}

/// Runs between layout and drawing, so a plate never shows at the wrong size.
pub fn paint_plates(
    mut images: ResMut<Assets<Image>>,
    mut plates: Query<
        (Entity, &Plate, &ComputedNode, &mut ImageNode),
        Or<(Changed<Plate>, Changed<ComputedNode>)>,
    >,
    in_play: InPlay,
    mut painted: Local<HashMap<(Plate, UVec2, bool), Handle<Image>>>,
) {
    for (entity, plate, computed, mut node) in &mut plates {
        let size = computed.size.round().as_uvec2();
        if size.min_element() == 0 {
            continue;
        }
        let is_fine = in_play.has(entity);
        let image = painted.entry((*plate, size, is_fine)).or_insert_with(|| {
            let zoom = computed.inverse_scale_factor.recip();
            images.add(plate.draw(size, if is_fine { fine(zoom) } else { zoom }))
        });
        if node.image != *image {
            node.image = image.clone();
        }
    }
}

pub const CHAIN_INSET: i32 = 17;
pub const CHAIN_WIDTH: i32 = 7;

/// One repeat of the chain, read upwards from the board.
#[rustfmt::skip]
const CHAIN: [&[u8; CHAIN_WIDTH as usize]; 10] = [
    b"..#+#..",
    b".##=##.",
    b"#++===#",
    b"#+###=#",
    b"#+#.#=#",
    b"#+#.#=#",
    b"#=###=#",
    b"#==+==#",
    b".##+##.",
    b"..#=#..",
];

pub const MOUSE_SIZE: UVec2 = UVec2::new(11, 14);

/// Its left and its right button, and the rest of it.
const MOUSE: [&[u8; 11]; 14] = [
    b"..#######..",
    b".#lll#rrr#.",
    b"#llll#rrrr#",
    b"#llll#rrrr#",
    b"#llll#rrrr#",
    b"#llll#rrrr#",
    b"###########",
    b"#ooooooooo#",
    b"#ooooooooo#",
    b"#ooooooooo#",
    b"#ooooooooo#",
    b"#ooooooooo#",
    b".#ooooooo#.",
    b"..#######..",
];

const ARROW_SIZE: UVec2 = UVec2::splat(9);

/// A small one that points this way, x to the right and y down. It is white, so that it can take any
/// colour.
pub fn arrow(way: IVec2) -> Image {
    let is_inside = |at: IVec2| {
        let at = at - 4;
        let (along, across) = (at.dot(way), at.perp_dot(way).abs());
        match way.x != 0 && way.y != 0 {
            // The corner of a square.
            true => (at * way).max_element() <= 2 && along >= 1,
            false => (-1..=2).contains(&along) && across <= 2 - along,
        }
    };
    draw(ARROW_SIZE, |at| {
        let is_edge = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
            .iter()
            .any(|step| is_inside(at + step));
        match (is_inside(at), is_edge) {
            (true, _) => (0xff_ff_ff, 255),
            (false, true) => (IRON[0], 255),
            _ => (0, 0),
        }
    })
}

pub const MARKER_SIZE: UVec2 = UVec2::new(11, 8);

pub const LANDING_SIZE: UVec2 = UVec2::new(21, 11);

/// A hollow diamond on the floor, edged in iron so it also shows on snow.
pub fn landing() -> Image {
    draw(LANDING_SIZE, |at| {
        let d = (at - LANDING_SIZE.as_ivec2() / 2).abs();
        match d.x + 2 * d.y {
            7 | 8 => (tone(&LAMPLIGHT, 3.0), 255),
            5..=10 => (IRON[0], 220),
            _ => (0, 0),
        }
    })
}

/// An arrow that points down.
pub fn marker() -> Image {
    draw(MARKER_SIZE, |at| {
        let from_middle = (at.x - 5).abs();
        let depth = 6 - from_middle - at.y;
        match depth {
            1.. if from_middle < 5 && at.y > 0 => (tone(&LAMPLIGHT, 3.2 - at.y as f32 * 0.5), 255),
            -1.. => (IRON[0], 255),
            _ => (0, 0),
        }
    })
}

pub const SIGHT_SIZE: UVec2 = UVec2::splat(11);

/// What one aims with while the mouse turns the head. Its dark rim shows on the snow.
pub fn sight() -> Image {
    draw(SIGHT_SIZE, |at| {
        let from_middle = (at - 5).abs();
        let (across, along) = (from_middle.min_element(), from_middle.max_element());
        match (across, along) {
            (0, 0 | 3..=4) => (LAMPLIGHT[4], 255),
            (0 | 1, 0..=5) => (IRON[0], 170),
            _ => (0, 0),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_keeps_its_pixels_and_puts_the_seam_in_the_middle() {
        // Three pixels of the screen for each, and one that is left over.
        assert_eq!(stretched(10, 4, 3.0), [0, 0, 0, 1, 1, 2, 2, 3, 3, 3]);
        // A side of 99 has no seam, so it stays small.
        for (screen, drawn) in [
            (UVec2::new(99, 69), UVec2::new(33, 23)),
            (UVec2::new(99, 70), UVec2::new(33, 70)),
            (UVec2::new(100, 70), UVec2::new(100, 70)),
        ] {
            assert_eq!(Plate::Page.draw(screen, 3.0).size(), drawn);
        }
    }

    #[test]
    fn a_field_of_clouds_is_the_same_as_each_cloud() {
        let (size, from, step) = (
            UVec2::new(60, 40),
            Vec2::new(60.0, 0.0),
            Vec2::new(0.11, 0.17),
        );
        for (index, cloud) in raster::cloud_field(size, from, step)
            .into_iter()
            .enumerate()
        {
            let at = UVec2::new(index as u32 % size.x, index as u32 / size.x);
            let place = from + at.as_vec2() * step;
            assert_eq!(cloud, clouds(place.x, place.y), "{at}");
        }
    }
}
