//! The bridge on the way to the plant, and the gorge under it.

use bevy::prelude::*;

use super::{
    TO_RAIL,
    palette::*,
    raster::{
        self, Material, Model, Seen, Texture, clouds, cut, mix, noise, plain, smooth_noise,
        textured, tone,
    },
    wilds::DRIFTED,
};

/// Length of one piece of the bridge, and of the gorge along the line, in tiles.
pub const DECK: f32 = 4.0;
pub const GORGE: f32 = 32.0;
/// How deep it is, in pixels.
pub const DEEP: f32 = 288.0;
/// How far the chord below the deck hangs under the rails.
pub const HANGS: f32 = 56.0;
/// Walls that differ. The first one carries the end of the bridge.
pub const WALLS: u8 = 3;
/// How far the snow hangs over the near edge, in tiles.
pub const LIP: f32 = 2.0;
/// Length of a piece of the gorge across the line, in pixels.
const PIECE: f32 = 256.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    Deck,
    /// Its side above the rails. One sees the one behind the train.
    Girder,
    /// What holds it up under the rails.
    Truss,
    Pier,
    /// These two again on their way down. They pass behind the near edge, so they count as low.
    FallingDeck,
    FallingGirder,
    /// The rock that one looks at from above, and the one across from it.
    Wall(u8),
    NearWall,
    Floor,
    Lip,
}

impl Part {
    pub fn models() -> impl Iterator<Item = (Self, Model)> {
        let bridge = [
            (Self::Deck, deck()),
            (Self::Girder, girder()),
            (Self::Truss, truss()),
            (Self::Pier, pier()),
            (Self::FallingDeck, deck()),
            (Self::FallingGirder, girder()),
            (Self::NearWall, wall(1).turned_around()),
        ];
        let walls = (0..WALLS).map(|kind| (Self::Wall(kind), wall(kind)));
        bridge.into_iter().chain(walls)
    }

    /// Whether it stands high enough to throw a shadow.
    pub fn stands(self) -> bool {
        matches!(self, Self::Deck | Self::Girder)
    }

    /// Whatever lies in the gorge has no height in the picture, or it would cover the train. The light pass
    /// finds out by itself how deep it is: 0 is the gorge, and 1 what hangs in it.
    pub fn draw(self, model: &Model) -> (Image, Vec2) {
        let sunk = |from: f32, height: u8| {
            model.draw_as(move |z, color| {
                let [red, green, blue] = far_down(color, from + z);
                [red, green, blue, 255 - height]
            })
        };
        match self {
            Self::FallingDeck | Self::FallingGirder => sunk(DEEP, 1),
            Self::Truss => sunk(DEEP - HANGS, 1),
            Self::Pier => sunk(0.0, 1),
            Self::Wall(_) => sunk(0.0, 0),
            // It is turned away from whoever looks from above.
            Self::NearWall => (raster::image(1, 1, vec![0; 4]), Vec2::ZERO),
            // Never as low as what hangs below it.
            _ => model.draw_as(|z, [red, green, blue]| {
                [red, green, blue, 255 - z.round().clamp(2.0, 190.0) as u8]
            }),
        }
    }

    /// What lies flat.
    pub fn paint(self, seen: Seen) -> Option<(Image, Vec2)> {
        Some(match self {
            Self::Floor => raster::ground(seen, PIECE, GORGE * 16.0, |x, y| {
                let color = floor(x, y);
                if seen == Seen::FromAbove {
                    return Some(color);
                }
                let [_, red, green, blue] = color.to_be_bytes();
                let [red, green, blue] = far_down([red, green, blue], 0.0);
                Some(u32::from_be_bytes([0, red, green, blue]))
            }),
            Self::Lip => raster::ground(seen, PIECE, LIP * 16.0, lip),
            _ => return None,
        })
    }
}

/// The deeper something lies, the less light gets there and the more air is before it.
fn far_down(color: [u8; 3], height: f32) -> [u8; 3] {
    const AIR: [f32; 3] = [30.0, 46.0, 66.0];
    let up = (height / DEEP).clamp(0.0, 1.0);
    let up = (up * 14.0).round() / 14.0;
    let (light, air) = (0.2 + 0.8 * up.powf(1.3), 0.45 * (1.0 - up).powi(2));
    let part = |index: usize| {
        let lit = f32::from(color[index]) * light;
        lit.lerp(AIR[index], air) as u8
    };
    [part(0), part(1), part(2)]
}

/// Red lead, where the rust has left some.
const PAINT: Material = textured(RUST, Texture::Flaking(RED)).grimy(0.8).snowed(0.2);
const CAPPED: Material = textured(RUST, Texture::Flaking(RED))
    .grimy(0.8)
    .snowed(0.95);
