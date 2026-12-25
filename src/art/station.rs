//! What stands in the station that is on no map.

use super::{
    palette::*,
    raster::{Model, Ramp, Texture, plain, textured},
    wilds::{CONCRETE, STEEL},
};

/// The light that comes from the core.
const GLARE: Ramp = [0x0e3b6b, 0x1767a8, 0x2f9fe0, 0x7fd4ff, 0xe0f8ff];

/// A steel leaf in its frame. Open, it stands beside the way.
pub fn door(along_x: bool, is_open: bool, is_heavy: bool) -> Model {
    let place = |a: f32, b: f32, z: f32| if along_x { [a, b, z] } else { [b, a, z] };
    let frame = STEEL.rusty(0.35);
    let paint = if is_heavy { OCHRE } else { TEAL };
    let sheet = textured(paint, Texture::Flaking(IRON))
        .grimy(1.0)
        .rusty(0.4);
    let height = if is_heavy { 40.0 } else { 36.0 };
    let mut model = Model::new()
        .cuboid(
            place(-8.0, -4.0, 0.0),
            place(-6.0, 4.0, height + 3.0),
            frame,
        )
        .cuboid(place(6.0, -4.0, 0.0), place(8.0, 4.0, height + 3.0), frame)
        .cuboid(
            place(-8.0, -4.0, height),
            place(8.0, 4.0, height + 4.0),
            frame,
        );
    let thick = if is_heavy { 2.6 } else { 1.6 };
    // `a` runs along the leaf, from its hinge, and `b` through it.
    let leaf = |a: f32, b: f32, z: f32| match is_open {
        true => place(-6.0 + b + thick, 4.0 + a, z),
        false => place(-6.0 + a, b, z),
    };
    let mut plate = |from: [f32; 3], to: [f32; 3], material| {
        let (a, b) = (leaf(from[0], from[1], from[2]), leaf(to[0], to[1], to[2]));
        let min = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
        let max = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
        model = std::mem::take(&mut model).cuboid(min, max, material);
    };
    plate([0.0, -thick, 1.0], [12.0, thick, height], sheet);
    if is_heavy {
        for z in [5.0, 18.0, 31.0] {
            plate(
                [0.0, thick, z],
                [12.0, thick + 1.0, z + 2.0],
                plain(IRON).rusty(0.5),
            );
        }
        plate([4.0, thick, 21.0], [8.0, thick + 2.5, 29.0], plain(IRON));
    } else {
        plate([3.5, thick, 24.0], [8.5, thick + 0.4, 31.0], plain(GLASS));
        plate([9.0, thick, 15.0], [10.5, thick + 1.5, 19.0], plain(BRASS));
    }
    model.outlined()
}

/// Of the gate, in the hands of whoever took it off.
pub fn wheel() -> Model {
    let dead = plain(DENIM).grimy(1.0).snowed(0.5);
    Model::new()
        .capsule([-6.0, -9.0, 3.0], [-3.0, 3.0, 4.0], 3.6, dead)
        .capsule([-3.0, 3.0, 3.0], [-6.0, 12.0, 2.0], 2.0, dead)
        .capsule([-2.0, 3.0, 3.0], [1.0, 12.0, 2.0], 2.0, dead)
        .ellipsoid(
            [-6.5, -13.5, 4.0],
            [3.0, 3.0, 3.0],
            plain(LINEN).snowed(0.7),
        )
        .capsule([-3.0, -5.0, 4.0], [4.0, -2.0, 4.0], 1.4, dead)
        .cylinder(
            [5.0, 0.0, 1.0],
            2,
            6.5,
            2.2,
            plain(RED).grimy(0.8).rusty(0.4),
        )
        .cylinder([5.0, 0.0, 2.6], 2, 4.4, 0.8, plain(COAL))
        .cuboid([-1.0, -0.8, 3.0], [11.0, 0.8, 4.2], plain(RED).rusty(0.4))
        .cuboid([4.2, -6.0, 3.0], [5.8, 6.0, 4.2], plain(RED).rusty(0.4))
        .shadow([0.0, 0.0], [12.0, 14.0])
        .outlined()
}

