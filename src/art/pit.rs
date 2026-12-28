//! The pit in the hill, from outside and from within.

pub mod mine;

use bevy::prelude::*;

use super::{
    halts::{TO_BACK, TO_FRONT, TO_LEFT, TO_RIGHT},
    palette::*,
    raster::{DIGITS, Material, Model, Texture, cut, plain, textured},
    wilds::{DRIFTED, STEEL},
};

const ROCK: Material = plain(STONE).grimy(1.0);
const TIMBER: Material = textured(DARK_WOOD, Texture::Planks(2, 9.0)).grimy(0.6);
/// How high the rock is cut open around the gallery.
pub const CEILING: f32 = 56.0;

/// The side of the gallery: rock behind boards, with a seam that somebody has followed.
pub fn wall(arms: u8, is_near: bool, worn: u8) -> Model {
    let rock = ROCK.stained_from(f32::from(worn) * 47.0);
    let mut rng = fastrand::Rng::with_seed(u64::from(worn) * 17 + u64::from(arms));
    let mut model = Model::new();
    let sides = [
        (TO_LEFT, Vec2::NEG_X),
        (TO_RIGHT, Vec2::X),
        (TO_BACK, Vec2::NEG_Y),
        (TO_FRONT, Vec2::Y),
    ];
    let block = |model: Model, way: Vec2, from: f32, to: f32, thick: f32, z: [f32; 2], what| {
        let (a, b) = (way * from, way * to);
        let half = way.perp().abs() * thick;
        let (min, max) = (a.min(b) - half, a.max(b) + half);
        model.cuboid(min.extend(z[0]).into(), max.extend(z[1]).into(), what)
    };
    if is_near {
        // Cut down, or nobody would see into it.
        model = model.cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, 6.0 + rng.f32() * 3.0], rock);
        for (side, way) in sides {
            if arms & side != 0 {
                let high = 5.0 + rng.f32() * 4.0;
                model = block(model, way, 4.0, 8.0, 5.0, [0.0, high], rock);
            }
        }
        return model;
    }
    model = model.cuboid([-5.0, -5.0, 0.0], [5.0, 5.0, CEILING], rock);
    for (side, way) in sides {
        if arms & side == 0 {
            continue;
        }
        model = block(model, way, 4.0, 8.0, 5.0, [0.0, CEILING], rock);
        // The seam comes out of the rock a little.
        let low = 14.0 + rng.f32() * 6.0;
        let seam = plain(COAL).grimy(0.2);
        model = block(model, way, 0.0, 8.0, 5.8, [low, low + 7.0], seam);
        if worn != 1 {
            let board = low + 14.0 + rng.f32() * 5.0;
            model = block(model, way, 0.0, 8.0, 6.4, [board, board + 5.0], TIMBER);
        }
    }
    if worn == 0 {
        model = model.cuboid([-7.0, -7.0, 0.0], [7.0, 7.0, 0.5], rock);
    }
    model
}

/// Two posts and the beam that lies on them, right across the gallery.
pub fn props(along_x: bool) -> Model {
    let place = |a: f32, b: f32, z: f32| if along_x { [a, b, z] } else { [b, a, z] };
    let mut model = Model::new();
    for a in [-50.0, 0.0] {
        // Where the props stand is the near end.
        model = model.cuboid(place(a - 2.0, -2.0, 0.0), place(a + 2.0, 2.0, 50.0), TIMBER);
    }
    model
        .cuboid(
            place(-54.0, -2.5, 50.0),
            place(4.0, 2.5, 55.0),
            TIMBER.stained_from(30.0),
        )
        .capsule(
            place(-48.0, 0.0, 40.0),
            place(-41.0, 0.0, 50.0),
            1.3,
            TIMBER,
        )
        .capsule(place(-2.0, 0.0, 40.0), place(-9.0, 0.0, 50.0), 1.3, TIMBER)
}

