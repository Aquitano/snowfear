//! Walls and furniture of the places the train stops at.

use super::{
    Ruin,
    palette::*,
    raster::{Material, Model, Texture, cut, plain, textured},
    wilds::{CONCRETE, DRIFTED, STEEL, banked},
};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum WallKind {
    /// Taken down so far that the room behind it can be seen.
    Low,
    Plain,
    Window,
    /// With freezer coils.
    Coils,
    /// The end of what still stands.
    Broken,
}

/// The sides on which a wall goes on.
pub const TO_RIGHT: u8 = 1;
pub const TO_LEFT: u8 = 2;
pub const TO_FRONT: u8 = 4;
pub const TO_BACK: u8 = 8;

const THICK: f32 = 4.0;

struct Masonry {
    face: Material,
    core: Material,
    /// Oil paint up to the height of a chest, as in every public building.
    dado: Option<Material>,
    height: f32,
}

impl Ruin {
    fn masonry(self, stains_from: f32) -> Masonry {
        let (face, core, height) = match self {
            Ruin::Brick => (textured(BRICK, Texture::Bricks), plain(BRICK), 66.0),
            Ruin::Sheet => (
                textured(TEAL, Texture::Folds(4.0)).rusty(0.8),
                plain(LAGGING),
                48.0,
            ),
            Ruin::Concrete => (
                textured(STONE, Texture::Plates(16.0, 30.0)).rusty(0.1),
                plain(PALE),
                90.0,
            ),
            Ruin::Hull => (
                textured(HULL, Texture::Plates(14.0, 12.0)).rusty(0.75),
                plain(RUST),
                58.0,
            ),
            Ruin::Log => (
                textured(DARK_WOOD, Texture::Planks(2, 7.0)),
                plain(WOOD),
                54.0,
            ),
            Ruin::Coach => (
                textured(GREEN, Texture::Plates(16.0, 60.0)).rusty(0.45),
                plain(LINING),
                52.0,
            ),
            Ruin::Station => (
                textured(PALE, Texture::Plates(8.0, 8.0)).rusty(0.15),
                plain(PANEL),
                48.0,
            ),
        };
        let dado = matches!(self, Ruin::Brick | Ruin::Station)
            .then_some(textured(GREEN, Texture::Flaking(BRICK)));
        // The snow does not get in where the roof is whole.
        let (on_face, on_top) = match self {
            Ruin::Station => (0.0, 0.0),
            _ => (0.28, 0.7),
        };
        Masonry {
            dado: dado.map(|paint| paint.grimy(1.0).snowed(on_face).stained_from(stains_from)),
            face: face.grimy(1.0).snowed(on_face).stained_from(stains_from),
            core: core.grimy(1.0).snowed(on_top).stained_from(stains_from),
            height,
        }
    }
}