/// The coal engine that makes the power.
pub fn engine(runs: bool) -> Model {
    let shell = textured(GREEN, Texture::Flaking(IRON))
        .grimy(1.0)
        .rusty(0.4);
    let fire = match runs {
        true => textured(EMBER, Texture::Glowing),
        false => plain(COAL),
    };
    let mut model = Model::new()
        .cuboid([-15.0, -7.0, 0.0], [15.0, 6.0, 5.0], CONCRETE)
        .cylinder([-13.0, -1.0, 15.0], 0, 9.0, 20.0, shell)
        .cuboid([-11.0, 6.0, 6.0], [-1.0, 8.6, 17.0], plain(IRON).rusty(0.3))
        .cuboid([-9.0, 8.4, 8.0], [-3.0, 9.0, 14.0], fire)
        .cylinder([-8.0, -2.0, 22.0], 2, 2.6, 26.0, plain(IRON).rusty(0.5))
        .cuboid([7.0, -5.0, 5.0], [14.0, 4.0, 18.0], plain(IRON))
        .cylinder([10.0, 4.0, 14.0], 1, 7.5, 2.5, STEEL.rusty(0.3))
        .cylinder([10.0, 6.4, 14.0], 1, 2.0, 1.2, plain(BRASS));
    for (index, x) in [8.0, 10.5, 13.0].into_iter().enumerate() {
        let light = match runs {
            true => textured(LAMPLIGHT, Texture::Glowing),
            false => plain(if index == 1 { RED } else { COAL }),
        };
        model = model.ellipsoid([x, 3.0, 19.0], [1.0, 1.0, 1.2], light);
    }
    model.shadow([0.0, 0.0], [20.0, 12.0]).outlined()
}

/// The ring in the middle of the hall, and what burns in it without a fire.
pub fn pit(is_full: bool) -> Model {
    let inside = match is_full {
        true => textured(GLARE, Texture::Glowing),
        false => plain(COAL),
    };
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 17.0, 5.0, CONCRETE)
        .cylinder(
            [0.0, 0.0, 5.0],
            2,
            14.0,
            5.0,
            textured(STONE, Texture::Plates(7.0, 5.0)),
        )
        .cylinder([0.0, 0.0, 10.0], 2, 10.0, 0.6, inside);
    for index in 0..8 {
        let around = std::f32::consts::TAU * (index as f32 + 0.5) / 8.0;
        let (x, y) = (12.0 * around.cos(), 12.0 * around.sin());
        model = model.cylinder([x, y, 10.0], 2, 1.3, 7.0, plain(OCHRE).grimy(0.8));
    }
    if is_full {
        model = model
            .cylinder([0.0, 0.0, 10.0], 2, 4.4, 20.0, inside)
            .cylinder([0.0, 0.0, 30.0], 2, 5.4, 3.0, STEEL)
            .cylinder([0.0, 0.0, 14.0], 2, 5.2, 1.4, STEEL)
            .cylinder([0.0, 0.0, 22.0], 2, 5.2, 1.4, STEEL)
            .capsule([0.0, 0.0, 33.0], [0.0, 0.0, 46.0], 1.0, plain(IRON));
    } else {
        model = model.capsule([0.0, 0.0, 38.0], [0.0, 0.0, 46.0], 1.0, plain(IRON));
    }
    model.shadow([0.0, 0.0], [21.0, 21.0]).outlined()
}

