//! What is left of the city. The towers outlived everybody who had a key to them, and here and there the
//! light is still on.

use bevy::prelude::*;

use super::{
    palette::*,
    raster::{Material, Model, Texture, cut, noise, plain, textured},
    wilds::{CONCRETE, DRIFTED, STEEL, banked},
};

/// How many different towers there are.
pub const SKYSCRAPERS: u8 = 4;
/// How many different houses there are along the streets.
pub const STREET_HOUSES: u8 = 2;

const LIT: Material = textured(LAMPLIGHT, Texture::Glowing);
const DARK: Material = plain(GLASS).grimy(0.5).snowed(0.1);

/// Up to where a tower has the same width: half of what it covers there, and its height, in pixels.
type Step = ([f32; 2], f32);

struct Plan {
    steps: &'static [Step],
    /// Width of a bay and height of a storey.
    bay: [f32; 2],
    /// One window in so many still has light.
    lit: f32,
}

const fn plan(kind: u8) -> Plan {
    match kind {
        // Flats, as wide as a street is long.
        0 => Plan {
            steps: &[([28.0, 44.0], 256.0)],
            bay: [11.0, 16.0],
            lit: 0.05,
        },
        // Offices behind glass.
        1 => Plan {
            steps: &[([34.0, 34.0], 288.0)],
            bay: [8.5, 16.0],
            lit: 0.035,
        },
        // Older than the others, and narrower with every step.
        2 => Plan {
            steps: &[
                ([38.0, 38.0], 108.0),
                ([30.0, 30.0], 198.0),
                ([19.0, 19.0], 270.0),
            ],
            bay: [12.0, 18.0],
            lit: 0.05,
        },
        // Nobody has finished this one.
        _ => Plan {
            steps: &[([32.0, 38.0], 144.0)],
            bay: [12.0, 18.0],
            lit: 0.03,
        },
    }
}

/// Half of what a tower covers, in tiles, and how high it is in pixels without what stands on its roof.
pub fn size_of(kind: u8) -> (Vec2, f32) {
    let steps = plan(kind).steps;
    let height = match kind {
        3 => BARE_UP_TO,
        _ => steps[steps.len() - 1].1,
    };
    (Vec2::from(steps[0].0) / 16.0, height)
}

/// The windows with light in them: the side of the tower, their lower corner on it and their size. They
/// lie on the windows that `Texture::Panels` paints.
fn lights(kind: u8) -> Vec<(Vec3, Vec3)> {
    let Plan { steps, bay, lit } = plan(kind);
    let [wide, high] = bay;
    let mut lights = Vec::new();
    let mut from = 0.0;
    for &([x, y], to) in steps {
        // The texture counts the bays along x from another place.
        for (side, half, start) in [(0, y, 0.0), (1, x, 57.0), (2, y, 0.0), (3, x, 57.0)] {
            let bays = ((start - half) / wide).ceil() as i32..((start + half) / wide) as i32;
            for storey in (from / high) as i32 + 1..(to / high) as i32 {
                for bay in bays.clone() {
                    let seed = i32::from(kind) * 57 + side * 19;
                    if noise(bay * 7 + seed, storey * 13 + seed) > lit {
                        continue;
                    }
                    let along = (bay as f32 + 0.25) * wide - start;
                    let z = (storey as f32 + 0.34) * high;
                    let size = [wide * 0.5, high * 0.46];
                    lights.push(match side {
                        0 => (Vec3::new(x, along, z), Vec3::new(0.6, size[0], size[1])),
                        1 => (Vec3::new(along, y, z), Vec3::new(size[0], 0.6, size[1])),
                        2 => (
                            Vec3::new(-x - 0.6, along, z),
                            Vec3::new(0.6, size[0], size[1]),
                        ),
                        _ => (
                            Vec3::new(along, -y - 0.6, z),
                            Vec3::new(size[0], 0.6, size[1]),
                        ),
                    });
                }
            }
        }
        from = to;
    }
    lights
}

/// The windows with light on the side away from the train or towards it, in pixels from where the tower
/// stands.
pub fn lit_storeys(kind: u8) -> impl Iterator<Item = Vec3> {
    let half = plan(kind).steps[0].0[0];
    lights(kind)
        .into_iter()
        .filter(move |(at, _)| at.x == half)
        .map(|(at, size)| at + size / 2.0)
}

const BARE_UP_TO: f32 = 252.0;

