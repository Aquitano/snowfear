//! Plates, key caps and the marker, drawn pixel by pixel at the size they are shown.

use bevy::{platform::collections::HashMap, prelude::*};

use crate::art::{
    palette::*,
    raster::{self, Ramp, clouds, tone},
};

/// What a node is made of.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Plate {
    /// Riveted steel, for instruments.
    Steel,
    /// Dark enamel with a pale line around it, for pages.
    Page,
    /// Dark enamel, for lines of text.
    Note,
    /// White enamel, like the signs on a platform.
    Sign,
    Ticket,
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
    fn pixel(self, at: IVec2, size: IVec2) -> (u32, u8) {
        let from_end = size - 1 - at;
        let edge = at.min_element().min(from_end.min_element());
        let cut_corner = at.min(from_end).element_sum() == 0;
        if cut_corner && !matches!(self, Plate::Mouse { .. }) {
            return (0, 0);
        }
        let upper = at.min_element() <= from_end.min_element();
        let point = at.as_vec2();
        let stains = || clouds(point.x * 0.11 + size.x as f32, point.y * 0.17);
        // Most pixels lie inside, and nobody asks there.
        let is_chipped = |hold: f32| {
            let flakes = clouds(point.x * 0.31 + size.x as f32 * 1.7, point.y * 0.33);
            flakes - edge.min(5) as f32 * 0.05 > hold
        };
        let bevel = |ramp: &Ramp, level: f32, step: f32| {
            tone(ramp, if upper { level + step } else { level - step })
        };
        match self {
            Plate::Steel => match edge {
                0 => (IRON[0], 255),
                1 => (bevel(&HULL, 2.0, 0.9), 255),
                _ => match rivet(at, size, 3) {
                    Some(level) => (tone(&HULL, level), 255),
                    None if is_chipped(0.62) => (tone(&RUST, 0.6 + stains()), 245),
                    None => (tone(&HULL, 0.7 + stains() * 0.8), 235),
                },
            },
            Plate::Page => match edge {
                0 => (IRON[0], 255),
                1 => (bevel(&HULL, 2.4, 0.9), 255),
                2 | 3 => (tone(&HULL, 1.7), 255),
                4 => (bevel(&HULL, 0.7, -0.6), 255),
                _ => match rivet(at, size, 7) {
                    Some(level) => (tone(&HULL, level), 255),
                    None if edge == 6 && !is_chipped(0.36) => (tone(&LINEN, 1.5), 255),
                    None => (tone(&GLASS, 0.5 + stains() * 0.7), 246),
                },
            },
            Plate::Note => match edge {
                0 => (IRON[0], 255),
                1 => (bevel(&HULL, 1.8, 0.5), 255),
                _ => (tone(&GLASS, 0.5 + stains() * 0.7), 240),
            },
            Plate::Sign => match edge {
                0 => (IRON[0], 255),
                _ if is_chipped(0.56) => (tone(&RUST, 0.7 + stains() * 1.2), 255),
                1 => (bevel(&PALE, 2.6, 0.5), 255),
                _ => (tone(&PALE, 2.5 + stains() * 0.6), 255),
            },
            Plate::Ticket => {
                let along = from_end.y.min(at.y);
                let is_punched = at.x <= 1 && along % 4 == 1;
                match edge {
                    _ if is_punched => (0, 0),
                    0 => (tone(&PAPER, 0.8), 255),
                    _ => (tone(&PAPER, 1.9 + stains() * 0.7), 250),
                }
            }
            Plate::Socket => match edge {
                0 => (bevel(&HULL, 1.4, -1.2), 255),
                _ => (tone(&COAL, 1.0 + stains() * 0.5), 235),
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
                _ => (tone(&OCHRE, 1.0 + stains() * 0.4), 255),
            },
        }
    }

    /// Pixels keep their size, so where the node is not a whole number of them, a seam in the
    /// middle takes up the rest.
    fn draw(self, screen: UVec2, zoom: f32) -> Image {
        let size = (screen.as_vec2() / zoom).ceil().as_ivec2();
        let small = if matches!(self, Self::Page) && size.min_element() > 18 {
            page(size)
        } else {
            draw(size.as_uvec2(), |at| self.pixel(at, size))
        };
        // ImageNode stretches with the game's nearest sampler. Where every pixel
        // gets the same number of copies it can do all the work on that axis.
        let extent = |screen: u32, side: i32| {
            if zoom.fract() == 0.0 && side as f32 * zoom == screen as f32 {
                side as u32
            } else {
                screen
            }
        };
        let width = extent(screen.x, size.x);
        let height = extent(screen.y, size.y);
        if UVec2::new(width, height) == size.as_uvec2() {
            return small;
        }
        let small = small.data.unwrap_or_default();
        let (small, _) = small.as_chunks::<4>();
        let columns = stretched(width, size.x, zoom);
        let mut pixels = Vec::with_capacity((width * height * 4) as usize);
        let mut last = None;
        for row in stretched(height, size.y, zoom) {
            // On a large screen a page has millions of pixels, and most rows are like the one above.
            if last == Some(row) {
                pixels.extend_from_within(pixels.len() - columns.len() * 4..);
                continue;
            }
            last = Some(row);
            let row = &small[row * size.x as usize..][..size.x as usize];
            pixels.extend(columns.iter().flat_map(|column| row[*column]));
        }
        raster::image(width, height, pixels)
    }
}