/// The storm has blown snow against the steel, so one sees it at night.
const BLOWN: [f32; 3] = [0.2, 0.32, 0.9];

/// One looks through between the sleepers.
fn deck() -> Model {
    let half = DECK * 8.0;
    let wood = plain(DARK_WOOD).grimy(1.0).snowed(0.4);
    let mut model = Model::new();
    for x in [-56.0, 50.0] {
        model = model.cuboid([x, -half, 0.0], [x + 6.0, half, 9.0], CAPPED);
    }
    for index in 0..4 {
        let y = index as f32 * 16.0 - half;
        model = model.cuboid([-50.0, y + 2.0, 0.0], [50.0, y + 10.0, 3.0], wood);
    }
    for x in [-TO_RAIL, TO_RAIL] {
        model = model.cuboid([x - 2.0, -half, 3.0], [x + 1.5, half, 5.0], plain(IRON));
    }
    // Boards for whoever had to walk over it.
    model.cuboid([38.0, -half, 3.0], [48.0, half, 4.5], wood)
}

/// Two chords, and what holds them apart.
fn frame(
    mut model: Model,
    x: f32,
    [low, high]: [f32; 2],
    thick: f32,
    [paint, top]: [Material; 2],
) -> Model {
    let half = DECK * 8.0;
    model = model
        .cuboid(
            [x - thick, -half, low],
            [x + thick, half, low + thick * 1.6],
            paint,
        )
        .cuboid(
            [x - thick, -half, high - thick * 2.0],
            [x + thick, half, high],
            top,
        );
    let (low, high) = (low + thick, high - thick);
    model
        .cuboid(
            [x - thick, -half, low],
            [x + thick, -half + thick * 1.8, high],
            paint,
        )
        .capsule([x, -half, low], [x, 0.0, high], thick * 0.7, paint)
        .capsule([x, 0.0, high], [x, half, low], thick * 0.7, paint)
        .cuboid(
            [x - 1.5, -1.5, low],
            [x + 1.5, 1.5, high],
            plain(IRON).grimy(0.8),
        )
}

fn girder() -> Model {
    let [paint, top] = [PAINT, CAPPED].map(|it| it.frosted_from(BLOWN));
    frame(Model::new(), 0.0, [0.0, 112.0], 4.0, [paint, top])
}

fn truss() -> Model {
    let half = DECK * 8.0;
    let mut model = Model::new();
    for x in [-50.0, 50.0] {
        model = frame(model, x, [0.0, HANGS], 3.0, [PAINT.frosted_from(BLOWN); 2]);
    }
    model
        .cuboid([-50.0, -half, 0.0], [50.0, -half + 4.0, 4.0], PAINT)
        .capsule([-50.0, -half, 2.0], [50.0, half, 2.0], 1.6, PAINT)
}

/// Four legs that stand wider the deeper they go.
fn pier() -> Model {
    const STOREYS: u8 = 5;
    let high = DEEP - HANGS;
    let leg = |x: f32, y: f32, z: f32| {
        let wider = 1.0 + 0.5 * (1.0 - z / high);
        Vec3::new(x * 50.0 * wider, y * 15.0 * wider, z)
    };
    let mut model = Model::new();
    for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let foot = leg(x, y, 0.0);
        model = model.capsule(foot, leg(x, y, high), 3.6, PAINT).cuboid(
            [foot.x - 10.0, foot.y - 10.0, 0.0],
            [foot.x + 10.0, foot.y + 10.0, 12.0],
            plain(PANEL).grimy(1.0).snowed(0.6),
        );
    }
    for storey in 0..STOREYS {
        let [low, top] =
            [storey, storey + 1].map(|it| high * f32::from(it) / f32::from(STOREYS) - 1.0);
        for side in [-1.0, 1.0] {
            model = model
                .capsule(leg(-1.0, side, top), leg(1.0, side, top), 2.4, CAPPED)
                .capsule(leg(-1.0, side, low), leg(1.0, side, top), 1.5, PAINT)
                .capsule(leg(1.0, side, low), leg(-1.0, side, top), 1.5, PAINT)
                .capsule(leg(side, -1.0, top), leg(side, 1.0, top), 2.0, PAINT)
                .capsule(leg(side, -1.0, low), leg(side, 1.0, top), 1.3, PAINT);
        }
    }
    model
}