/// A tower with rows of windows, most of them dark. Most of the time its top is out of the picture.
pub fn skyscraper(kind: u8) -> Model {
    let Plan { steps, bay, .. } = plan(kind);
    let face = match kind {
        0 => textured(PANEL, Texture::Panels(bay[0], bay[1])),
        1 => textured(GLASS, Texture::Plates(bay[0], bay[1])),
        2 => textured(BRICK, Texture::Panels(bay[0], bay[1])),
        _ => textured(STONE, Texture::Panels(bay[0], bay[1])),
    };
    let face = face
        .grimy(1.0)
        .snowed(0.2)
        .stained_from(f32::from(kind) * 71.0);
    let ledge = CONCRETE.snowed(0.8);
    let mut model = Model::new();
    let mut from = 0.0;
    for &([x, y], to) in steps {
        model = model.cuboid([-x, -y, from], [x, y, to], face).cuboid(
            [-x - 1.5, -y - 1.5, to],
            [x + 1.5, y + 1.5, to + 4.0],
            ledge,
        );
        from = to;
    }
    let ([x, y], _) = steps[0];
    let (_, top) = size_of(kind);
    model = match kind {
        0 => {
            // The staircase between the flats, and the balconies of whoever had one.
            for storey in 2..16 {
                let z = storey as f32 * bay[1];
                let rail = CONCRETE.snowed(0.3).stained_from(z);
                model = model.cuboid([x, -33.0, z], [x + 4.0, -22.0, z + 5.0], rail);
                if storey % 5 != 3 {
                    model = model.cuboid([x, 22.0, z], [x + 4.0, 33.0, z + 5.0], rail);
                }
            }
            model
                .cuboid([x, -5.0, 0.0], [x + 1.5, 5.0, top], CONCRETE)
                .cuboid([-16.0, -20.0, top + 4.0], [8.0, 6.0, top + 20.0], ledge)
                .cylinder([4.0, 26.0, top + 4.0], 2, 8.0, 14.0, STEEL.snowed(0.6))
                .capsule(
                    [-8.0, -8.0, top + 20.0],
                    [-8.0, -8.0, top + 44.0],
                    0.8,
                    STEEL,
                )
        }
        1 => {
            // Every storey ends in a band of steel, and the corners are open to the wind.
            let band = plain(HULL).grimy(0.8).snowed(0.25);
            for storey in 1..18 {
                let z = storey as f32 * bay[1];
                model = model.cuboid(
                    [-x - 0.8, -y - 0.8, z - 2.0],
                    [x + 0.8, y + 0.8, z + 1.0],
                    band,
                );
            }
            for (a, b) in [(-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let at = [a * x - 1.5, b * y - 1.5];
                model = model.cuboid([at[0], at[1], 0.0], [at[0] + 3.0, at[1] + 3.0, top], STEEL);
            }
            // Some of the panes lie in the street.
            for (at, storey) in [(-22.0, 5), (6.0, 9), (-6.0, 14)] {
                let z = storey as f32 * bay[1];
                let hole = plain(COAL);
                model = model
                    .cuboid([x, at, z + 1.0], [x + 0.7, at + 16.0, z + 14.0], hole)
                    .cuboid([at, y, z - 31.0], [at + 16.0, y + 0.7, z - 18.0], hole);
            }
            model
                .carved(
                    [-x, -y, top + 4.0],
                    [x, y, top + 26.0],
                    &[cut([0.0, 0.6, 1.0], [0.0, -y, top + 26.0])],
                    face,
                )
                .capsule(
                    [-20.0, -20.0, top + 14.0],
                    [-20.0, -20.0, top + 52.0],
                    1.0,
                    STEEL,
                )
        }
        2 => {
            // Ribs up to the first step, and a point that says who had the money.
            for along in [-24.0, 0.0, 24.0] {
                model = model
                    .cuboid(
                        [x, along - 1.5, 0.0],
                        [x + 2.0, along + 1.5, 112.0],
                        CONCRETE,
                    )
                    .cuboid(
                        [along - 1.5, y, 0.0],
                        [along + 1.5, y + 2.0, 112.0],
                        CONCRETE,
                    );
            }
            let copper = plain(TEAL).grimy(0.9).snowed(0.4);
            model
                .cuboid([-12.0, -12.0, top + 4.0], [12.0, 12.0, top + 16.0], ledge)
                .cuboid([-7.0, -7.0, top + 16.0], [7.0, 7.0, top + 28.0], copper)
                .capsule([0.0, 0.0, top + 28.0], [0.0, 0.0, top + 56.0], 1.4, copper)
        }
        _ => {
            // Bare floors on bare pillars, with the crane that was to finish them.
            let (_, done) = steps[0];
            let slab = CONCRETE.snowed(0.7);
            let mut z = done + 4.0;
            while z < BARE_UP_TO {
                for a in [-1.0, 0.0, 1.0] {
                    for b in [-1.0, 0.0, 1.0] {
                        let at = [a * (x - 4.0), b * (y - 4.0)];
                        model = model.cuboid(
                            [at[0] - 2.0, at[1] - 2.0, z],
                            [at[0] + 2.0, at[1] + 2.0, z + 16.0],
                            CONCRETE,
                        );
                    }
                }
                model = model.cuboid([-x, -y, z + 16.0], [x, y, z + 18.5], slab.stained_from(z));
                z += 18.5;
            }
            for along in [-30.0, -12.0, 9.0, 27.0] {
                model = model.capsule(
                    [x - 4.0, along, z],
                    [x - 3.0, along + 1.0, z + 9.0],
                    0.7,
                    plain(RUST),
                );
            }
            let yellow = textured(OCHRE, Texture::Flaking(RUST)).snowed(0.2);
            model
                .cuboid([-12.0, -4.0, z], [-6.0, 2.0, z + 34.0], yellow)
                .cuboid([-11.0, -34.0, z + 30.0], [-7.0, 40.0, z + 34.0], yellow)
                .cuboid([-13.0, -34.0, z + 24.0], [-5.0, -24.0, z + 32.0], CONCRETE)
                .capsule(
                    [-9.0, 34.0, z + 30.0],
                    [-9.0, 34.0, z + 8.0],
                    0.7,
                    plain(COAL),
                )
        }
    };
    for (at, size) in lights(kind) {
        model = model.cuboid(at.into(), (at + size).into(), LIT);
    }
    // The way in, under a roof that keeps nothing off.
    let step = if kind == 1 { 30.0 } else { 24.0 };
    model = model
        .cuboid(
            [x, -10.0, 0.0],
            [x + 1.2, 10.0, step - 3.0],
            plain(COAL).snowed(0.2),
        )
        .cuboid([x, -14.0, step - 3.0], [x + 12.0, 14.0, step], ledge)
        .ellipsoid([x + 5.0, 26.0, 0.0], [15.0, 26.0, 13.0], DRIFTED)
        .ellipsoid([4.0, y + 4.0, 0.0], [32.0, 12.0, 12.0], DRIFTED);
    model
}

/// Shops with flats on top of them. Both sides of a street are made of these.
pub fn street_house(kind: u8) -> Model {
    let (x, y) = (22.0, 60.0);
    let (ramp, storeys, awning) = match kind {
        0 => (BRICK, 3, RED),
        _ => (PANEL, 2, TEAL),
    };
    let (shop, high) = (26.0, 26.0);
    let top = shop + storeys as f32 * high;
    let face = textured(ramp, Texture::Panels(15.0, high))
        .grimy(1.0)
        .snowed(0.25);
    let ledge = CONCRETE.snowed(0.85);
    // The flats begin where a panel does, so that no window is cut in two.
    let mut model = Model::new()
        .cuboid(
            [-x, -y, 0.0],
            [x, y, shop],
            plain(STONE).grimy(1.0).snowed(0.4),
        )
        .cuboid([-x, -y, shop], [x, y, top], face)
        .cuboid([-x - 1.0, -y, shop], [x + 2.0, y + 1.0, shop + 2.0], ledge)
        .cuboid([-x - 2.0, -y, top], [x + 2.5, y + 2.0, top + 4.0], ledge);
    for (index, at) in [-56.0, -16.0, 24.0].into_iter().enumerate() {
        let is_boarded = index as u8 == kind;
        // One pane is still whole, one is boarded up, and behind the last there is nothing.
        let pane = match (is_boarded, index) {
            (true, _) => textured(WOOD, Texture::Planks(2, 4.0)).grimy(1.0),
            (_, 2) => plain(COAL),
            _ => DARK,
        };
        model = model
            .cuboid([x, at, 5.0], [x + 0.8, at + 24.0, 21.0], pane)
            .cuboid([x, at + 11.5, 5.0], [x + 1.4, at + 12.5, 21.0], STEEL)
            .cuboid([x, at + 26.0, 0.0], [x + 0.8, at + 33.0, 20.0], plain(COAL))
            .cuboid(
                [x, at, 22.0],
                [x + 1.6, at + 33.0, 27.0],
                textured(awning, Texture::Flaking(STONE))
                    .grimy(1.0)
                    .snowed(0.2),
            );
        if index != 1 {
            model = model.carved(
                [x, at, 17.0],
                [x + 11.0, at + 24.0, 22.0],
                &[cut([0.4, 0.0, 1.0], [x, 0.0, 22.0])],
                textured(awning, Texture::Folds(6.0)).grimy(1.0).snowed(0.5),
            );
        }
    }
    let (bay, storey) = if kind == 0 { (1, 2) } else { (-3, 2) };
    let from = [(bay as f32 + 0.25) * 15.0, (storey as f32 + 0.34) * high];
    model
        .cuboid(
            [x, from[0], from[1]],
            [x + 0.6, from[0] + 7.5, from[1] + 12.0],
            LIT,
        )
        .cuboid(
            [-8.0, -30.0, top + 4.0],
            [2.0, -20.0, top + 17.0],
            textured(BRICK, Texture::Bricks),
        )
        .ellipsoid([x + 4.0, 34.0, 0.0], [11.0, 30.0, 10.0], DRIFTED)
        .ellipsoid([0.0, y + 3.0, 0.0], [24.0, 9.0, 9.0], DRIFTED)
}

/// Bends over the road. It has been dark for years.
pub fn street_lamp() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 2.4, 9.0, STEEL)
        .capsule([0.0, 0.0, 6.0], [0.0, 0.0, 78.0], 1.3, STEEL)
        .capsule([0.0, 0.0, 78.0], [9.0, 0.0, 88.0], 1.1, STEEL)
        .capsule([9.0, 0.0, 88.0], [20.0, 0.0, 88.0], 1.1, STEEL)
        .cuboid([15.0, -2.5, 84.5], [26.0, 2.5, 88.5], STEEL.snowed(0.9))
        .cuboid([16.0, -2.0, 83.5], [25.0, 2.0, 84.5], plain(GLASS))
        .ellipsoid([0.0, 0.0, -1.0], [9.0, 9.0, 6.0], DRIFTED)
}