/// The hill with the mouth of the pit in its foot and the wheel on its top. It stands at the corner
/// beside the platform, and rises so slowly there that it hides nobody.
pub fn hill() -> Model {
    const WIDE: f32 = 420.0;
    const DEEP: f32 = 250.0;
    let slope = |normal: [f32; 3], through: [f32; 3]| cut(normal, through);
    let face = plain(STONE).grimy(1.0).snowed(0.3);
    let mut model = Model::new()
        // The snow on it, and the bare rock at its front.
        .carved(
            [0.0, -DEEP, 0.0],
            [WIDE, 0.0, 54.0],
            &[
                slope([-0.62, 0.0, 1.0], [0.0, 0.0, 0.0]),
                slope([-0.5, 0.6, 1.0], [40.0, 0.0, 24.0]),
                slope([0.62, 0.2, 1.0], [WIDE, 0.0, 0.0]),
                slope([0.05, 0.55, 1.0], [120.0, 0.0, 40.0]),
                slope([0.0, -0.6, 1.0], [0.0, -DEEP, 0.0]),
                slope([0.45, -0.45, 1.0], [WIDE - 20.0, 20.0 - DEEP, 0.0]),
                slope([0.4, 0.35, 1.0], [WIDE - 20.0, 0.0, 4.0]),
            ],
            DRIFTED,
        )
        .carved(
            [30.0, -30.0, 0.0],
            [WIDE - 40.0, 3.0, 46.0],
            &[
                slope([-1.0, 0.3, 0.8], [36.0, 0.0, 8.0]),
                slope([0.15, 1.0, 0.3], [150.0, 2.0, 12.0]),
                slope([0.8, 0.5, 0.6], [WIDE - 60.0, 0.0, 10.0]),
            ],
            face,
        );
    // Long swells under the snow. Their middle lies deep in the ground, so they rise slowly.
    for (x, y, radii, top) in [
        (128.0, -118.0, [128.0, 95.0, 110.0], 76.0),
        (250.0, -136.0, [150.0, 104.0, 140.0], 98.0),
        (325.0, -90.0, [96.0, 82.0, 90.0], 72.0),
        (84.0, -186.0, [86.0, 56.0, 80.0], 56.0),
        (196.0, -60.0, [110.0, 54.0, 80.0], 64.0),
        (318.0, -186.0, [96.0, 56.0, 90.0], 66.0),
    ] {
        model = model.ellipsoid([x, y, top - radii[2]], radii, DRIFTED);
    }
    for (x, wide, high) in [
        (150.0, 26.0, 30.0),
        (196.0, 34.0, 40.0),
        (258.0, 30.0, 32.0),
        (306.0, 34.0, 36.0),
        (350.0, 22.0, 18.0),
    ] {
        model = model.carved(
            [x - wide, -20.0, 0.0],
            [x + wide, 10.0, high],
            &[
                slope([0.5, 1.0, 0.6], [x, 8.0, high * 0.4]),
                slope([-0.7, 0.6, 0.8], [x - wide * 0.5, 4.0, high * 0.6]),
            ],
            face.stained_from(x),
        );
    }
    // Rock from which the wind has taken the snow.
    for (x, y, half, z, high) in [
        (92.0, -150.0, [20.0, 8.0], 60.0, 14.0),
        (306.0, -104.0, [26.0, 9.0], 78.0, 16.0),
        (150.0, -206.0, [18.0, 7.0], 56.0, 14.0),
        (364.0, -150.0, [16.0, 8.0], 56.0, 18.0),
        (246.0, -54.0, [18.0, 7.0], 56.0, 12.0),
    ] {
        let [wide, deep] = half;
        model = model.carved(
            [x - wide, y - deep, z - 24.0],
            [x + wide, y + deep, z + high],
            &[
                slope([-0.6, 0.5, 1.0], [x - wide * 0.3, y, z + high * 0.6]),
                slope([0.8, 0.7, 1.0], [x + wide * 0.3, y, z + high * 0.4]),
                slope([0.1, 1.0, 0.5], [x, y + deep * 0.6, z]),
            ],
            face.stained_from(x),
        );
    }
    // What they brought up and did not want, beside the shaft.
    for (x, y, wide, high, top) in [
        (150.0, -62.0, 38.0, 28.0, 92.0),
        (182.0, -44.0, 24.0, 17.0, 74.0),
        (296.0, -70.0, 32.0, 24.0, 92.0),
    ] {
        let steep = high / wide;
        let sides = [0.3, 1.2, 2.2, 3.3, 4.4, 5.4].map(|turn: f32| {
            let way = Vec2::from_angle(turn) * steep;
            slope([way.x, way.y, 1.0], [x, y, top])
        });
        model = model.carved(
            [x - wide - 14.0, y - wide - 14.0, top - high - 26.0],
            [x + wide + 14.0, y + wide + 14.0, top - 2.0],
            &sides,
            plain(COAL).grimy(1.0).snowed(0.45).stained_from(x),
        );
    }
    // Drifts at its foot.
    for x in [30.0, 150.0, 230.0, 300.0, 370.0] {
        model = model.ellipsoid([x, 6.0, 0.0], [30.0, 10.0, 8.0], DRIFTED);
    }
    mouth(headframe(model, Vec3::new(222.0, -104.0, 84.0)))
}

