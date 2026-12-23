//! What stands in the snow: trees, masts, wrecks and ruins.

use bevy::prelude::*;

use super::{
    Ruin,
    palette::*,
    raster::{Material, Model, Texture, cut, plain, textured},
};

const DRIFTED: Material = textured(SNOW, Texture::Snow);
const CONCRETE: Material = plain(STONE).grimy(0.9).snowed(0.35);
const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.55).snowed(0.25);

/// A mound that hides where something meets the ground.
fn banked(model: Model, half: [f32; 2]) -> Model {
    let [x, y] = half;
    model
        .ellipsoid([x * 0.7, y * 0.3, 0.0], [x * 0.7, y * 0.9, 6.0], DRIFTED)
        .ellipsoid([-x * 0.1, y * 0.8, 0.0], [x, y * 0.5, 7.0], DRIFTED)
}

/// Every seed grows a different tree. Seed 3 is dead.
pub fn conifer(seed: u8) -> Model {
    let mut rng = fastrand::Rng::with_seed(seed as u64 * 7 + 3);
    let is_dead = seed == 3;
    let height = [104.0, 86.0, 122.0, 92.0][seed as usize];
    let lean = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * 7.0;
    let trunk = |z: f32| (lean * (z / height)).extend(z);
    let bark = plain(DARK_WOOD).grimy(0.8).snowed(0.35);
    let mut model = Model::new()
        .capsule(trunk(0.0), trunk(height * 0.6), 2.2, bark)
        .capsule(trunk(height * 0.6), trunk(height), 1.1, bark);
    let whorls = if is_dead { 9 } else { 15 };
    for whorl in 0..whorls {
        let share = whorl as f32 / whorls as f32;
        let z = height * (0.14 + share * 0.84);
        let reach = 19.0 * (1.0 - share).powf(0.8) + 2.5;
        let turn = rng.f32() * std::f32::consts::TAU;
        let count = if is_dead { 2 } else { 6 };
        for branch in 0..count {
            if rng.f32() < 0.14 {
                continue;
            }
            let angle = turn + branch as f32 / count as f32 * std::f32::consts::TAU;
            let length = reach * (0.65 + rng.f32() * 0.5);
            let droop = if is_dead { 0.1 } else { 0.42 };
            let out = Vec2::from_angle(angle) * length;
            let from = trunk(z);
            let to = from + out.extend(-length * droop);
            if is_dead {
                model = model.capsule(from, to * Vec3::new(0.7, 0.7, 1.0), 0.7, bark);
                continue;
            }
            let thick = 1.2 + reach * 0.13;
            model = model.capsule(from, to, thick, plain(NEEDLES).grimy(1.0));
            if rng.f32() < 0.72 {
                let lift = Vec3::Z * (thick * 0.55);
                model = model.capsule(
                    from.lerp(to, 0.35) + lift,
                    to + lift,
                    thick * 0.75,
                    plain(SNOW).grimy(0.7),
                );
            }
        }
    }
    banked(model, [9.0, 8.0]).shadow([0.0, 0.0], [17.0, 17.0])
}

/// A mast of the dead overhead line, with the wires to the next one.
pub fn mast(spacing: f32) -> Model {
    let height = 112.0;
    let mut model = Model::new();
    for (x, y) in [(-3.0, -3.0), (3.0, -3.0), (-3.0, 3.0), (3.0, 3.0)] {
        model = model.capsule([x, y, 0.0], [x * 0.5, y * 0.5, height], 0.8, STEEL);
    }
    for step in 0..9 {
        let z = step as f32 * 12.0;
        let side = if step % 2 == 0 { 1.0 } else { -1.0 };
        model = model
            .capsule(
                [2.6, -2.6 * side, z],
                [2.4, 2.4 * side, z + 12.0],
                0.5,
                STEEL,
            )
            .capsule(
                [-2.6 * side, 2.6, z],
                [2.4 * side, 2.4, z + 12.0],
                0.5,
                STEEL,
            );
    }
    model = model
        .capsule([0.0, 0.0, 100.0], [30.0, 0.0, 106.0], 1.0, STEEL)
        .capsule([0.0, 0.0, 110.0], [30.0, 0.0, 106.0], 0.6, STEEL)
        .cylinder([26.0, 0.0, 98.0], 2, 1.6, 7.0, plain(RUST))
        .cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 5.0], CONCRETE);
    for (x, z) in [(26.0, 97.0), (0.0, 111.0)] {
        for part in 0..8 {
            let sag = |share: f32| z - 26.0 * share * (1.0 - share);
            let (from, to) = (part as f32 / 8.0, (part + 1) as f32 / 8.0);
            model = model.capsule(
                [x, from * spacing, sag(from)],
                [x, to * spacing, sag(to)],
                0.45,
                plain(COAL),
            );
        }
    }
    banked(model, [8.0, 8.0])
}