/// One tile of a wall, as an arm to every side on which it goes on.
pub fn wall(ruin: Ruin, arms: u8, kind: WallKind, worn: u8) -> Model {
    let Masonry {
        face,
        core,
        dado,
        height,
    } = ruin.masonry(worn as f32 * 64.0);
    // A wall along the platform would stand in front of the open car if it were any higher.
    let height = if arms & (TO_LEFT | TO_RIGHT) == 0 || arms & TO_BACK != 0 {
        height.min(62.0)
    } else {
        height
    };
    let mut rng = fastrand::Rng::with_seed(worn as u64 * 11 + arms as u64);
    let is_straight = |along: u8| arms == along;
    let runs_along_x = is_straight(TO_LEFT | TO_RIGHT);
    let runs_along_y = is_straight(TO_BACK | TO_FRONT);
    let mut model = Model::new();
    // `a` runs along the wall and `b` through it.
    let place = |a: f32, b: f32, z: f32| {
        if runs_along_x { [a, b, z] } else { [b, a, z] }
    };
    match kind {
        WallKind::Window if runs_along_x || runs_along_y => {
            let (sill, lintel) = (height * 0.36, height * 0.76);
            let mut block = |a: [f32; 2], z: [f32; 2]| {
                model = std::mem::take(&mut model).cuboid(
                    place(a[0], -THICK, z[0]),
                    place(a[1], THICK, z[1]),
                    face,
                );
            };
            block([-8.0, 8.0], [0.0, sill]);
            block([-8.0, 8.0], [lintel, height]);
            block([-8.0, -6.0], [sill, lintel]);
            block([6.0, 8.0], [sill, lintel]);
            let frame = plain(LINEN).grimy(1.0);
            let shard = plain(GLASS).snowed(0.3);
            // The laboratory is sealed. Keep the panes behind the frames until the roof lifts.
            if ruin == Ruin::Station {
                model = model.cuboid(
                    place(-6.0, -2.0, sill),
                    place(6.0, -1.0, lintel),
                    plain(GLASS),
                );
            }
            if let Some(paint) = dado {
                model = model.cuboid(
                    place(-8.0, THICK, 0.0),
                    place(8.0, THICK + 0.4, 23.0),
                    paint,
                );
            }
            model
                .cuboid(place(-0.5, -1.0, sill), place(0.5, 1.0, lintel), frame)
                .cuboid(
                    place(-6.0, -1.0, (sill + lintel) / 2.0),
                    place(6.0, 1.0, (sill + lintel) / 2.0 + 1.0),
                    frame,
                )
                .cuboid(
                    place(-6.0, -0.5, sill),
                    place(-0.5, 0.5, sill + 4.0 + worn as f32 * 3.0),
                    shard,
                )
                .cuboid(
                    place(-7.0, THICK - 1.0, sill - 1.0),
                    place(7.0, THICK + 2.0, sill + 1.0),
                    core.snowed(1.0),
                )
                .cuboid(
                    place(-8.0, -THICK - 0.5, height),
                    place(8.0, THICK + 0.5, height + 2.0),
                    core,
                )
        }
        WallKind::Low | WallKind::Broken => {
            let top = if kind == WallKind::Low { 8.0 } else { height };
            let mut slab = |min: [f32; 2], max: [f32; 2], top: f32| {
                model = std::mem::take(&mut model)
                    .cuboid([min[0], min[1], 0.0], [max[0], max[1], top - 1.0], face)
                    .cuboid([min[0], min[1], top - 1.0], [max[0], max[1], top], core);
            };
            let mut step = |far: f32| {
                if kind == WallKind::Low {
                    top - (rng.f32() * 3.0).floor()
                } else {
                    (top * (0.86 - far * 0.42) - rng.f32() * 12.0).floor()
                }
            };
            slab([-THICK, -THICK], [THICK, THICK], step(1.0));
            for (side, min, max) in [
                (TO_LEFT, [-8.0, -THICK], [-THICK, THICK]),
                (TO_BACK, [-THICK, -8.0], [THICK, -THICK]),
                (TO_RIGHT, [THICK, -THICK], [8.0, THICK]),
                (TO_FRONT, [-THICK, THICK], [THICK, 8.0]),
            ] {
                if arms & side != 0 {
                    slab(min, max, step(0.0));
                }
            }
            model
        }
        _ => {
            let reach = |side: u8| if arms & side != 0 { 8.0 } else { THICK };
            let mut slab = |min: [f32; 2], max: [f32; 2]| {
                model = std::mem::take(&mut model)
                    .cuboid([min[0], min[1], 0.0], [max[0], max[1], height], face)
                    .cuboid(
                        [min[0] - 0.5, min[1] - 0.5, height],
                        [max[0] + 0.5, max[1] + 0.5, height + 2.0],
                        core,
                    );
                if let Some(paint) = dado {
                    model = std::mem::take(&mut model).cuboid(
                        [min[0], min[1], 0.0],
                        [max[0] + 0.4, max[1] + 0.4, 23.0],
                        paint,
                    );
                }
            };
            if arms & (TO_LEFT | TO_RIGHT) != 0 {
                slab([-reach(TO_LEFT), -THICK], [reach(TO_RIGHT), THICK]);
            }
            if arms & (TO_BACK | TO_FRONT) != 0 || arms == 0 {
                slab([-THICK, -reach(TO_BACK)], [THICK, reach(TO_FRONT)]);
            }
            if kind == WallKind::Coils {
                let frosted = plain(PALE).grimy(0.7).snowed(0.9);
                for index in 0..((height - 26.0) / 8.0) as u8 {
                    let base = place(-8.0, THICK + 2.0, 26.0 + index as f32 * 8.0);
                    let axis = if runs_along_x { 0 } else { 1 };
                    model = model.cylinder(base, axis, 1.6, 16.0, frosted);
                }
            }
            model
        }
    }
}

