//! What stands in the station that is on no map.

use super::{
    palette::*,
    raster::{Model, Ramp, Texture, plain, textured},
    wilds::{CONCRETE, STEEL},
};

/// The light that comes from the core.
const GLARE: Ramp = [0x0e3b6b, 0x1767a8, 0x2f9fe0, 0x7fd4ff, 0xe0f8ff];

/// A pair of sliding pocket doors spanning three floor tiles. The pistons retract into
/// the jambs, leaving the full striped sill clear. The paired lamps are visible either way.
/// `raised` is how much higher it is than on the flat picture.
pub fn door(along_x: bool, is_open: bool, is_heavy: bool, raised: f32) -> Model {
    let place = |a: f32, b: f32, z: f32| if along_x { [a, b, z] } else { [b, a, z] };
    let frame = STEEL.rusty(0.35);
    let paint = if is_heavy { OCHRE } else { TEAL };
    let sheet = textured(paint, Texture::Flaking(IRON))
        .grimy(0.6)
        .rusty(0.3);
    let hinge = textured(HULL, Texture::Plates(6.0, 7.0)).grimy(0.5);
    let bright = textured(if is_open { MAP_LIGHT } else { EMBER }, Texture::Glowing);
    let top = raised + if is_heavy { 47.0 } else { 41.0 };
    let mut model = Model::new()
        .cuboid(place(-28.0, -5.0, top), place(28.0, 5.0, top + 5.0), frame)
        .cuboid(
            place(-22.0, -5.4, top + 1.0),
            place(22.0, 5.4, top + 3.0),
            sheet,
        )
        .cuboid(place(-24.0, -7.0, 0.0), place(24.0, 7.0, 0.6), hinge);
    for side in [-1.0, 1.0] {
        let post = 25.0 * side;
        model = model
            .cuboid(
                place(post - 2.0, -5.0, 0.0),
                place(post + 2.0, 5.0, top),
                frame,
            )
            .cuboid(
                place(post - 2.6, -6.0, 3.0),
                place(post + 2.6, 6.0, 13.0),
                hinge,
            )
            .cuboid(
                place(post - 2.0, -5.5, 16.0),
                place(post + 2.0, 5.5, top - 5.0),
                sheet,
            )
            .cuboid(
                place(post - 1.0, -6.0, 23.0),
                place(post + 1.0, 6.0, top - 8.0),
                bright,
            );
        for i in -3..=3 {
            let at = i as f32 * 6.0;
            model = model.capsule(
                place(at - 1.0, side * 4.0, 0.8),
                place(at + 1.0, side * 6.0, 0.8),
                0.75,
                sheet,
            );
        }
        if is_open {
            continue;
        }
        let x = 11.6 * side;
        model = model
            .cuboid(place(x - 11.6, -2.5, 1.0), place(x + 11.6, 2.5, top), hinge)
            .cuboid(
                place(x - 10.0, -2.8, 3.0),
                place(x + 10.0, 2.8, top - 2.0),
                sheet,
            )
            .cuboid(
                place(x - 7.5, -3.1, top - 13.0),
                place(x + 7.5, 3.1, top - 6.0),
                frame,
            )
            .cuboid(
                place(x - 6.0, -3.3, top - 11.5),
                place(x + 6.0, 3.3, top - 7.5),
                plain(GLASS),
            );
        for z in [6.0, 18.0, top - 3.5] {
            model = model.cuboid(
                place(x - 10.0, -3.6, z),
                place(x + 10.0, 3.6, z + 1.6),
                frame,
            );
        }
        if is_heavy {
            for b in [-4.0, 4.0] {
                for z in [14.0, 21.0] {
                    model = model.capsule(
                        place(x + 6.0 * side, b, z),
                        place(x - 4.0 * side, b, z + 5.0),
                        1.5,
                        plain(IRON),
                    );
                }
            }
        }
    }
    if is_heavy && !is_open {
        let axis = usize::from(along_x);
        model = model
            .cylinder(place(0.0, -5.0, 21.0), axis, 7.5, 10.0, frame)
            .cylinder(place(0.0, -5.5, 21.0), axis, 5.8, 11.0, plain(COAL))
            .cylinder(place(0.0, -6.0, 21.0), axis, 2.4, 12.0, bright);
    }
    model.outlined()
}