/// Its three eyes are out, and nobody waits for them any more.
pub fn traffic_light() -> Model {
    let case = plain(COAL).grimy(0.6).snowed(0.4);
    let mut model = Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 3.0, 5.0, CONCRETE)
        .capsule([0.0, 0.0, 4.0], [0.0, 0.0, 46.0], 1.2, STEEL)
        .cuboid([-3.5, -3.5, 40.0], [3.5, 3.5, 62.0], case)
        .cuboid([-4.5, -4.5, 62.0], [4.5, 4.5, 63.5], plain(SNOW).grimy(0.5));
    for (ramp, z) in [(RED, 54.5), (OCHRE, 48.0), (GREEN, 41.5)] {
        let glass = plain(ramp).grimy(0.6);
        model = model
            .cuboid([3.5, -2.2, z], [4.2, 2.2, z + 4.6], glass)
            .cuboid([-2.2, 3.5, z], [2.2, 4.2, z + 4.6], glass)
            .cuboid([3.5, -2.8, z + 4.6], [6.5, 2.8, z + 5.4], case)
            .cuboid([-2.8, 3.5, z + 4.6], [2.8, 6.5, z + 5.4], case);
    }
    model.ellipsoid([0.0, 0.0, -1.0], [8.0, 8.0, 5.0], DRIFTED)
}