/// A pillar of a hall whose roof is gone.
pub fn pillar() -> Model {
    let concrete = CONCRETE.snowed(0.2);
    Model::new()
        .cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 82.0], concrete)
        .cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 5.0], concrete.snowed(0.8))
        .cuboid([-6.0, -11.0, 82.0], [6.0, 11.0, 88.0], concrete)
        .cuboid(
            [5.0, -5.0, 12.0],
            [5.3, 5.0, 19.0],
            textured(OCHRE, Texture::Flaking(STONE)).grimy(1.0),
        )
        .cuboid(
            [-5.0, 5.0, 12.0],
            [5.0, 5.3, 19.0],
            textured(OCHRE, Texture::Flaking(STONE)).grimy(1.0),
        )
}

/// A rail between two pillars, with the hooks still on it.
pub fn hook_rail(tiles: u8) -> Model {
    let half = tiles as f32 * 8.0;
    let hook = plain(IRON).grimy(0.6).rusty(0.5);
    let mut model = Model::new()
        .cuboid([-2.0, -half, 82.0], [2.0, half, 87.0], STEEL.snowed(0.7))
        .cuboid([-3.0, -half, 87.0], [3.0, half, 88.0], STEEL.snowed(0.9));
    for index in 0..tiles * 2 {
        // One is missing.
        if index == 3 {
            continue;
        }
        let y = -half + 5.0 + index as f32 * 8.0;
        model = model
            .capsule([0.0, y, 82.0], [0.0, y, 71.0], 0.6, hook)
            .capsule([0.0, y, 71.0], [2.0, y + 2.0, 68.0], 0.7, hook);
    }
    model
}

/// Where people stood in line for their ration.
pub fn queue_rail() -> Model {
    let rail = plain(IRON).grimy(0.7).rusty(0.6).snowed(0.5);
    let mut model = Model::new();
    for x in [-7.0, 0.0, 7.0] {
        model = model
            .cylinder([x, -7.0, 0.0], 2, 1.2, 20.0, rail)
            .cylinder([x, 7.0, 0.0], 2, 1.2, 20.0, rail)
            .capsule([x, -7.0, 20.0], [x, 7.0, 20.0], 1.3, rail)
            .capsule([x, -7.0, 11.0], [x, 7.0, 11.0], 0.9, rail);
    }
    model
        .cuboid(
            [7.5, -4.0, 12.0],
            [8.2, 4.0, 19.0],
            plain(LINEN).grimy(1.0).rusty(0.4),
        )
        .cuboid([8.2, -2.0, 13.5], [8.4, -0.5, 17.5], plain(COAL))
        .cuboid([8.2, 1.0, 13.5], [8.4, 2.5, 17.5], plain(COAL))
        .shadow([0.0, 0.0], [11.0, 11.0])
}

pub fn bench() -> Model {
    let boards = textured(WOOD, Texture::Planks(0, 3.0))
        .grimy(1.0)
        .snowed(0.5);
    Model::new()
        .cuboid([-5.0, -9.0, 0.0], [4.0, -6.0, 10.0], CONCRETE)
        .cuboid([-5.0, 6.0, 0.0], [4.0, 9.0, 10.0], CONCRETE)
        .cuboid([-5.0, -11.0, 10.0], [5.0, 11.0, 12.0], boards)
        .cuboid([-6.0, -11.0, 15.0], [-4.5, 11.0, 22.0], boards)
        .shadow([0.0, 0.0], [9.0, 13.0])
}

/// A louvred box with a thermometer in it. They stood in rows.
pub fn instrument_box() -> Model {
    let slats = textured(PALE, Texture::Folds(3.0)).grimy(1.0).snowed(0.2);
    let leg = plain(DARK_WOOD).snowed(0.4);
    let mut model = Model::new();
    for (x, y) in [(-6.0, -6.0), (6.0, -6.0), (-6.0, 6.0), (6.0, 6.0)] {
        model = model.cylinder([x, y, 0.0], 2, 1.0, 20.0, leg);
    }
    model
        .cuboid([-7.0, -7.0, 19.0], [7.0, 7.0, 36.0], slats)
        .cuboid(
            [-8.5, -8.5, 36.0],
            [8.5, 8.5, 38.0],
            plain(PALE).snowed(1.0),
        )
        .cuboid([7.0, -1.5, 23.0], [7.4, 1.5, 32.0], plain(COAL))
        .shadow([0.0, 0.0], [11.0, 11.0])
}