/// Lead, with two handles, and a window that nobody should look into.
pub fn case() -> Model {
    let lead = textured(STONE, Texture::Plates(6.0, 6.0)).grimy(0.7);
    let glare = textured(GLARE, Texture::Glowing);
    Model::new()
        .cuboid([-5.5, -5.5, 0.0], [5.5, 5.5, 12.0], lead)
        .cuboid([-6.2, -6.2, 0.0], [6.2, 6.2, 2.0], plain(IRON))
        .cuboid(
            [-6.2, -6.2, 11.0],
            [6.2, 6.2, 13.0],
            plain(OCHRE).grimy(0.8),
        )
        .cuboid([5.5, -2.5, 4.5], [6.1, 2.5, 8.5], glare)
        .cuboid([-2.5, 5.5, 4.5], [2.5, 6.1, 8.5], glare)
        .capsule([-3.0, 0.0, 13.0], [-3.0, 0.0, 16.0], 0.8, plain(IRON))
        .capsule([3.0, 0.0, 13.0], [3.0, 0.0, 16.0], 0.8, plain(IRON))
        .capsule([-3.0, 0.0, 16.0], [3.0, 0.0, 16.0], 0.9, plain(IRON))
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

/// One tile of the roof. Snow stays on it, but not over the hall.
pub fn roof_tile(is_bare: bool, has_vent: bool) -> Model {
    let slab = plain(STONE).grimy(1.0);
    let mut model = match is_bare {
        true => Model::new().cuboid([-8.0, -8.0, 46.0], [8.0, 8.0, 51.0], slab),
        false => Model::new()
            .cuboid([-8.0, -8.0, 46.0], [8.0, 8.0, 50.0], slab)
            .cuboid([-8.0, -8.0, 50.0], [8.0, 8.0, 53.0], plain(SNOW).grimy(0.4)),
    };
    if has_vent {
        model = model
            .cylinder([0.0, 0.0, 51.0], 2, 4.0, 9.0, STEEL)
            .cylinder([0.0, 0.0, 60.0], 2, 5.6, 2.0, STEEL)
            .cylinder([0.0, 0.0, 62.0], 2, 3.0, 0.5, plain(COAL));
    }
    model
}

/// Dials that all point to the end of the scale.
pub fn control_desk() -> Model {
    let sheet = textured(GREEN, Texture::Flaking(IRON))
        .grimy(0.9)
        .rusty(0.2);
    let mut model = Model::new()
        .cuboid([-15.0, -6.0, 0.0], [15.0, 6.0, 14.0], sheet)
        .cuboid([-15.0, -6.0, 14.0], [15.0, 7.0, 16.0], plain(IRON))
        .cuboid([-15.0, -7.0, 16.0], [15.0, -3.0, 30.0], sheet);
    for index in 0..5 {
        let x = -12.0 + index as f32 * 6.0;
        model = model
            .cylinder([x, -3.0, 25.0], 1, 2.2, 0.5, plain(LINEN))
            .cuboid([x, -2.6, 25.0], [x + 1.6, -2.2, 25.8], plain(RED))
            .cuboid(
                [x - 1.0, 1.0, 16.0],
                [x + 1.0, 3.0, 17.4],
                plain(match index % 3 {
                    0 => RED,
                    1 => BRASS,
                    _ => COAL,
                }),
            );
    }
    model.shadow([0.0, 0.0], [20.0, 11.0]).outlined()
}

/// Drums with a sign on them. One has run out.
pub fn drums() -> Model {
    let paint = textured(OCHRE, Texture::Flaking(RUST))
        .grimy(1.0)
        .rusty(0.5);
    let mut model = Model::new();
    for (x, y) in [(-3.5, -4.0), (4.0, -1.0), (-2.0, 4.5)] {
        model = model
            .cylinder([x, y, 0.0], 2, 3.7, 13.0, paint)
            .cylinder([x, y, 4.0], 2, 4.0, 1.0, plain(IRON))
            .cylinder([x, y, 9.0], 2, 4.0, 1.0, plain(IRON))
            .cylinder([x, y, 13.0], 2, 3.0, 0.4, plain(COAL));
    }
    model.shadow([0.0, 0.0], [10.0, 10.0]).outlined()
}

/// A glass as tall as a person, with somebody in it. The other one is empty, and the floor is wet.
pub fn glass_tank(is_broken: bool) -> Model {
    let foot = textured(IRON, Texture::Plates(6.0, 6.0)).grimy(0.8);
    let model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 7.5, 5.0, foot)
        .cylinder([0.0, 0.0, 36.0], 2, 7.5, 5.0, foot)
        .shadow([0.0, 0.0], [11.0, 11.0]);
    let model = match is_broken {
        true => model
            .cuboid([-6.0, -6.0, 5.0], [-5.0, 5.0, 36.0], plain(GLASS))
            .cuboid([-6.0, -6.0, 5.0], [5.0, -5.0, 36.0], plain(GLASS))
            .cuboid([5.0, -3.0, 5.0], [6.0, 0.0, 12.0], plain(ICE))
            .cuboid([-4.0, 5.0, 5.0], [-1.0, 6.0, 15.0], plain(ICE)),
        false => model
            .cylinder(
                [0.0, 0.0, 5.0],
                2,
                6.4,
                31.0,
                textured(TEAL, Texture::Glowing),
            )
            .capsule([5.2, 5.2, 11.0], [5.2, 5.2, 21.0], 2.2, plain(COAL))
            .ellipsoid([5.4, 5.4, 26.0], [2.2, 2.2, 2.8], plain(COAL)),
    };
    model.outlined()
}

/// A tin box with a tube on a wire.
pub fn counter() -> Model {
    Model::new()
        .cuboid([-5.0, -3.5, 0.0], [4.0, 3.5, 6.0], plain(OCHRE).grimy(0.7))
        .cuboid([-3.0, -2.0, 6.0], [1.0, 2.0, 6.6], plain(LINEN))
        .capsule([-4.0, 0.0, 9.0], [3.0, 0.0, 9.0], 0.8, plain(IRON))
        .capsule([6.0, -4.0, 1.5], [6.0, 5.0, 1.5], 1.4, plain(PALE))
        .outlined()
}