pub fn drift(large: bool) -> Model {
    let size = if large { 2.1 } else { 1.0 };
    Model::new()
        .ellipsoid(
            [0.0, 0.0, -2.0],
            [13.0 * size, 24.0 * size, 11.0 * size.sqrt()],
            DRIFTED,
        )
        .ellipsoid(
            [9.0 * size, 12.0 * size, -2.0],
            [10.0 * size, 19.0 * size, 7.0],
            DRIFTED,
        )
        .ellipsoid(
            [-8.0 * size, -14.0 * size, -2.0],
            [9.0 * size, 17.0 * size, 6.0],
            DRIFTED,
        )
}

/// Broken concrete with the steel still in it.
pub fn rubble() -> Model {
    let slab = plain(STONE).grimy(0.9).snowed(0.5);
    let bar = plain(RUST).grimy(0.4);
    let model = Model::new()
        .carved(
            [-11.0, -9.0, 0.0],
            [7.0, 8.0, 15.0],
            &[
                cut([0.5, 0.2, 1.0], [0.0, 0.0, 11.0]),
                cut([1.0, 0.5, 0.2], [5.0, 3.0, 4.0]),
            ],
            slab,
        )
        .carved(
            [-2.0, -2.0, 0.0],
            [12.0, 12.0, 9.0],
            &[cut([-0.3, 0.5, 1.0], [4.0, 4.0, 6.0])],
            slab,
        )
        .capsule([-6.0, 2.0, 9.0], [-9.0, 7.0, 24.0], 0.6, bar)
        .capsule([-2.0, -4.0, 9.0], [4.0, -7.0, 22.0], 0.6, bar)
        .capsule([4.0, -7.0, 22.0], [8.0, -5.0, 19.0], 0.6, bar);
    banked(model, [11.0, 11.0]).shadow([0.0, 0.0], [15.0, 15.0])
}

pub fn boulder() -> Model {
    let rock = plain(STONE).grimy(1.0).snowed(0.62);
    let model = Model::new().carved(
        [-10.0, -10.0, 0.0],
        [10.0, 11.0, 19.0],
        &[
            cut([1.0, 0.3, 0.6], [7.0, 0.0, 9.0]),
            cut([0.2, 1.0, 0.7], [0.0, 7.0, 9.0]),
            cut([-0.5, 0.2, 1.0], [-4.0, 0.0, 15.0]),
            cut([0.6, -0.4, 1.0], [2.0, -2.0, 16.0]),
        ],
        rock,
    );
    banked(model, [10.0, 10.0]).shadow([0.0, 0.0], [14.0, 14.0])
}

/// A tracked snow vehicle nobody came back for.
pub fn vehicle() -> Model {
    let body = textured(OCHRE, Texture::Flaking(RUST))
        .grimy(1.0)
        .snowed(0.55);
    let glass = plain(GLASS).snowed(0.4);
    let model = Model::new()
        .carved(
            [-15.0, -30.0, 0.0],
            [15.0, 30.0, 12.0],
            &[cut([0.0, 1.0, -0.6], [0.0, 30.0, 8.0])],
            textured(RUBBER, Texture::Folds(3.0)).snowed(0.5),
        )
        .cuboid([-13.0, -28.0, 12.0], [13.0, 26.0, 22.0], body)
        .carved(
            [-12.0, -12.0, 22.0],
            [12.0, 20.0, 38.0],
            &[
                cut([0.0, 1.0, 0.5], [0.0, 20.0, 24.0]),
                cut([1.0, 0.0, 0.3], [12.0, 0.0, 24.0]),
            ],
            body,
        )
        .cuboid([10.0, -8.0, 26.0], [12.4, 3.0, 34.0], glass)
        .cuboid([10.0, 6.0, 26.0], [12.4, 14.0, 34.0], glass)
        .cuboid([-9.0, -27.0, 22.0], [9.0, -13.0, 27.0], STEEL.snowed(0.7))
        .capsule([-10.0, -10.0, 38.0], [-12.0, -12.0, 58.0], 0.6, STEEL);
    banked(model, [18.0, 30.0]).shadow([0.0, 0.0], [21.0, 36.0])
}

