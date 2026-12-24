//! A tunnel: brick walls with ribs, and the mountain it goes through. The near half of the mountain is
//! cut away, like the walls of the cars.

use super::{
    district::Part,
    palette::*,
    raster::{Material, Model, Texture, plain, textured},
};

/// Length of one piece, in tiles.
pub const PIECE: f32 = 8.0;
/// From the middle of the track to a wall, in tiles.
pub const HALF: f32 = 4.4;
const HIGH: f32 = 84.0;
const TOP: f32 = 128.0;
const DEEP: f32 = 150.0;

const BRICKS: Material = textured(BRICK, Texture::Bricks).grimy(1.0);
const RIB: Material = plain(STONE).grimy(1.0);
const ROCK: Material = plain(STONE).grimy(0.9).snowed(0.0);
const SNOWED_ROCK: Material = plain(STONE).grimy(0.9).snowed(0.8);
const DRIFTED: Material = textured(SNOW, Texture::Snow);

/// The place of the model is at the foot of the wall, which faces the track.
pub fn wall(kind: u8) -> Model {
    let half = PIECE * 8.0;
    let mut model = Model::new()
        .cuboid([-10.0, -half, 0.0], [0.0, half, HIGH], BRICKS)
        .cuboid([-DEEP, -half, 0.0], [-10.0, half, TOP], SNOWED_ROCK)
        .cuboid([-10.0, -half, HIGH], [2.0, half, HIGH + 6.0], RIB)
        .cuboid([0.0, -half, 0.0], [5.0, half, 5.0], RIB)
        .cylinder(
            [3.0, -half, 58.0],
            1,
            1.8,
            half * 2.0,
            plain(RUST).grimy(1.0),
        )
        .cylinder([2.6, -half, 52.0], 1, 0.9, half * 2.0, plain(COAL));
    for y in [-half + 16.0, 16.0] {
        model = model.cuboid([0.0, y - 5.0, 0.0], [4.0, y + 5.0, HIGH], RIB);
    }
    if kind == 1 {
        // A niche to stand in when a train comes.
        model = model
            .cuboid([0.0, -20.0, 5.0], [0.6, -4.0, 40.0], plain(COAL))
            .cuboid([0.0, -22.0, 40.0], [2.4, -2.0, 44.0], RIB);
    }
    let mut rng = fastrand::Rng::with_seed(40 + u64::from(kind));
    for _ in 0..7 {
        let x = -20.0 - rng.f32() * (DEEP - 40.0);
        let y = (rng.f32() - 0.5) * half * 1.5;
        let wide = 16.0 + rng.f32() * 20.0;
        model = model.ellipsoid(
            [x, y, TOP - 4.0],
            [wide, wide, 10.0 + rng.f32() * 16.0],
            DRIFTED,
        );
    }
    model
}

/// What is left of the near side: the foot of the wall, and the mountain cut off at the same height.
pub fn edge() -> Model {
    let half = PIECE * 8.0;
    Model::new()
        .cuboid([0.0, -half, 0.0], [9.0, half, 15.0], BRICKS)
        .cuboid([-1.0, -half, 13.0], [10.0, half, 16.0], RIB)
        .cuboid([10.0, -half, 0.0], [190.0, half, 14.0], ROCK)
}

pub fn mouth(part: Part) -> Model {
    let face = 9.0;
    let block = |model: Model, from: f32, to: f32| {
        // Dressed stone in courses.
        (0..6).fold(model, |model, course| {
            let z = course as f32 * 16.0;
            let out = if course % 2 == 0 { 2.0 } else { 0.0 };
            model.cuboid(
                [from, -4.0, z],
                [to, face + out, z + 15.0],
                plain(PANEL).grimy(1.0),
            )
        })
    };
    match part {
        Part::FarLeg => block(Model::new(), -22.0, 3.0)
            .cuboid([-DEEP, -4.0, 0.0], [-22.0, 4.0, TOP + 4.0], SNOWED_ROCK)
            .ellipsoid([-50.0, 8.0, 0.0], [36.0, 14.0, 60.0], DRIFTED)
            .ellipsoid([-96.0, 6.0, 0.0], [44.0, 12.0, 88.0], DRIFTED),
        Part::NearLeg => block(Model::new(), -3.0, 20.0)
            .cuboid([20.0, -4.0, 0.0], [44.0, 4.0, 60.0], SNOWED_ROCK)
            .ellipsoid([38.0, 6.0, 0.0], [26.0, 14.0, 50.0], DRIFTED)
            .ellipsoid([90.0, 2.0, 0.0], [60.0, 14.0, 20.0], DRIFTED),
        Part::Span => {
            let half = HALF * 16.0;
            let mut model = Model::new()
                .cuboid(
                    [-half - 22.0, -4.0, HIGH + 8.0],
                    [half + 20.0, face, HIGH + 34.0],
                    plain(PANEL).grimy(1.0),
                )
                .cuboid(
                    [-half - 25.0, -5.0, HIGH + 34.0],
                    [half + 23.0, face + 3.0, HIGH + 40.0],
                    plain(STONE).snowed(0.9),
                )
                .cuboid(
                    [-10.0, face, HIGH + 6.0],
                    [10.0, face + 3.0, HIGH + 30.0],
                    plain(OCHRE).grimy(1.0),
                );
            for step in -5..=5 {
                let x = step as f32 * 13.0;
                let lift = 10.0 - (x / half).powi(2) * 10.0;
                model = model.cuboid(
                    [x - 6.0, -4.0, HIGH - 8.0 + lift],
                    [x + 6.0, face + 1.6, HIGH + 9.0],
                    plain(PANEL).grimy(1.0),
                );
            }
            model
        }
    }
}