/// The mouth is dark, and a track runs out of it.
fn mouth(model: Model) -> Model {
    let beam = TIMBER.snowed(0.15);
    let mut model = model
        .cuboid(
            [56.0, -26.0, 0.0],
            [120.0, 3.5, 49.0],
            plain(STONE).grimy(1.0).snowed(0.3),
        )
        .cuboid([64.0, -20.0, 0.0], [112.0, 4.5, 42.0], plain([0x040507; 5]))
        .cuboid([58.0, 0.0, 0.0], [64.0, 9.0, 44.0], beam)
        .cuboid([112.0, 0.0, 0.0], [118.0, 9.0, 44.0], beam)
        .cuboid(
            [54.0, -1.0, 42.0],
            [122.0, 10.0, 49.0],
            beam.stained_from(20.0),
        )
        .cuboid(
            [54.0, -1.0, 49.0],
            [122.0, 11.0, 50.5],
            plain(SNOW).grimy(0.4),
        )
        .capsule([66.0, 6.5, 34.0], [73.0, 6.5, 42.0], 1.6, beam)
        .capsule([110.0, 6.5, 34.0], [103.0, 6.5, 42.0], 1.6, beam)
        // The number of the pit.
        .cuboid(
            [79.0, 10.0, 40.0],
            [97.0, 11.0, 55.0],
            plain(LINEN).grimy(0.9).rusty(0.2),
        );
    for row in 0..5 {
        for column in 0..3 {
            if DIGITS[4] >> (14 - (row * 3 + column)) & 1 == 1 {
                let (x, z) = (84.0 + column as f32 * 2.6, 51.0 - row as f32 * 2.2);
                model = model.cuboid([x, 11.0, z], [x + 2.6, 11.4, z + 2.2], plain(COAL));
            }
        }
    }
    // The next frame, further in, as far as one can see it.
    let far = plain(DARK_WOOD).grimy(1.0);
    model
        .cuboid([70.0, 4.5, 0.0], [72.5, 4.8, 36.0], far)
        .cuboid([103.5, 4.5, 0.0], [106.0, 4.8, 36.0], far)
        .cuboid([70.0, 4.5, 35.0], [106.0, 4.8, 38.0], far)
}