/// Freight boxes, some half sunk.
pub fn container(paint: u8) -> Model {
    let ramp = [TEAL, RED, IRON][paint as usize];
    let sunk = [0.0, 9.0, 3.0][paint as usize];
    let side = textured(ramp, Texture::Folds(5.0))
        .grimy(1.0)
        .rusty(0.7)
        .snowed(0.3);
    let frame = plain(ramp).grimy(1.0).rusty(0.8);
    let top = 38.0 - sunk;
    let model = Model::new()
        .cuboid([-16.0, -40.0, 0.0], [16.0, 40.0, top - 1.0], side)
        .cuboid(
            [-17.0, -41.0, top - 3.0],
            [17.0, 41.0, top],
            frame.snowed(0.9),
        )
        .cuboid([14.0, 38.0, 0.0], [17.0, 41.0, top], frame)
        .cuboid([14.0, -41.0, 0.0], [17.0, -38.0, top], frame)
        .cuboid([-17.0, 38.0, 0.0], [-14.0, 41.0, top], frame)
        .cuboid([-1.0, 40.0, 0.0], [1.0, 41.5, top - 3.0], frame);
    banked(model, [18.0, 41.0]).shadow([0.0, 0.0], [23.0, 48.0])
}

/// A wagon of some other train, off its rails for good.
pub fn dead_wagon() -> Model {
    let shell = textured(STONE, Texture::Plates(30.0, 14.0))
        .grimy(1.0)
        .rusty(0.75)
        .snowed(0.6);
    let mut model = Model::new()
        .carved(
            [-26.0, -86.0, 0.0],
            [26.0, 86.0, 50.0],
            &[
                cut([1.0, 0.0, 1.0], [26.0, 0.0, 38.0]),
                cut([-1.0, 0.0, 1.0], [-26.0, 0.0, 38.0]),
                cut([0.0, -0.12, 1.0], [0.0, 0.0, 46.0]),
            ],
            shell,
        )
        .cuboid(
            [26.0, -86.0, 11.0],
            [26.5, 80.0, 15.0],
            textured(RED, Texture::Flaking(STONE)),
        );
    for window in 0..6 {
        let y = -78.0 + window as f32 * 26.0;
        model = model
            .cuboid([26.0, y, 18.0], [27.0, y + 17.0, 32.0], STEEL)
            .cuboid(
                [27.0, y + 2.0, 20.0],
                [27.3, y + 15.0, 30.0],
                plain(COAL).snowed(0.3),
            );
    }
    banked(model, [32.0, 88.0])
        .ellipsoid([30.0, -50.0, 0.0], [18.0, 40.0, 16.0], DRIFTED)
        .shadow([0.0, 0.0], [34.0, 94.0])
}