/// Only the frame and its rivets need individual attention. The rest is glass
/// with just a few tones, even on the largest page.
fn page(size: IVec2) -> Image {
    let stains = raster::cloud_field(
        size.as_uvec2(),
        Vec2::new(size.x as f32, 0.0),
        Vec2::new(0.11, 0.17),
    );
    let glass: [u32; 5] = std::array::from_fn(|i| tone(&GLASS, i as f32 / 3.0));
    draw(size.as_uvec2(), |at| {
        if at.min(size - 1 - at).min_element() < 9 {
            return Plate::Page.pixel(at, size);
        }
        let stain = stains[(at.y * size.x + at.x) as usize];
        let level = 0.5 + stain * 0.7;
        (glass[(level * 3.0).round() as usize], 246)
    })
}

/// Which pixel of a side each pixel of the screen shows, counted from the nearer end.
fn stretched(screen: u32, size: i32, zoom: f32) -> Vec<usize> {
    if screen == size as u32 {
        return (0..screen as usize).collect();
    }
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
        (&Plate, &ComputedNode, &mut ImageNode),
        Or<(Changed<Plate>, Changed<ComputedNode>)>,
    >,
    mut painted: Local<HashMap<(Plate, UVec2), Handle<Image>>>,
) {
    for (plate, computed, mut node) in &mut plates {
        let size = computed.size.round().as_uvec2();
        if size.min_element() == 0 {
            continue;
        }
        let image = painted
            .entry((*plate, size))
            .or_insert_with(|| images.add(plate.draw(size, computed.inverse_scale_factor.recip())));
        if node.image != *image {
            node.image = image.clone();
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_keeps_its_pixels_and_puts_the_seam_in_the_middle() {
        // Three pixels of the screen for each, and one that is left over.
        assert_eq!(stretched(10, 4, 3.0), [0, 0, 0, 1, 1, 2, 2, 3, 3, 3]);
        for (width, height) in [(99, 69), (99, 70), (100, 69), (100, 70)] {
            let screen = UVec2::new(width, height);
            let image = Plate::Page.draw(screen, 3.0);
            let expected = UVec2::new(
                if width == 99 { 33 } else { 100 },
                if height == 69 { 23 } else { 70 },
            );
            assert_eq!(image.size(), expected);
            let pixels = image.data.unwrap();
            let size = (screen.as_vec2() / 3.0).ceil().as_ivec2();
            let columns = stretched(width, size.x, 3.0);
            let rows = stretched(height, size.y, 3.0);
            for (y, row) in rows.iter().enumerate() {
                for (x, column) in columns.iter().enumerate() {
                    let at = IVec2::new(*column as i32, *row as i32);
                    let (color, alpha) = Plate::Page.pixel(at, size);
                    let [_, r, g, b] = color.to_be_bytes();
                    let offset = (y * expected.y as usize / height as usize * expected.x as usize
                        + x * expected.x as usize / width as usize)
                        * 4;
                    assert_eq!(pixels[offset..offset + 4], [r, g, b, alpha]);
                }
            }
        }
    }
}