/// The unlit lenses are still there behind the two sets of visors. A
/// service loop leaves the back of the box and goes into the post.
pub(super) fn signal() -> Model {
    let black = plain(COAL).grimy(0.7);
    let cast = plain(IRON).rusty(0.3);
    let mut m = traffic_light()
        .cylinder([0., 0., 5.], 2, 2.45, 6., cast)
        .cylinder([0., 0., 10.], 2, 2.7, 0.85, plain(BRASS))
        .cylinder([0., 0., 32.], 2, 1.6, 1.6, plain(OCHRE))
        .cylinder([0., 0., 37.], 2, 2.4, 3.48, cast)
        .cuboid([-4., -3., 42.], [-3., 2., 59.], cast)
        .capsule([-3.5, 0., 43.], [-5., 0., 33.], 0.45, black)
        .capsule([-5., 0., 33.], [-2.4, 0., 25.], 0.46, black)
        .capsule([-2.4, 0., 25.], [0., 0., 24.], 0.43, black);
    for axis in 0..2 {
        let at = |a, b, z| if axis == 0 { [a, b, z] } else { [b, a, z] };
        for (ramp, z) in [(RED, 56.8), (OCHRE, 50.3), (GREEN, 43.8)] {
            m = m
                .cylinder(at(4., 0., z), axis, 3.1, 0.74, black)
                .cylinder(at(4.6, 0., z), axis, 2.66, 0.88, cast)
                .cylinder(at(5.4, 0., z), axis, 2.27, 0.38, plain(ramp).rusty(0.02))
                .cuboid(at(4.1, -3., z + 2.66), at(8.6, 3., z + 3.1), cast);
            for side in [-1., 1.] {
                m = m.capsule(
                    at(4.3, 2.77 * side, z),
                    at(8., 2.7 * side, z + 2.7),
                    0.45,
                    cast,
                );
            }
        }
    }
    m
}