/// The wheel that once turned over the shaft.
fn headframe(mut model: Model, at: Vec3) -> Model {
    let spot = |x: f32, y: f32, z: f32| at + Vec3::new(x, y, z);
    let top = 92.0;
    for (x, y) in [(-16.0, -14.0), (16.0, -14.0), (-16.0, 14.0), (16.0, 14.0)] {
        model = model.capsule(spot(x, y, 0.0), spot(x * 0.45, y * 0.45, top), 1.8, STEEL);
    }
    // It leans against two long struts.
    for y in [-8.0, 8.0] {
        model = model.capsule(
            spot(52.0, y * 1.6, -14.0),
            spot(5.0, y, top - 4.0),
            1.9,
            STEEL,
        );
    }
    for (low, high) in [(6.0, 34.0), (34.0, 62.0), (62.0, 88.0)] {
        let wide = |z: f32| 16.0 - 8.8 * z / top;
        let deep = |z: f32| 14.0 - 7.7 * z / top;
        let (a, b) = (wide(low), wide(high));
        let (c, d) = (deep(low), deep(high));
        model = model
            .capsule(spot(a, -c, low), spot(b, d, high), 0.9, STEEL)
            .capsule(spot(a, c, low), spot(b, -d, high), 0.9, STEEL)
            .capsule(spot(-a, c, low), spot(b, d, high), 0.9, STEEL)
            .capsule(spot(a, c, low), spot(-b, d, high), 0.9, STEEL);
    }
    // The rim of the wheel is made of short pieces, and it has six spokes.
    let hub = spot(0.0, 9.0, top + 6.0);
    let rim = |step: i32| {
        let way = Vec2::from_angle(step as f32 * std::f32::consts::TAU / 18.0) * 17.0;
        hub + Vec3::new(way.x, 0.0, way.y)
    };
    for step in 0..18 {
        model = model.capsule(
            rim(step),
            rim(step + 1),
            1.6,
            plain(RED).grimy(0.8).rusty(0.6),
        );
        if step % 3 == 0 {
            model = model.capsule(hub, rim(step), 0.8, plain(IRON).rusty(0.6));
        }
    }
    model
        .cuboid(
            spot(-9.0, -8.0, top - 2.0).into(),
            spot(9.0, 8.0, top + 1.0).into(),
            STEEL.snowed(0.8),
        )
        .capsule(rim(9), spot(-34.0, 9.0, 8.0), 0.6, plain(COAL))
}

/// A basket of iron bands on three legs, with coal in it, and with a fire if there is one.
pub fn basket(flame: Option<u8>) -> Model {
    let band = plain(IRON).grimy(0.5).rusty(0.6);
    let mut model = Model::new();
    for (x, y) in [(5.0, 4.0), (-5.0, 4.0), (0.0, -6.0)] {
        model = model.capsule([x, y, 0.0], [x * 0.7, y * 0.7, 12.0], 1.0, band);
    }
    let filling = match flame {
        Some(_) => textured(EMBER, Texture::Glowing),
        None => plain(COAL).grimy(0.3),
    };
    model = model.cylinder([0.0, 0.0, 12.0], 2, 5.2, 7.0, filling);
    for z in [11.5, 15.5, 19.5] {
        model = model.cylinder([0.0, 0.0, z], 2, 6.4, 1.4, band);
    }
    for turn in 0..8 {
        let out = Vec2::from_angle(turn as f32 * 0.785) * 6.4;
        model = model.capsule(
            [out.x * 0.8, out.y * 0.8, 11.0],
            [out.x, out.y, 21.0],
            0.6,
            band,
        );
    }
    match flame {
        Some(frame) => {
            let fire = textured(EMBER, Texture::Glowing);
            let lean = [-1.6, 1.4, 0.2][frame as usize];
            for (x, y, high, wide) in [
                (0.0, 0.0, 13.0, 3.4),
                (3.0, -1.5, 8.0, 2.4),
                (-2.6, 2.4, 9.0, 2.6),
            ] {
                let high = high + lean * if x > 0.0 { -1.0 } else { 1.0 };
                model = model
                    .ellipsoid([x, y, 21.0], [wide, wide, high * 0.5], fire)
                    .ellipsoid(
                        [x + lean, y - lean, 21.0 + high * 0.6],
                        [wide * 0.55, wide * 0.55, high * 0.45],
                        fire,
                    );
            }
            model
        }
        None => model
            .ellipsoid([1.0, 1.0, 20.0], [4.4, 4.4, 2.6], plain(COAL).grimy(0.2))
            .outlined(),
    }
    .shadow([0.0, 0.0], [8.0, 8.0])
}