/// A pole for reading how deep the snow lies.
pub fn snow_stake() -> Model {
    let mut model = Model::new();
    for band in 0..9 {
        let paint = if band % 2 == 0 { RED } else { LINEN };
        model = model.cylinder(
            [0.0, 0.0, band as f32 * 8.0],
            2,
            1.5,
            8.0,
            plain(paint).grimy(1.0),
        );
    }
    model.ellipsoid([0.0, 0.0, -1.0], [8.0, 9.0, 6.0], DRIFTED)
}

/// A concrete ear, as high as a house. It listened to the weather, or that is what it was for.
pub fn sound_mirror() -> Model {
    let (middle, radius) = (50.0, 44.0);
    let concrete = plain(PANEL).grimy(1.0).rusty(0.12).snowed(0.25);
    let bowl = textured(PANEL, Texture::Bowl(middle, radius))
        .grimy(1.0)
        .rusty(0.1);
    Model::new()
        .carved(
            [-60.0, -26.0, 0.0],
            [60.0, 2.0, 42.0],
            &[
                cut([1.0, 0.0, 0.5], [60.0, 0.0, 8.0]),
                cut([-1.0, 0.0, 0.5], [-60.0, 0.0, 8.0]),
            ],
            concrete.snowed(0.5),
        )
        .cylinder([0.0, -20.0, middle], 1, radius + 6.0, 24.0, concrete)
        .cylinder([0.0, 4.0, middle], 1, radius, 0.5, bowl)
        .cuboid([-3.0, 4.0, 0.0], [3.0, 32.0, 5.0], concrete.snowed(0.9))
        .cylinder([0.0, 30.0, 0.0], 2, 1.6, 48.0, STEEL)
        .cylinder([0.0, 26.0, 48.0], 1, 4.0, 7.0, STEEL)
        .cylinder([0.0, 33.0, 48.0], 1, 3.0, 0.4, plain(COAL))
        .ellipsoid([-32.0, 8.0, 0.0], [32.0, 14.0, 10.0], DRIFTED)
        .ellipsoid([40.0, 8.0, 0.0], [28.0, 14.0, 12.0], DRIFTED)
}

/// A silo of the cold store. There are places for five.
pub fn silo() -> Model {
    let shell = textured(LAGGING, Texture::Planks(2, 28.0))
        .grimy(1.0)
        .rusty(0.45)
        .snowed(0.3);
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 35.0, 8.0, CONCRETE.snowed(0.8))
        .cylinder([0.0, 0.0, 8.0], 2, 32.0, 116.0, shell);
    for z in [36.0, 64.0, 92.0] {
        model = model.cylinder([0.0, 0.0, z], 2, 32.8, 2.0, STEEL.snowed(0.5));
    }
    for x in [14.0, 20.0] {
        model = model.cylinder([x, 29.0, 0.0], 2, 0.9, 122.0, STEEL);
    }
    for rung in 0..11 {
        let z = 8.0 + rung as f32 * 10.0;
        model = model.cuboid([14.0, 28.5, z], [20.0, 29.5, z + 1.2], STEEL);
    }
    banked(model, [34.0, 34.0])
}

/// The ring one of them stood on.
pub fn silo_base() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 35.0, 8.0, CONCRETE.snowed(0.8))
        .capsule([20.0, 20.0, 8.0], [22.0, 21.0, 22.0], 0.8, plain(RUST))
        .capsule([-12.0, 26.0, 8.0], [-14.0, 29.0, 19.0], 0.8, plain(RUST))
        .capsule([28.0, -6.0, 8.0], [32.0, -7.0, 17.0], 0.8, plain(RUST))
        .ellipsoid([-6.0, 4.0, 6.0], [24.0, 26.0, 9.0], DRIFTED)
}

pub fn pallet_stack() -> Model {
    let boards = textured(WOOD, Texture::Planks(0, 4.0))
        .grimy(1.0)
        .snowed(0.4);
    let mut model = Model::new();
    for layer in 0..4 {
        let z = layer as f32 * 6.0;
        let slip = (layer % 2) as f32;
        model = model
            .cuboid(
                [-7.0 + slip, -7.0, z],
                [7.0 + slip, 7.0, z + 3.0],
                plain(COAL),
            )
            .cuboid(
                [-7.5 + slip, -7.5, z + 3.0],
                [7.5 + slip, 7.5, z + 5.5],
                boards,
            );
    }
    model.shadow([0.0, 0.0], [11.0, 11.0])
}