/// A coolant pump with a wheel, a sight glass and two brass pipes going down into the floor.
pub fn pump(runs: bool) -> Model {
    let paint = textured(GREEN, Texture::Flaking(IRON)).grimy(0.4);
    let on = textured(if runs { MAP_LIGHT } else { EMBER }, Texture::Glowing);
    let mut model = Model::new()
        .cuboid([-8., -7., 0.], [8., 7., 4.], STEEL)
        .cylinder([0., -1., 4.], 2, 6.5, 23., paint)
        .cylinder([0., -1., 26.], 2, 7., 3., STEEL)
        .cylinder([0., -1., 29.], 2, 5., 9., on)
        .cylinder([0., -1., 38.], 2, 6., 2., STEEL)
        .cylinder([0., 5., 18.], 1, 6., 2., plain(RED))
        .cylinder([0., 7., 18.], 1, 4.5, 0.6, plain(COAL))
        .cuboid([-5., 7.6, 17.], [5., 8., 19.], plain(BRASS))
        .cuboid([-1., 7.6, 13.], [1., 8., 23.], plain(BRASS));
    for x in [-7., 7.] {
        model = model
            .cylinder([x, -2., 0.], 2, 1.6, 20., plain(BRASS))
            .capsule([x, -2., 20.], [0., -2., 20.], 1.6, plain(BRASS));
    }
    model.shadow([0., 0.], [11., 9.]).outlined()
}

/// Of the gate, in the hands of whoever took it off.
pub fn wheel(is_taken: bool) -> Model {
    let dead = plain(DENIM).grimy(1.0).snowed(0.5);
    let man = Model::new()
        .capsule([-6.0, -9.0, 3.0], [-3.0, 3.0, 4.0], 3.6, dead)
        .capsule([-3.0, 3.0, 3.0], [-6.0, 12.0, 2.0], 2.0, dead)
        .capsule([-2.0, 3.0, 3.0], [1.0, 12.0, 2.0], 2.0, dead)
        .ellipsoid(
            [-6.5, -13.5, 4.0],
            [3.0, 3.0, 3.0],
            plain(LINEN).snowed(0.7),
        )
        .capsule([-3.0, -5.0, 4.0], [4.0, -2.0, 4.0], 1.4, dead)
        .shadow([0.0, 0.0], [12.0, 14.0])
        .outlined();
    if is_taken {
        return man;
    }
    let paint = plain(RED).grimy(0.8).rusty(0.4);
    man.cylinder([5.0, 0.0, 1.0], 2, 6.5, 2.2, paint)
        .cylinder([5.0, 0.0, 2.6], 2, 4.4, 0.8, plain(COAL))
        .cuboid([-1.0, -0.8, 3.0], [11.0, 0.8, 4.2], paint)
        .cuboid([4.2, -6.0, 3.0], [5.8, 6.0, 4.2], paint)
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

/// The case keeps the green of the working cooling loop even after
/// the hall turns red. The slits meet at the corners for a side view.
pub fn case() -> Model {
    let lead = textured(STONE, Texture::Plates(6.0, 6.0)).grimy(0.7);
    let glare = textured(
        [0x0d5251, 0x188c87, 0x36d5ae, 0x7affdc, 0xecffff],
        Texture::Glowing,
    );
    Model::new()
        .cuboid([-5.5, -5.5, 0.0], [5.5, 5.5, 12.0], lead)
        .cuboid([-6.2, -6.2, 0.0], [6.2, 6.2, 2.0], plain(IRON))
        .cuboid(
            [-6.2, -6.2, 11.0],
            [6.2, 6.2, 13.0],
            plain(OCHRE).grimy(0.8),
        )
        .cuboid([-5.8, -5.8, 8.], [5.8, 5.8, 10.], glare)
        .cuboid([5.5, -2.5, 3.5], [6.1, 2.5, 9.], glare)
        .cuboid([-2.5, 5.5, 3.5], [2.5, 6.1, 9.], glare)
        .cuboid([-4., 2.5, 13.], [4., 4.5, 13.6], glare)
        .cuboid([-4., -4.5, 13.], [4., -2.5, 13.6], glare)
        .capsule([-3.0, 0.0, 13.0], [-3.0, 0.0, 16.0], 0.8, plain(IRON))
        .capsule([3.0, 0.0, 13.0], [3.0, 0.0, 16.0], 0.8, plain(IRON))
        .capsule([-3.0, 0.0, 16.0], [3.0, 0.0, 16.0], 0.9, plain(IRON))
        .shadow([0.0, 0.0], [9.0, 9.0])
        .outlined()
}

/// On the roof.
pub fn vent() -> Model {
    Model::new()
        .cylinder([0.0, 0.0, 0.0], 2, 4.0, 10.0, STEEL)
        .cylinder([0.0, 0.0, 10.0], 2, 5.6, 2.0, STEEL)
        .cylinder([0.0, 0.0, 12.0], 2, 3.0, 0.5, plain(COAL))
        .shadow([0.0, 0.0], [7.0, 7.0])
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