/// A brass lever that points down the selected line, with a matching signal lamp.
pub fn points(to_drill: bool) -> Model {
    let tip = if to_drill {
        [0.0, 9.0, 22.0]
    } else {
        [-9.0, 0.0, 22.0]
    };
    let glass = textured(if to_drill { EMBER } else { COLD_LIGHT }, Texture::Glowing);
    Model::new()
        .cuboid([-7.0, -6.0, 0.0], [7.0, 6.0, 4.0], STEEL)
        .cuboid([-5.0, -4.0, 4.0], [5.0, 4.0, 10.0], plain(OCHRE))
        .capsule([0.0, 0.0, 9.0], tip, 1.5, plain(BRASS))
        .ellipsoid(tip, [3.8, 3.8, 3.8], glass)
        .shadow([0.0, 0.0], [9.0, 8.0])
        .outlined()
}

/// A hunched figure caught in a seam of ice. The lamp on the cap is still on.
pub fn miner() -> Model {
    let rime = plain(RIME).snowed(0.35);
    let mut model = Model::new()
        .ellipsoid([0.0, 0.0, 5.0], [8.0, 7.0, 6.0], plain(ICE))
        .ellipsoid([0.0, 0.0, 17.0], [6.0, 5.0, 11.0], rime)
        .ellipsoid([1.0, 1.0, 28.0], [5.0, 5.0, 6.0], plain(HULL))
        .cylinder([1.0, 1.0, 30.0], 2, 6.1, 1.5, plain(BRASS))
        .ellipsoid([1.0, 1.0, 32.0], [5.0, 5.0, 3.5], plain(OCHRE))
        .ellipsoid(
            [4.3, 4.3, 31.0],
            [2.0; 3],
            textured(COLD_LIGHT, Texture::Glowing),
        );
    for (x, y, high) in [(-5.0, -3.0, 40.0), (5.0, -3.0, 24.0), (-4.0, 5.0, 19.0)] {
        model = model
            .carved(
                [x - 3.0, y - 3.0, 0.0],
                [x + 3.0, y + 3.0, high],
                &[cut([1.0, 0.5, 0.38], [x - 2.0, y, high])],
                plain(ICE),
            )
            .capsule(
                [x + 1.0, y + 3.0, 1.0],
                [x + 1.0, y + 3.0, high * 0.62],
                0.6,
                rime,
            );
    }
    model.shadow([0.0, 0.0], [9.0, 8.0]).outlined()
}

pub fn barricade() -> Model {
    let mut frame = Model::new();
    for x in [-7.0, 7.0] {
        frame = frame.cuboid([x - 1.5, -2.0, 0.0], [x + 1.5, 2.0, 27.0], TIMBER);
    }
    for z in [4.0, 13.0, 22.0] {
        frame = frame.cuboid([-10.0, -1.0, z], [10.0, 3.0, z + 4.0], plain(OCHRE));
    }
    frame
        .capsule([-8.0, 4.0, 3.0], [8.0, 4.0, 27.0], 1.7, plain(RED))
        .capsule([-8.0, 4.0, 27.0], [8.0, 4.0, 3.0], 1.7, plain(RED))
        .outlined()
}

/// The screw points the way the locomotive travels.
pub fn drill() -> Model {
    let mut model = Model::new()
        .cuboid([-9.0, 3.0, 0.0], [9.0, 12.0, 15.0], STEEL)
        .cylinder([0.0, 0.0, 10.0], 1, 9.0, 8.0, plain(OCHRE))
        .cylinder([0.0, -20.0, 10.0], 1, 2.3, 22.0, plain(IRON));
    for i in 0..5 {
        let y = -4.0 * i as f32;
        model = model
            .cylinder([0.0, y - 2.0, 10.0], 1, 8.7 + y * 0.35, 2.0, plain(RIME))
            .cylinder([0.0, y - 4.0, 10.0], 1, 6.9 + y * 0.32, 2.0, STEEL);
    }
    model.shadow([0.0, -1.0], [10.0, 16.0]).outlined()
}