/// The shell of an apartment block or works, open to the wind.
pub fn tower(storeys: u8) -> Model {
    let wall = textured(STONE, Texture::Plates(26.0, 24.0))
        .grimy(1.0)
        .rusty(0.12)
        .snowed(0.4);
    let hole = plain(COAL).snowed(0.35);
    let top = storeys as f32 * 26.0;
    let mut model = Model::new()
        .carved(
            [-40.0, -56.0, 0.0],
            [40.0, 20.0, top],
            &[cut([0.35, 0.25, 1.0], [0.0, 0.0, top - 6.0])],
            wall,
        )
        .carved(
            [-40.0, 20.0, 0.0],
            [40.0, 56.0, top - 36.0],
            &[cut([0.5, 0.5, 1.0], [0.0, 30.0, top - 44.0])],
            wall,
        );
    for storey in 0..storeys - 1 {
        let z = storey as f32 * 26.0 + 8.0;
        for bay in 0..4 {
            let y = -50.0 + bay as f32 * 26.0;
            if y > 14.0 && storey + 2 >= storeys {
                continue;
            }
            model = model
                .cuboid([40.0, y, z], [40.4, y + 15.0, z + 14.0], hole)
                .cuboid(
                    [40.0, y - 1.0, z - 2.0],
                    [43.0, y + 16.0, z],
                    CONCRETE.snowed(0.9),
                );
        }
        for bay in 0..3 {
            let x = -34.0 + bay as f32 * 25.0;
            if storey + 2 < storeys {
                model = model.cuboid([x, 56.0, z], [x + 14.0, 56.4, z + 14.0], hole);
            }
        }
    }
    let bar = plain(RUST);
    for bar_at in 0..6 {
        let at = bar_at as f32 * 13.0 - 34.0;
        model = model.capsule(
            [at, 10.0, top - 14.0 - at * 0.3],
            [at + 2.0, 12.0, top + 6.0 - at * 0.3],
            0.6,
            bar,
        );
    }
    banked(model, [46.0, 60.0]).ellipsoid([44.0, 10.0, 0.0], [26.0, 50.0, 22.0], DRIFTED)
}

pub fn tank() -> Model {
    let shell = plain(LINING).grimy(1.0).rusty(0.65).snowed(0.5);
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 46.0], 2, 22.0, 34.0, shell)
        .cylinder([0.0, 0.0, 44.0], 2, 24.0, 2.5, STEEL.snowed(0.7))
        .cylinder([0.0, 0.0, 62.0], 2, 22.6, 1.5, STEEL)
        .ellipsoid([0.0, 0.0, 80.0], [21.0, 21.0, 6.0], plain(SNOW).grimy(0.6))
        .cylinder([0.0, 0.0, 0.0], 2, 3.0, 46.0, STEEL);
    for (x, y) in [(-15.0, -15.0), (15.0, -15.0), (-15.0, 15.0), (15.0, 15.0)] {
        model = model.capsule([x * 1.1, y * 1.1, 0.0], [x, y, 45.0], 1.6, STEEL);
    }
    model = model
        .capsule([16.5, -16.5, 2.0], [15.0, 15.0, 42.0], 0.8, STEEL)
        .capsule([16.5, 16.5, 2.0], [15.0, -15.0, 42.0], 0.8, STEEL)
        .capsule([-16.5, 16.5, 2.0], [15.0, 15.0, 42.0], 0.8, STEEL)
        .capsule([16.5, 16.5, 2.0], [-15.0, 15.0, 42.0], 0.8, STEEL);
    banked(model, [20.0, 20.0]).shadow([0.0, 0.0], [24.0, 24.0])
}

/// Guyed radio mast with a red lamp on top.
pub fn radio_mast() -> Model {
    let height = 156.0;
    let mut model = Model::new().cuboid([-8.0, -8.0, 0.0], [8.0, 8.0, 7.0], CONCRETE);
    for (x, y) in [(-6.0, -6.0), (6.0, -6.0), (-6.0, 6.0), (6.0, 6.0)] {
        model = model.capsule([x, y, 4.0], [x * 0.2, y * 0.2, height], 0.9, STEEL);
    }
    for step in 0..12 {
        let at = |step: i32| {
            (
                6.0 * (1.0 - step as f32 / 12.0 * 0.8),
                6.0 + step as f32 * 12.0,
            )
        };
        let ((low, z), (high, above)) = (at(step), at(step + 1));
        let side = if step % 2 == 0 { 1.0 } else { -1.0 };
        model = model
            .capsule(
                [low, -low * side, z],
                [high, high * side, above],
                0.5,
                STEEL,
            )
            .capsule(
                [-low * side, low, z],
                [high * side, high, above],
                0.5,
                STEEL,
            );
    }
    model
        .cylinder(
            [3.0, 0.0, 108.0],
            0,
            9.0,
            2.0,
            plain(LINEN).grimy(0.9).rusty(0.4).snowed(0.2),
        )
        .cylinder(
            [2.0, 3.0, 128.0],
            1,
            6.0,
            2.0,
            plain(LINEN).grimy(0.9).rusty(0.4),
        )
        .ellipsoid(
            [0.0, 0.0, height + 3.0],
            [2.4, 2.4, 3.0],
            textured(FLARE, Texture::Glowing),
        )
        .shadow([0.0, 0.0], [13.0, 13.0])
}