/// Half of what a tram and a bus cover, in pixels.
pub const TRAM_HALF: Vec2 = Vec2::new(17.0, 68.0);
pub const BUS_HALF: Vec2 = Vec2::new(17.0, 38.0);

/// Something long with a row of windows on both sides and one at each end.
fn carriage(half: Vec2, paint: Material, windows: i32) -> Model {
    let Vec2 { x, y } = half;
    let roof = plain(PALE).grimy(1.0).snowed(0.95);
    let mut model = Model::new()
        .cuboid(
            [-x + 2.0, -y + 5.0, 0.0],
            [x - 2.0, y - 5.0, 8.0],
            plain(COAL).snowed(0.4),
        )
        .cuboid([-x, -y, 7.0], [x, y, 24.0], paint)
        .cuboid(
            [-x, -y, 24.0],
            [x, y, 44.0],
            plain(LINEN).grimy(1.0).rusty(0.3),
        )
        .cuboid([-x + 1.0, -y + 1.0, 44.0], [x - 1.0, y - 1.0, 47.0], roof);
    let every = (y * 2.0 - 6.0) / windows as f32;
    for window in 0..windows {
        let from = -y + 5.0 + window as f32 * every;
        let to = from + every - 4.0;
        // Where the glass is gone it is darker, and where somebody got on there is no wall below it.
        let is_door = window % 4 == 1;
        let state = noise(window * 5, windows);
        let glass = if state > 0.6 { plain(COAL) } else { DARK };
        let sill = if is_door { 9.0 } else { 27.0 };
        for (near, far) in [(x, x + 0.6), (-x - 0.6, -x)] {
            model = model.cuboid([near, from, sill], [far, to, 40.0], glass);
        }
    }
    for (near, far) in [(y, y + 0.6), (-y - 0.6, -y)] {
        model = model.cuboid([-x + 4.0, near, 25.0], [x - 4.0, far, 41.0], DARK);
    }
    model
}

/// It stopped between two stops when the wires went dead.
pub fn tram() -> Model {
    let Vec2 { x, y } = TRAM_HALF;
    let paint = textured(RED, Texture::Flaking(RUST))
        .grimy(1.0)
        .snowed(0.35);
    let model = carriage(TRAM_HALF, paint, 9)
        .cuboid([-7.0, -20.0, 47.0], [7.0, 2.0, 51.0], STEEL.snowed(0.8))
        // The arm still reaches for the wire.
        .capsule([0.0, -14.0, 50.0], [0.0, 8.0, 62.0], 0.8, STEEL)
        .capsule([0.0, 8.0, 62.0], [0.0, -6.0, 74.0], 0.8, STEEL)
        .capsule([-9.0, -6.0, 74.0], [9.0, -6.0, 74.0], 0.8, STEEL)
        .cuboid([-3.0, y, 13.0], [3.0, y + 1.2, 18.0], plain(PALE));
    banked(model, [x + 4.0, y])
        .ellipsoid([x + 3.0, -30.0, 0.0], [10.0, 34.0, 11.0], DRIFTED)
        .shadow([0.0, 0.0], [x + 5.0, y + 6.0])
}

/// Burnt out from the front, with snow on the seats.
pub fn bus() -> Model {
    let Vec2 { x, y } = BUS_HALF;
    let paint = textured(OCHRE, Texture::Flaking(IRON))
        .grimy(1.0)
        .rusty(0.5)
        .snowed(0.4);
    let burnt = plain(COAL).grimy(1.0).rusty(0.7);
    let mut model = carriage(BUS_HALF, paint, 5)
        .cuboid([-x - 0.7, 14.0, 7.0], [x + 0.7, y + 0.7, 43.0], burnt)
        .cuboid(
            [-x + 4.0, y + 0.7, 24.0],
            [x - 4.0, y + 1.2, 39.0],
            plain(GLASS),
        )
        .cuboid([x + 0.7, 18.0, 24.0], [x + 1.2, 34.0, 39.0], plain(GLASS));
    for along in [-24.0, 24.0] {
        for near in [-x, x - 5.0] {
            model = model.cylinder([near, along, 7.0], 0, 7.0, 5.6, plain(RUBBER));
        }
    }
    banked(model, [x + 4.0, y])
        .ellipsoid([x + 2.0, -8.0, 0.0], [9.0, 22.0, 9.0], DRIFTED)
        .shadow([0.0, 0.0], [x + 5.0, y + 6.0])
}