/// The coal cart at the face, also one abandoned beside the foundry.
pub fn cart() -> Model {
    let side = textured(IRON, Texture::Plates(9.0, 14.0))
        .grimy(0.8)
        .rusty(0.7)
        .snowed(0.1);
    let mut model = Model::new();
    for (x, y) in [(-9.0, -6.5), (9.0, -6.5), (-9.0, 6.5), (9.0, 6.5)] {
        model = model.cylinder([x, y - 1.0, 4.0], 1, 4.0, 2.0, plain(IRON).rusty(0.5));
    }
    model
        .cuboid([-15.0, -5.5, 5.0], [15.0, 5.5, 8.0], plain(DARK_WOOD))
        .carved(
            [-15.0, -9.0, 8.0],
            [15.0, 9.0, 24.0],
            &[
                cut([0.0, 1.0, -0.3], [0.0, 9.0, 24.0]),
                cut([1.0, 0.0, -0.3], [15.0, 0.0, 24.0]),
            ],
            side,
        )
        .cuboid(
            [-15.5, -9.5, 23.0],
            [15.5, 9.5, 25.0],
            plain(IRON).rusty(0.5),
        )
        .ellipsoid(
            [-2.0, 0.0, 24.0],
            [11.0, 7.5, 6.0],
            plain(COAL).grimy(0.4).snowed(0.3),
        )
        .ellipsoid([6.0, 2.0, 24.0], [7.0, 5.0, 4.0], plain(COAL).grimy(0.2))
        .shadow([0.0, 0.0], [19.0, 13.0])
        .outlined()
}

/// Where they hung their lamps at the end of a shift. One of them still burns.
pub fn chest() -> Model {
    let boards = textured(TEAL, Texture::Planks(2, 7.0)).grimy(0.9);
    let edge = plain(IRON).grimy(0.4);
    let mut model = Model::new()
        .cuboid([-5.0, -8.0, 0.0], [5.0, 8.0, 13.0], boards)
        .cuboid([-5.5, -8.5, 12.0], [5.5, 8.5, 14.0], edge)
        .cuboid([5.0, -1.5, 7.0], [6.0, 1.5, 11.0], plain(BRASS))
        .cuboid([-6.0, -8.0, 14.0], [-4.5, 8.0, 34.0], boards)
        .cuboid([-4.5, -8.0, 30.0], [-2.0, 8.0, 31.5], edge);
    for (y, is_lit) in [(-5.0, false), (0.0, true), (5.0, false)] {
        model = small_lamp(model, Vec3::new(-2.0, y, 20.0), is_lit);
    }
    model.shadow([0.0, 0.0], [9.0, 11.0]).outlined()
}

fn small_lamp(model: Model, at: Vec3, is_lit: bool) -> Model {
    let brass = plain(BRASS).grimy(0.2);
    let glass = match is_lit {
        true => textured(LAMPLIGHT, Texture::Glowing),
        false => plain(GLASS),
    };
    let base = |z: f32| [at.x, at.y, at.z + z];
    model
        .cylinder(base(0.0), 2, 2.4, 2.4, brass)
        .cylinder(base(2.4), 2, 1.9, 4.0, glass)
        .cylinder(base(6.4), 2, 2.4, 1.6, brass)
        .capsule(base(8.0), base(10.0), 0.6, brass)
}

pub fn lamp() -> Model {
    small_lamp(Model::new(), Vec3::ZERO, true)
        .shadow([0.0, 0.0], [4.0, 4.0])
        .outlined()
}