/// Station board on two posts.
pub fn sign() -> Model {
    let letters = plain(COAL);
    let mut model = Model::new()
        .cylinder([0.0, -15.0, 0.0], 2, 1.4, 44.0, STEEL)
        .cylinder([0.0, 15.0, 0.0], 2, 1.4, 44.0, STEEL)
        .cuboid([1.0, -21.0, 26.0], [3.0, 21.0, 42.0], STEEL)
        .cuboid(
            [3.0, -19.0, 28.0],
            [3.4, 19.0, 40.0],
            plain(LINEN).grimy(1.0).rusty(0.5),
        )
        .capsule([2.0, -20.0, 42.0], [2.0, 20.0, 42.0], 1.6, plain(SNOW))
        .shadow([0.0, 0.0], [5.0, 20.0]);
    for (from, to) in [
        (-15.0, -11.0),
        (-9.0, -4.0),
        (-2.0, 1.0),
        (3.0, 7.0),
        (10.0, 15.0),
    ] {
        model = model.cuboid([3.4, from, 32.0], [3.6, to, 36.5], letters);
    }
    model
}

/// One tile of a ruined wall. Its top is broken off unevenly.
pub fn ruin_wall(ruin: Ruin, tall: bool, worn: u8) -> Model {
    let (ramp, texture) = match ruin {
        Ruin::Brick => (BRICK, Texture::Bricks),
        Ruin::Sheet => (TEAL, Texture::Folds(4.0)),
        Ruin::Concrete => (STONE, Texture::Plates(16.0, 13.0)),
    };
    let rust = if ruin == Ruin::Sheet { 0.75 } else { 0.0 };
    let wall = textured(ramp, texture).grimy(1.0).rusty(rust).snowed(0.4);
    let core = plain(ramp).grimy(1.0).snowed(0.95);
    let mut rng = fastrand::Rng::with_seed(worn as u64 * 5 + ruin as u64);
    let full = if tall { 50.0 - worn as f32 * 5.0 } else { 9.0 };
    let mut model = Model::new();
    for (x, y) in [(-8.0, -8.0), (0.0, -8.0), (-8.0, 0.0), (0.0, 0.0)] {
        let loss = if tall { 9.0 + worn as f32 * 3.0 } else { 2.0 };
        let top = full - (rng.f32() * loss).floor();
        model = model
            .cuboid([x, y, 0.0], [x + 8.0, y + 8.0, top - 1.0], wall)
            .cuboid([x, y, top - 1.0], [x + 8.0, y + 8.0, top], core);
    }
    if ruin == Ruin::Concrete && worn == 2 && tall {
        for at in [-5.0, 0.0, 5.0] {
            model = model.capsule(
                [at, 0.0, full - 8.0],
                [at + 2.0, -1.0, full + 5.0],
                0.6,
                plain(RUST),
            );
        }
    }
    if tall {
        model = model.ellipsoid([6.0, 6.0, 0.0], [6.0, 7.0, 3.5], DRIFTED);
    }
    model
}

pub fn lamp_post() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 1.6, 64.0, STEEL)
        .cuboid([-3.0, -3.0, 0.0], [3.0, 3.0, 8.0], STEEL)
        .cuboid([-6.0, -4.0, 63.0], [6.0, 4.0, 66.0], STEEL.snowed(0.8))
        .cuboid(
            [-5.0, -3.0, 60.5],
            [5.0, 3.0, 63.0],
            textured(LAMPLIGHT, Texture::Glowing),
        )
        .ellipsoid([0.0, 0.0, -1.0], [8.0, 8.0, 6.0], DRIFTED)
}
