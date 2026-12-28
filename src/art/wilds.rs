//! What stands in the snow: trees, masts and wrecks.

use bevy::prelude::*;

use super::{
    palette::*,
    raster::{Material, Model, Texture, cut, plain, textured},
};

pub const DRIFTED: Material = textured(SNOW, Texture::Snow);
pub const CONCRETE: Material = plain(STONE).grimy(0.9).snowed(0.35);
pub const STEEL: Material = plain(IRON).grimy(0.8).rusty(0.55).snowed(0.25);

/// A mound that hides where something meets the ground.
pub fn banked(model: Model, half: [f32; 2]) -> Model {
    let [x, y] = half;
    model
        .ellipsoid([x * 0.7, y * 0.3, 0.0], [x * 0.7, y * 0.9, 6.0], DRIFTED)
        .ellipsoid([-x * 0.1, y * 0.8, 0.0], [x, y * 0.5, 7.0], DRIFTED)
}

/// The first four are the original thin spruces and deadwood. The lower
/// valleys also hold young firs, birches and the old orchards.
pub fn tree(seed: u8) -> Model {
    match seed {
        4..=6 => return fir(seed),
        7..=8 => return birch(seed),
        9..=11 => return orchard(seed),
        _ => {}
    }
    let mut rng = fastrand::Rng::with_seed(seed as u64 * 7 + 3);
    let is_dead = seed >= 2;
    let height = [104.0, 70.0, 96.0, 84.0][seed as usize];
    // Years of the same wind have bent them all the same way.
    let bend = [9.0, 5.0, 40.0, 12.0][seed as usize];
    let trunk = |z: f32| {
        let share = z / height;
        Vec3::new(bend * 0.3 * share, bend * share * share, z)
    };
    let bark = plain(DARK_WOOD).grimy(0.8).snowed(0.35);
    let mut model = Model::new();
    let joints = 5;
    for joint in 0..joints {
        let at = |joint: i32| trunk(height * joint as f32 / joints as f32);
        let thick = 2.8 - joint as f32 * 0.4;
        model = model.capsule(at(joint), at(joint + 1), thick, bark);
    }
    let whorls = if is_dead { 9 } else { 13 };
    let reach_at = |share: f32| 17.0 * (1.0 - share).powf(0.8) + 2.0;
    for whorl in 0..whorls {
        let share = whorl as f32 / whorls as f32;
        let from = trunk(height * (0.2 + share * 0.78));
        let turn = rng.f32() * std::f32::consts::TAU;
        let count = if is_dead { 2 } else { 5 };
        for branch in 0..count {
            if rng.f32() < if is_dead { 0.1 } else { 0.38 } {
                continue;
            }
            let angle = turn + branch as f32 / count as f32 * std::f32::consts::TAU;
            let length = reach_at(share) * (0.5 + rng.f32() * 0.6);
            let out = Vec2::from_angle(angle) * length;
            if is_dead {
                let to = from + (out * 0.8).extend(length * (rng.f32() * 0.5 - 0.35));
                model = model.capsule(from, to, 0.8, bark);
                if whorl % 3 == 0 {
                    model = model.capsule(to, to - Vec3::Z * 7.0, 0.8, plain(ICE));
                }
                continue;
            }
            let to = from + out.extend(-length * 0.62);
            let thick = 1.1 + reach_at(share) * 0.1;
            model = model.capsule(from, to, thick, plain(NEEDLES).grimy(1.0));
            if rng.f32() < 0.45 {
                let lift = Vec3::Z * (thick * 0.55);
                model = model.capsule(
                    from.lerp(to, 0.5) + lift,
                    to + lift,
                    thick * 0.75,
                    plain(SNOW).grimy(1.0),
                );
            }
        }
    }
    banked(model, [9.0, 8.0]).shadow([0.0, 0.0], [13.0, 13.0])
}

/// The forest went into the boilers when the coal stopped coming.
pub fn stumps() -> Model {
    let bark = plain(DARK_WOOD).grimy(0.8).snowed(0.4);
    let cut_face = plain(WOOD).grimy(0.9).snowed(0.55);
    let mut model = Model::new();
    for (x, y, height) in [
        (-26.0, -34.0, 11.0),
        (4.0, -30.0, 8.0),
        (-22.0, 2.0, 9.0),
        (8.0, 6.0, 12.0),
        (-18.0, 36.0, 7.0),
        (12.0, 38.0, 10.0),
    ] {
        model = model
            .cylinder([x, y, 0.0], 2, 4.2, height, bark)
            .cylinder([x, y, height], 2, 3.4, 0.5, cut_face)
            .ellipsoid([x + 2.0, y + 3.0, 0.0], [7.0, 7.0, 4.0], DRIFTED);
    }
    model
}