/// Rock in steps, each of which stands further out than the one above it, with snow on every one. Its place
/// is at the foot of the wall, which faces along the line.
fn wall(kind: u8) -> Model {
    const STEPS: [f32; 6] = [84.0, 62.0, 46.0, 32.0, 20.0, 9.0];
    let high = DEEP / STEPS.len() as f32;
    let mut rng = fastrand::Rng::with_seed(70 + u64::from(kind));
    let rock = plain(STONE).grimy(1.0).snowed(0.8);
    let mut model = Model::new().cuboid([0.0, -24.0, 0.0], [PIECE, 2.0, DEEP], rock);
    for (step, out) in STEPS.into_iter().enumerate() {
        let is_edge = step == STEPS.len() - 1;
        let mut x = 0.0;
        while x < PIECE {
            let wide = 20.0 + rng.f32() * 34.0;
            let end = if x + wide > PIECE - 18.0 {
                PIECE
            } else {
                x + wide
            };
            let out = (out + (rng.f32() - 0.4) * 30.0).max(4.0);
            let top = match is_edge {
                true => DEEP + rng.f32() * 3.0,
                false => (step as f32 + 1.0) * high + (rng.f32() - 0.5) * 36.0,
            };
            let low = (step as f32 * high - 24.0).max(0.0);
            // Its upper edge has crumbled away, and one of the upright ones.
            let chips = 5.0 + rng.f32() * 12.0;
            let cuts = [
                cut([0.0, 1.0, 0.8], [0.0, out, top - chips]),
                cut([1.0, 0.6, 0.0], [end, out - chips, 0.0]),
                cut([-1.0, 0.9, 0.2], [x, out - chips * 0.6, top - high]),
            ];
            let rock = rock.stained_from(rng.f32() * 300.0);
            model = model.carved([x, -4.0, low], [end, out, top], &cuts, rock);
            x = end;
        }
    }
    for _ in 0..7 {
        let at = Vec3::new(rng.f32() * PIECE, 92.0 + rng.f32() * 26.0, 2.0);
        let size = 8.0 + rng.f32() * 16.0;
        model = model.ellipsoid(at, [size, size * 0.8, size * 0.8], rock);
    }
    for _ in 0..4 {
        // Snow that has slid down over the edge.
        let x = 24.0 + rng.f32() * (PIECE - 48.0);
        let wide = 14.0 + rng.f32() * 18.0;
        model = model.ellipsoid([x, 6.0, DEEP - 4.0], [wide, 14.0, 9.0], DRIFTED);
    }
    if kind == 0 {
        // Dressed stone in courses, right under the track.
        for course in 0..7 {
            let z = DEEP - 4.0 - (course as f32 + 1.0) * 20.0;
            let out = 30.0 + course as f32 * 2.0;
            model = model.cuboid(
                [32.0 - 62.0, -4.0, z],
                [32.0 + 62.0, out, z + 19.0],
                plain(PANEL).grimy(1.0).snowed(0.2),
            );
        }
    }
    model
}

/// A frozen river, and the tops of the woods on its banks. It repeats every piece.
fn floor(x: f32, y: f32) -> u32 {
    let around = x / PIECE * std::f32::consts::TAU;
    let from_river = (y - 176.0 - around.sin() * 22.0 - (around * 2.0).cos() * 9.0).abs();
    let grit = noise(x as i32, y as i32);
    let drift = clouds(x.min(PIECE - x) / 30.0, y / 18.0);
    if from_river < 30.0 {
        let crack = (smooth_noise(x.min(PIECE - x) / 9.0, y / 5.0) - 0.5).abs() < 0.04;
        return tone(&ICE, if crack { 1.4 } else { 2.3 } + drift * 1.5);
    }
    if from_river < 36.0 {
        return tone(&SNOW, 3.6);
    }
    let is_wood = smooth_noise(x.min(PIECE - x) / 22.0 + 7.0, y / 15.0) > 0.52;
    match is_wood && grit > 0.55 {
        true => tone(&NEEDLES, grit * 2.0),
        false => tone(&SNOW, 1.3 + drift * 1.8),
    }
}

/// The snow on the near edge has broken off here and there.
fn lip(x: f32, y: f32) -> Option<u32> {
    let around = x.min(PIECE - x);
    let edge = smooth_noise(around / 26.0, 3.0) * 20.0 + smooth_noise(around / 6.0, 8.0) * 7.0;
    let inside = y - edge;
    let level = 1.9 + clouds(around / 30.0, y / 14.0) * 1.3;
    match inside {
        ..0.0 => None,
        0.0..2.0 => Some(mix(tone(&SNOW, 3.6), tone(&STONE, 2.0), 0.2)),
        _ => Some(tone(&SNOW, level)),
    }
}