/// A mast of the dead overhead line.
pub fn mast() -> Model {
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
    banked(model, [8.0, 8.0])
}

/// Pieces of wire between two masts. One long piece could not be drawn in the right order with
/// what stands behind its ends.
pub const WIRE_PIECES: u8 = 4;

/// Both wires over one piece of the way to the next mast, counted from the front.
pub fn wires(piece: u8, spacing: f32) -> Model {
    const PARTS: i32 = 2;
    let length = spacing / WIRE_PIECES as f32;
    let mut model = Model::new();
    for (x, z) in [(26.0, 97.0), (0.0, 111.0)] {
        let at = |part: i32| {
            let along = part as f32 / PARTS as f32;
            let share = (piece as f32 + along) / WIRE_PIECES as f32;
            let sag = 26.0 * share * (1.0 - share);
            Vec3::new(x, (along - 0.5) * length, z - sag)
        };
        for part in 0..PARTS {
            model = model.capsule(at(part), at(part + 1), 0.45, plain(COAL));
        }
    }
    model
}

pub fn drift(large: bool) -> Model {
    let size = if large { 2.1 } else { 1.0 };
    Model::new()
        .ellipsoid([0.0, 0.0, -2.0], [13.0 * size, 24.0 * size, 9.0], DRIFTED)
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

/// How many different pieces of a bank there are.
pub const BANKS: u8 = 3;

/// Snow that a plough has pushed to the side, two tiles of it. Nobody gets over it.
pub fn bank(along_x: bool, kind: u8) -> Model {
    let mut rng = fastrand::Rng::with_seed(u64::from(kind) * 7 + 3);
    let mut model = Model::new();
    for index in 0..5 {
        let along = -16.0 + index as f32 * 8.0 + rng.f32() * 3.0;
        let aside = rng.f32() * 5.0 - 2.5;
        let (long, wide) = (8.0 + rng.f32() * 4.0, 6.0 + rng.f32() * 3.0);
        let high = 9.0 + rng.f32() * 6.0;
        let turned = |along: f32, aside: f32| match along_x {
            true => (along, aside),
            false => (aside, along),
        };
        let ((x, y), (wide_x, wide_y)) = (turned(along, aside), turned(long, wide));
        model = model.ellipsoid([x, y, -2.0], [wide_x, wide_y, high], DRIFTED);
    }
    model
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

/// With what the slanted pictures never show: its other three sides, and what one only sees from close by.
pub fn whole_vehicle() -> Model {
    let glass = plain(GLASS).grimy(0.4).snowed(0.2);
    let seam = plain(COAL);
    let trim = STEEL.snowed(0.3);
    let mut model = vehicle()
        // The front, with its lamps, its grille and a split pane.
        .cuboid([-9.0, -12.4, 26.0], [9.0, -12.0, 35.0], glass)
        .cuboid([-0.6, -12.8, 26.0], [0.6, -12.0, 35.0], trim)
        .cuboid(
            [-5.5, -28.6, 14.5],
            [5.5, -28.0, 20.5],
            textured(IRON, Texture::Folds(2.0)).grimy(0.6),
        )
        .cuboid([-14.0, -30.0, 11.0], [14.0, -28.0, 13.6], trim)
        // The back.
        .carved(
            [-8.0, 10.0, 27.0],
            [8.0, 20.0, 34.0],
            &[cut([0.0, 1.0, 0.5], [0.0, 20.5, 24.0])],
            glass,
        )
        .cuboid(
            [-3.5, 26.0, 15.0],
            [3.5, 26.5, 18.6],
            plain(LINEN).grimy(1.0),
        )
        .cuboid([-14.0, 26.0, 11.0], [14.0, 27.6, 13.6], trim);
    for side in [-1.0, 1.0] {
        let across = |from: f32, to: f32| if side < 0.0 { [-to, -from] } else { [from, to] };
        let lamp = across(7.0, 11.0);
        model = model
            .cuboid([lamp[0], -28.8, 15.0], [lamp[1], -28.0, 19.0], plain(PALE))
            .cuboid([lamp[0], 26.0, 15.0], [lamp[1], 26.6, 18.6], plain(RED));
        let [near, far] = across(13.0, 13.4);
        // Two doors, a rib below them and their handles.
        for y in [-9.5, 4.2, 16.0] {
            model = model.cuboid([near, y, 13.5], [far, y + 0.7, 22.0], seam);
        }
        model = model.cuboid([near, -27.0, 15.4], [far, 25.0, 16.2], trim);
        let [near, far] = across(13.0, 14.0);
        for y in [0.6, 12.4] {
            model = model.cuboid([near, y, 19.0], [far, y + 2.8, 20.0], trim);
        }
    }
    model
        .cuboid([-12.5, -8.0, 26.0], [-12.0, 3.0, 34.0], glass)
        .cuboid([-12.5, 6.0, 26.0], [-12.0, 14.0, 34.0], glass)
}

/// Half of a freight box, some half sunk. A whole one is too long to be drawn in one piece.
pub fn container(paint: u8, is_front: bool) -> Model {
    let ramp = [TEAL, RED, IRON][paint as usize];
    let sunk = [0.0, 9.0, 3.0][paint as usize];
    let side = textured(ramp, Texture::Folds(5.0))
        .grimy(1.0)
        .rusty(0.7)
        .snowed(0.3)
        .stained_from(if is_front { 40.0 } else { 0.0 });
    let frame = plain(ramp).grimy(1.0).rusty(0.8);
    let top = 38.0 - sunk;
    let half = CONTAINER_HALF;
    let model = Model::new()
        .cuboid([-16.0, -half, 0.0], [16.0, half, top - 1.0], side)
        .cuboid(
            [-17.0, -half, top - 3.0],
            [17.0, half, top],
            frame.snowed(0.9),
        );
    if !is_front {
        return model
            .cuboid([14.0, -half, 0.0], [17.0, 3.0 - half, top], frame)
            .ellipsoid([12.0, 0.0, 0.0], [12.0, 20.0, 6.0], DRIFTED);
    }
    model
        .cuboid([14.0, half - 3.0, 0.0], [17.0, half, top], frame)
        .cuboid([-17.0, half - 3.0, 0.0], [-14.0, half, top], frame)
        .cuboid([-1.0, half, 0.0], [1.0, half + 1.0, top - 3.0], frame)
        .ellipsoid([12.0, 4.0, 0.0], [12.0, 19.0, 6.0], DRIFTED)
        .ellipsoid([-2.0, half, 0.0], [18.0, 11.0, 7.0], DRIFTED)
}

/// Half the length of one half of a container, in pixels.
pub const CONTAINER_HALF: f32 = 20.0;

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

// Slabs of snow weigh down one side of the crown. The young trees keep
// their lower branches, while the old ones have been stripped for kindling.
fn fir(seed: u8) -> Model {
    let (h, reach, start, snow) = match seed {
        4 => (63., 17., 0.22, 0.82),
        5 => (118., 19., 0.39, 0.6),
        _ => (83., 12., 0.2, 0.28),
    };
    let bark = plain(DARK_WOOD).snowed(0.35);
    let dark = textured(NEEDLES, Texture::Eaten(LEAF, 0.27));
    let white = textured(SNOW, Texture::Snow);
    let mut m = Model::new().capsule([0., 0., 1.], [2., -3., h], 2.65, bark);
    let mut rng = fastrand::Rng::with_seed(100 + seed as u64);
    for tier in 0..7 {
        let t = tier as f32 / 7.;
        let root = Vec3::new(t * 2., -3. * t, h * (start + (1. - start) * t));
        for n in 0..6 {
            let angle = n as f32 * 1.047 + tier as f32 * 1.8 + 0.3 * rng.f32();
            let span = reach * (1. - t * 0.68) * (0.8 + rng.f32() * 0.32);
            let dir = Vec2::from_angle(angle);
            let end = root + (dir * span).extend(-0.49 * span);
            let r = 3.5 - t * 1.9;
            m = m.capsule(root, end, r, dark).capsule(
                root.lerp(end, 0.52),
                end + (dir * 2.).extend(-3.2),
                r * 0.68,
                dark,
            );
            if rng.f32() < snow || n == 2 {
                let up = Vec3::Z * r * 0.85;
                m = m.capsule(root.lerp(end, 0.25) + up, end + up, r * 0.73, white);
            }
        }
    }
    banked(m, [9., 9.]).shadow([0., 0.], [reach, reach])
}

fn birch(seed: u8) -> Model {
    let bark = textured(PALE, Texture::Eaten(DARK_WOOD, 0.25)).snowed(0.32);
    let twig = plain(DARK_WOOD).snowed(0.38);
    let (high, bend) = if seed == 7 { (92., -12.) } else { (61., 9.) };
    let mut m = Model::new().cylinder([0., 0., 0.], 2, 3.8, 24., bark);
    for (lean, h) in [(1., high), (-0.72, high * 0.77)] {
        let top = Vec3::new(bend * lean, high * 0.13 * lean, h);
        let bottom = Vec3::Z * 20.;
        m = m.capsule(bottom, top, 1.9, bark);
        for n in 0..5 {
            let root = bottom.lerp(top, n as f32 * 0.14 + 0.28);
            let v = Vec2::from_angle(n as f32 * 2.35 + lean * 0.73);
            let span = 15. - n as f32 * 1.6;
            let mid = root + (v * span * 0.6).extend(6.);
            let end = root + (v * span).extend(14.);
            m = m
                .capsule(root, mid, 1.1, bark)
                .capsule(mid, end, 0.85, twig)
                .capsule(mid, mid + (v.perp() * 6.).extend(10.), 0.65, twig)
                .capsule(end, end + (v * 4.).extend(8.), 0.6, twig);
            if n % 2 == 0 {
                m = m.capsule(mid, mid + Vec3::Z * 2.8, 1.25, DRIFTED);
            }
        }
    }
    banked(m, [10., 8.]).shadow([0., 0.], [9., 13.])
}

// A rowan still carrying its berries, a pruned fruit tree and one split
// clean down the middle. Red wool marks the winter grafts.
fn orchard(seed: u8) -> Model {
    let bark = plain(DARK_WOOD).grimy(0.6).snowed(0.4);
    let fruit = plain(RED);
    let h = match seed {
        9 => 48.,
        10 => 32.,
        _ => 40.,
    };
    let mut m = Model::new()
        .capsule([0., 0., 1.], [-2., 3., h], 3.7, bark)
        .capsule([2., -1., 1.], [4., -2., 12.], 3., bark);
    let limbs = if seed == 11 { 3 } else { 7 };
    for k in 0..limbs {
        let v = Vec2::from_angle(k as f32 * 2.42 + seed as f32);
        let root = Vec3::new(-1., 2., h * 0.56 + k as f32 * 2.1);
        let mid = root + (v * 10.).extend(7.);
        let arm = mid + (v * 6.).extend(k as f32 + 8.);
        let end = arm + (v.perp() * 5.).extend(6.);
        m = m
            .capsule(root, mid, 2.1, bark)
            .capsule(mid, arm, 1.6, bark)
            .capsule(root + Vec3::Z * 2., mid + Vec3::Z * 2., 1.4, DRIFTED);
        if seed == 11 {
            m = m.capsule(arm, arm + Vec3::Z * 6., 1.5, plain(WOOD));
            continue;
        }
        m = m
            .capsule(arm, end, 1.2, bark)
            .capsule(arm, arm + (v * 5.).extend(11.), 0.85, bark)
            .capsule(mid, mid - (v.perp() * 7.).extend(-10.), 1., bark);
        if seed == 9 {
            for q in [Vec3::X * 2., Vec3::NEG_Y, Vec3::NEG_Z * 3.] {
                m = m.ellipsoid(end + q, [1.6; 3], fruit);
            }
        } else if k % 2 == 0 {
            m = m.capsule(mid, mid.lerp(arm, 0.2), 2., fruit).capsule(
                mid,
                mid - Vec3::Z * 7.,
                1.,
                fruit,
            );
        }
    }
    banked(m, [8., 9.]).shadow([0., 0.], [11., 11.])
}

/// The toe kicks up a crescent of powder. A break in the tread separates
/// the heel and sole. Light from a low lamp catches the raised rim.
pub fn bootprint(direction: u8) -> Model {
    let step = Vec2::from_angle(std::f32::consts::FRAC_PI_4 * direction as f32);
    let dent = plain([0x203044, 0x304462, 0x4c6886, 0x7390a5, 0x8cabc2]);
    Model::new()
        .ellipsoid((step * 3.1).extend(0.35), [1.9, 1.9, 0.58], DRIFTED)
        .ellipsoid((-step * 2.75).extend(0.), [1.65, 1.65, 0.68], dent)
        .ellipsoid((step * 1.32).extend(0.32), [2.28, 2.28, 0.76], dent)
}
