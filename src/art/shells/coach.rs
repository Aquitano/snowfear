//! Inside the train. The pressed ribs follow the curve of the roof down to
//! the window posts. The door side is a separate piece which slides away.

use crate::{
    art::{
        arsenal, boiler,
        cars::{self, lining},
        models::{self, CAR, CEILING, FLOOR, HANGING_LAMP, LAMP, SILL},
        palette::*,
        raster::{Material, Model, Texture, cut, plain, textured},
    },
    train::Compartment,
};

const OIL: Material = plain(IRON).rusty(0.13).grimy(0.7);
const GILT: Material = plain(BRASS).grimy(0.45);
const COPPER: Material = plain([0x351b14, 0x643725, 0x884530, 0xc07b50, 0xe9aa63]).rusty(0.24);
const BLACK: Material = plain(COAL);

/// A wool runner with a single woven star between the two brass lamps.
fn runner(mut model: Model) -> Model {
    let teal = [0x101c22, 0x192f35, 0x254447, 0x38625c, 0x668477];
    let cloth = textured(teal, Texture::Creased).grimy(0.24);
    model = model.cuboid(
        [22., 24., FLOOR + 0.4],
        [46., CAR - 40., FLOOR + 0.74],
        cloth,
    );
    const STAR: &str = "\
.........++.........
........+..+........
........+..+........
...+...+.oo.+...+...
....+++..oo..+++....
....+...o..o...+....
....+..o....o..+....
...+..o..rr..o..+...
.++..o..r..r..o..++.
+..oo..r.oo.r..oo..+
+..oo..r.oo.r..oo..+
.++..o..r..r..o..++.
...+..o..rr..o..+...
....+..o....o..+....
....+...o..o...+....
....+++..oo..+++....
...+...+.oo.+...+...
........+..+........
........+..+........
.........++.........";
    const THREAD: Material = plain([0x4f3121, 0x71442d, 0x9d6336, 0xb28949, 0xcca66c]);
    model = model.printed([0., 0., 1.], (-64., 44.5), STAR, |ink| {
        Some(match ink {
            'r' => plain(RED),
            '+' => THREAD,
            'o' => plain(LINEN),
            _ => return None,
        })
    });
    for x in [23., 44.] {
        model = model.cuboid(
            [x, 24., FLOOR + 0.7],
            [x + 0.9, CAR - 40., FLOOR + 0.78],
            THREAD,
        );
    }
    for y in [26., 101.] {
        model = model.cuboid([24., y, FLOOR + 0.7], [44., y + 1.6, FLOOR + 0.78], THREAD);
    }
    model
}

pub(super) fn fittings(mut m: Model, car: Compartment) -> Model {
    let frame = lining(car).frame;
    let trim = match car {
        Compartment::Living => {
            m = mementos(runner(m));
            GILT
        }
        Compartment::Infirmary => plain(TEAL).rusty(0.1),
        Compartment::Armoury => plain(RED).rusty(0.36),
        Compartment::Foundry => COPPER,
    };
    // The jambs are worn bright where people step across to the next car.
    let up = if car == Compartment::Foundry {
        FLOOR + 42.
    } else {
        FLOOR + 46.
    };
    for (x, hand) in [(15., 1.), (49., -1.)] {
        let at = |v: f32, z| [x + hand * v, CAR - 5.3, z];
        m = m
            .cuboid(
                [x - 1.6, CAR - 5., FLOOR],
                [x + 1.6, CAR - 2., up + 2.],
                frame,
            )
            .cylinder(at(0., FLOOR), 2, 0.6, up - FLOOR - 5., trim)
            .capsule(at(0., up - 5.), at(4., up), 0.64, trim)
            .cuboid(
                [x - 2., CAR - 5.9, FLOOR],
                [x + 2., CAR - 3., FLOOR + 6.],
                OIL,
            )
            .cylinder(at(-0.15, up - 1.), 1, 1.4, 1.4, trim);
    }
    m = m
        .cuboid([14., CAR - 5., up], [50., CAR - 2., up + 3.], OIL)
        .cylinder([19., CAR - 5.3, up], 0, 0.64, 26., trim);
    // Two steam lines above the windows, one insulated, one bare.
    m = m
        .cylinder([58.0, 0., 57.7], 1, 1.1, CAR, COPPER)
        .cylinder([55.2, 0., 59.4], 1, 0.8, CAR, OIL)
        .cylinder([13.0, 0., 62.1], 1, 0.82, CAR, BLACK)
        .cylinder([15.3, 0., 62.1], 1, 0.52, CAR, trim)
        .cuboid([1.2, 0., 34.2], [2.4, CAR, 35.1], trim);
    for rib in 0..5 {
        let y = rib as f32 * 34.0 + 4.0;
        m = m
            .cuboid([9., y - 1.8, 60.7], [55., y + 1.8, 61.6], OIL)
            .cuboid([10., y - 0.6, 60.3], [54., y + 0.6, 60.8], trim)
            .cylinder([58., y - 1.5, 57.7], 1, 1.5, 3.0, trim);
        for side in [-1., 1.] {
            if side > 0. && (SILL[0]..SILL[1]).contains(&y) {
                continue;
            }
            let x = |n: f32| 32. + side * (32. - n);
            let block = |a: f32, b: f32| [x(a).min(x(b)), x(a).max(x(b))];
            let [left, right] = block(0., 17.);
            let [post, edge] = block(0., 2.4);
            let [foot, toe] = block(0., 3.1);
            // The broad web tapers to a foot bolted to the waist rail.
            m = m
                .carved(
                    [left, y - 1.4, 45.0],
                    [right, y + 1.4, CEILING],
                    &[
                        cut([-side, 0., -0.5], [x(2.0), y, 46.0]),
                        cut([-side, 0., -1.35], [x(5.5), y, 53.0]),
                    ],
                    frame,
                )
                .cuboid([post, y - 1.25, 34.], [edge, y + 1.25, 50.], frame)
                .cuboid([foot, y - 1.8, 36.], [toe, y + 1.8, 38.], trim)
                .capsule([x(2.1), y, 46.], [x(5.6), y, 53.], 0.58, trim)
                .capsule([x(5.6), y, 53.], [x(16.), y, 60.7], 0.58, trim)
                .cylinder([x(5.), y - 1.68, 56.7], 1, 2.1, 3.36, OIL)
                .cylinder([x(5.), y - 2., 56.7], 1, 1.25, 4., trim)
                .cylinder([x(5.), y - 2.3, 56.7], 1, 0.54, 4.6, OIL);
        }
    }
    // A black cable sags between the clips of the lamp.
    for sign in [-1., 1.] {
        let high = [32. + sign * 18., 72., 61.3];
        let low = [32. + sign * 9., 73., 58.2];
        m = m.capsule(high, low, 0.36, BLACK).capsule(
            low,
            [32. + sign * 2.5, 73.6, 59.2],
            0.36,
            BLACK,
        );
    }
    m
}

/// A framed mountain print over the coal scuttle. On the other side
/// somebody has hung their scarf over the brass rail.
fn mementos(mut m: Model) -> Model {
    const PASS: &str = "\
tttttttttt
ttttttt++t
ttttttt++t
ttt+tttttt
tt+ssttttt
t++s+stt+t
ttssst+sst
ssddsttsss
tddddssttt
ttddddddtt
tttrrrrrtt
ttdr+r+rdd
dddddddddd";
    let back = CAR - 4.;
    m = m
        .cuboid([49.5, back, 33.], [62.5, back + 1.1, 49.], plain(DARK_WOOD))
        .cuboid([50.2, back - 0.4, 33.7], [61.8, back, 48.3], GILT)
        .cuboid([51., back - 0.6, 34.5], [61., back, 47.5], plain(PAPER))
        .printed([0., -1., 0.], (-56., 47.5), PASS, |ink| {
            Some(plain(match ink {
                '+' => PAPER,
                't' => TEAL,
                's' => ICE,
                'd' => NEEDLES,
                _ => RED,
            }))
        })
        .capsule([51., back, 48.], [56., back, 51.], 0.24, BLACK)
        .capsule([61., back, 48.], [56., back, 51.], 0.24, BLACK)
        .cylinder([56., back - 0.7, 51.], 1, 0.62, 1.9, GILT);
    let wool = textured(RED, Texture::Creased);
    let fringe = plain(OCHRE);
    let rail = back - 2.6;
    m = m
        .cuboid([2., back - 0.5, 47.], [14., back + 1., 51.], plain(WOOD))
        .cylinder([4., rail, 48.], 0, 0.53, 8., GILT)
        .cuboid([4., rail - 0.34, 25.], [8., rail + 1.45, 47.9], wool)
        .cuboid([4., rail - 0.5, 26.], [8., rail + 1.5, 27.1], fringe)
        .cylinder([5., rail, 47.9], 0, 1.42, 5., wool)
        .cuboid([6., rail - 1.5, 32.], [10., rail - 0.5, 48.], wool)
        .cuboid([6., rail - 1.6, 33.], [10., rail - 0.4, 34.], fringe);
    for x in [4., 12.] {
        m = m.cylinder([x, rail, 48.], 1, 0.54, 2.6, OIL).cylinder(
            [x, rail - 0.6, 48.],
            1,
            0.82,
            0.95,
            GILT,
        );
    }
    for i in 0..5 {
        let x = 4.38 + i as f32 * 0.84;
        m = m
            .cylinder([x, rail + 0.13, 23.], 2, 0.28, 2.34, wool)
            .cylinder([x + 2., rail - 1., 30.], 2, 0.28, 2.34, wool);
    }
    m
}

/// Green enamel reflector, a milk glass bell behind a brass cage, and
/// a dark skirt so the light does not wash out the whole silhouette.
pub(super) fn lamp() -> Model {
    let here = [0., 0., HANGING_LAMP];
    let enamel = plain(TEAL).rusty(0.3);
    let mut m = Model::new()
        .turned(
            here,
            &[[2.6, 2.6, -3.2], [4., 4., -1.8], [4., 4., 1.4]],
            LAMP,
        )
        .turned(
            here,
            &[
                [6.2, 6.2, 1.2],
                [5.8, 5.8, 1.9],
                [2.7, 2.7, 3.6],
                [2.6, 2.6, 4.2],
            ],
            enamel,
        )
        .cylinder([0., 0., 38.9], 2, 6.34, 0.62, GILT)
        .cylinder([0., 0., 37.0], 2, 4.2, 0.38, OIL)
        .cylinder([0., 0., 34.3], 2, 3.2, 0.96, OIL)
        .cylinder([0., 0., 34.1], 2, 2.2, 0.44, GILT)
        .cylinder([0., 0., 42.0], 2, 1.55, 3.8, OIL);
    for n in 0..8 {
        let (y, x) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let knee = [4.23 * x, 4.23 * y, 36.2];
        m = m
            .capsule([3.0 * x, 3.0 * y, 35.0], knee, 0.32, OIL)
            .capsule(knee, [4.32 * x, 4.32 * y, 39.1], 0.32, OIL);
    }
    m
}

/// Fire door, ash pan and a small stovetop kettle. Only the fire already
/// in the stove glows, so it goes dark when the last coal burns out.
pub(super) fn stove() -> Model {
    let mut m = models::stove()
        .cuboid([-9., 6., 4.5], [9., 8., 7.1], BLACK)
        .cuboid([-8., 8., 4.8], [8., 8.5, 6.7], OIL)
        .cylinder([-3., 9., 5.7], 0, 0.65, 6., GILT)
        .cuboid([-9., 6., 18.6], [9., 7.5, 20.3], OIL)
        .cuboid([-14.2, -8., 24.7], [14.2, 7.3, 25.6], COPPER)
        .cylinder([-6.4, 7.4, 8.], 2, 0.92, 10.4, OIL)
        .cylinder([6.2, 7.1, 13.], 1, 1.24, 1.85, OIL)
        .capsule([6.2, 9.0, 13.], [9.6, 9.0, 15.], 0.58, GILT)
        .cylinder([9.6, 9.0, 14.2], 2, 1.0, 3.2, plain(DARK_WOOD))
        .cylinder([-7., -2., 27.], 2, 5.6, 1.6, OIL)
        .cylinder([-7., -2., 28.5], 2, 4.65, 0.86, COPPER)
        .cylinder([-7., -2., 42.6], 2, 4.3, 0.62, GILT);
    for side in [-1., 1.] {
        let x = 11.6 * side;
        m = m
            .cylinder([x, 6., 4.], 2, 1.4, 21., OIL)
            .cylinder([x, 6., 7.], 2, 1.64, 1.6, GILT)
            .cylinder([x, 6., 21.], 2, 1.64, 1.6, GILT)
            .cylinder([6.3 * side, 7.6, 19.5], 1, 0.68, 0.7, GILT)
            .cylinder([10.4 * side, 8., 2.], 1, 0.92, 0.58, OIL);
    }
    let enamel = plain(TEAL).rusty(0.13);
    m.cylinder([7., 0., 31.7], 2, 4.23, 0.62, OIL)
        .cylinder([7., 0., 33.65], 2, 1.32, 0.63, GILT)
        .capsule([4., 1., 28.8], [1., 1., 31.6], 1.1, enamel)
        .capsule([1., 1., 31.6], [0., 1., 34.0], 0.87, enamel)
        .capsule([3., 0., 31.], [5., 0., 36.2], 0.42, OIL)
        .capsule([11., 0., 31.], [9., 0., 36.2], 0.42, OIL)
        .capsule([5., 0., 36.2], [9., 0., 36.2], 0.74, plain(DARK_WOOD))
        .cylinder([-2., -2., 46.], 0, 3.56, 1.5, OIL)
        .cylinder([9., -2., 46.], 0, 3.56, 1.5, OIL)
}

/// The jaws and lead screw of the vise, the engineer's tool box, and a
/// reel of spare wire put away on the shelf below the bench.
pub(super) fn bench() -> Model {
    let red = textured(RED, Texture::Flaking(IRON)).grimy(0.38);
    let mut m = models::workbench()
        .cylinder([0., -10., 21.], 2, 4.6, 1.2, OIL)
        .cuboid([1., -15., 26.7], [3.2, -5., 28.6], OIL)
        .cuboid([-2., -15., 26.6], [-0.5, -5., 28.6], OIL)
        .cylinder([3.8, -10., 24.], 0, 1.0, 2.1, GILT)
        .capsule([5.6, -11.4, 20.5], [5.6, -8.6, 27.5], 0.48, OIL)
        .cuboid([1., -1.6, 21.], [3.3, 3.2, 23.8], OIL)
        .cuboid([-4.4, 7.6, 24.5], [3.4, 14.4, 26.], red)
        .cuboid([-4.35, 7.6, 24.1], [3.35, 14.4, 24.65], BLACK)
        .cuboid([-1., 14., 23.2], [0.4, 14.7, 25.4], GILT)
        .capsule([-2., 11., 27.1], [1.5, 11., 27.1], 0.48, plain(LEATHER))
        .cylinder([0., 3., 7.], 2, 4.2, 0.92, plain(WOOD))
        .cylinder([0., 3., 14.], 2, 4.2, 0.92, plain(WOOD))
        .cylinder(
            [0., 3., 7.8],
            2,
            3.4,
            6.2,
            textured(RUST, Texture::Wound(2.)),
        );
    for x in [-2., 1.5] {
        m = m.cylinder([x, 11., 25.7], 2, 0.39, 1.58, OIL);
    }
    for y in [-14., 14.] {
        m = m
            .cuboid([7.9, y - 1., 17.4], [8.44, y + 1., 21.1], OIL)
            .cylinder([8.35, y, 19.2], 0, 0.65, 0.35, GILT);
    }
    m
}

/// Prickly pear on the window side, with two new red buds.
pub(super) fn cactus() -> Model {
    let pot = plain(BRICK).grimy(0.65);
    let skin = textured(GREEN, Texture::Eaten(LEAF, 0.3)).grimy(0.39);
    let mut m = Model::new()
        .turned(
            [0.; 3],
            &[[3.6, 3.6, 0.], [3.7, 3.7, 1.4], [4.8, 4.8, 7.8]],
            pot,
        )
        .cylinder([0., 0., 7.], 2, 5.2, 2., pot)
        .cylinder([0., 0., 6.2], 2, 4.72, 0.48, plain(TEAL))
        .cylinder([0., 0., 8.95], 2, 4.6, 0.25, plain(SOIL))
        .ellipsoid([0., 0., 12.], [3.1, 2.4, 5.7], skin);
    for (x, y, z, width) in [
        (2., 0.6, 18.9, 2.7),
        (-3.5, 1.5, 16., 2.4),
        (-2., -2., 14.8, 1.8),
        (4.4, -1.7, 15.4, 2.1),
        (0.2, 4., 14.2, 1.9),
    ] {
        m = m.ellipsoid([x, y, z], [width, 1.36, width * 1.73], skin);
        for side in [-1., 1.] {
            for i in -1..=1 {
                let at = i as f32 * 1.6;
                m = m.ellipsoid(
                    [x + at * side * 0.44, y + side * 1.32, z + at],
                    [0.23; 3],
                    plain(LINEN),
                );
            }
        }
    }
    m.ellipsoid([3., 0.4, 23.6], [0.83, 0.75, 1.48], plain(RED))
        .ellipsoid([-4.4, 1.3, 20.1], [0.74, 0.83, 1.22], plain(RED))
}

pub(super) fn windows(car: Compartment) -> Model {
    let mut m = models::near_side(car);
    let sill = plain(WOOD).grimy(0.63);
    for y in [9., 42., 74.] {
        m = m
            .cuboid([61.5, y - 1., 36.8], [64., y + 17., 38.3], sill)
            .cuboid([62., y - 1., 52.3], [64., y + 17., 53.2], OIL)
            .cylinder([62.8, y + 8., 37.8], 2, 0.54, 15., OIL)
            .cylinder([62.8, y + 8., 38.2], 2, 0.78, 1.4, GILT);
        for edge in [y, y + 16.] {
            m = m.cuboid([62.4, edge - 0.65, 37.5], [64.2, edge + 0.65, 53.], OIL);
        }
    }
    m
}

/// Narrow grab rails stay clear of both the step lights and the sliding door.
pub(super) fn handles(mut m: Model) -> Model {
    for y in [SILL[0] - 1.7, SILL[1] + 1.8] {
        m = m.cylinder([74., y, 22.], 2, 0.86, 24., GILT);
        for (z, end) in [(19., 22.), (49., 46.)] {
            m = m
                .cylinder([70.3, y, z], 0, 1.64, 1.86, OIL)
                .capsule([71.9, y, z], [74., y, end], 0.9, GILT)
                .cylinder([74., y, end - 0.86], 2, 1.2, 1.72, OIL);
        }
    }
    // A metal visor and guards over the lamp above the door.
    m = m
        .cuboid([70., 105., 59.7], [75., 119., 60.7], OIL.snowed(0.5))
        .cuboid([70., 105., 56.3], [74.6, 119., 57.], OIL);
    for y in [106., 110., 114., 118.] {
        m = m.cylinder([74.25, y, 56.9], 2, 0.46, 3.1, OIL);
    }
    for y in [9., 42., 74.] {
        m = m
            .cuboid([70.8, y, 48.8], [71.4, y + 16., 49.6], OIL)
            .cuboid([69.6, y - 1., 37.], [72.8, y + 17., 39.], OIL.snowed(0.93));
    }
    m
}

/// Three stops on a brass arc. Keep the handle and the three signals working
/// with the same notch as the little plate in the view from above.
pub(super) fn regulator(notch: crate::fire::Notch) -> Model {
    let mut m = boiler::regulator(notch)
        .cylinder([0., 2., 25.], 1, 3.2, 0.65, OIL)
        .cylinder([0., 2.55, 25.], 1, 2.38, 1.3, GILT)
        .cylinder([0., 3.7, 25.], 1, 1.3, 1.1, OIL)
        .cylinder([0., 4.7, 25.], 1, 0.69, 0.43, GILT);
    for s in [-1., 1.] {
        m = m.cuboid(
            [9.1 * s - 0.64, 1.53, 20.44],
            [9.1 * s + 0.64, 2.7, 39.6],
            OIL,
        );
        for z in [21.64, 38.21] {
            m = m.cylinder([9.1 * s, 2.58, z], 1, 0.57, 0.36, GILT);
        }
        let p = |i: i32, r: f32| {
            let (x, z) = (i as f32 * 0.177).sin_cos();
            [r * x * s, 2.42, 25. + r * z]
        };
        for i in 0..7 {
            m = m.capsule(p(i, 7.9), p(i + 1, 7.9), 0.29, GILT);
            if i % 2 == 0 {
                m = m.capsule(p(i, 6.6), p(i, 7.91), 0.21, plain(LINEN));
            }
        }
    }
    m
}

/// A flanged pivot with the arc of the ratchet cut out on both sides.
pub(super) fn throttle() -> Model {
    let mut m = boiler::throttle()
        .cylinder([-3.8, 0., 4.1], 0, 2.32, 7.6, OIL)
        .cylinder([-1.81, -3.22, 29.52], 0, 2.16, 3.62, plain(RED))
        .capsule([0., -2.37, 23.2], [0., -2.66, 25.2], 1.61, GILT);
    for s in [-1., 1.] {
        m = m
            .cylinder([3.52 * s - 0.68, 0., 4.1], 0, 1.58, 1.36, GILT)
            .cylinder([4.3 * s - 0.36, -3.2, 29.51], 0, 1.64, 0.72, GILT)
            .cylinder([4.79 * s - 0.35, -3.2, 29.51], 0, 1.13, 0.7, OIL)
            .cylinder([2.07 * s, -4.3, 3.8], 2, 0.61, 10.08, OIL)
            .cylinder([2.07 * s, 4.3, 3.8], 2, 0.61, 10.08, OIL);
        let at = |i: i32| {
            let (y, z) = (i as f32 * 0.112).sin_cos();
            [2.07 * s, y * 10.4, 4.74 + z * 10.4]
        };
        for i in -4..4 {
            m = m.capsule(at(i), at(i + 1), 0.57, GILT);
        }
    }
    m
}

pub(super) fn table() -> Model {
    let mut m = models::route_table()
        .cuboid([-7.8, -7.8, 1.], [7.8, 7.8, 2.4], OIL)
        .cuboid([-7.6, 6., 10.4], [7.6, 6.9, 13.4], plain(DARK_WOOD))
        .cuboid([-2.4, 6.8, 11.1], [2.4, 7.33, 12.74], GILT)
        .cuboid([-8., 6.57, 19.92], [8., 8., 20.96], GILT)
        .cuboid([-8., -8., 19.91], [8., -6.57, 20.96], GILT);
    for s in [-1., 1.] {
        let x = 7.37 * s;
        m = m
            .cuboid([x - 0.75, -6.61, 19.82], [x + 0.75, 6.61, 20.96], OIL)
            .cylinder([x * 0.83, 6.1, 2.28], 2, 0.88, 11.82, OIL)
            .cylinder([x * 0.83, 6.1, 2.34], 2, 1.1, 1.32, GILT)
            .cylinder([x * 0.83, 6.1, 12.3], 2, 1.1, 1.58, GILT);
    }
    for (x, y) in [(-5., -0.5), (1.5, -0.5), (1.5, 4.5), (5., -0.5)] {
        m = m.cylinder([x, y, 20.64], 2, 1.21, 0.32, OIL).cylinder(
            [x, y, 20.74],
            2,
            0.66,
            0.62,
            LAMP,
        );
    }
    m
}

/// A cast rim and spokes seen from the aisle. Also the small stop valve on
/// the return pipe in each car.
fn wheel(mut m: Model, [x, y, z]: [f32; 3], radius: f32, paint: Material) -> Model {
    let at = |i: usize| {
        let (s, c) = (std::f32::consts::TAU * i as f32 / 18.).sin_cos();
        [x, y + s * radius, z + c * radius]
    };
    for i in 0..18 {
        m = m.capsule(at(i), at(i + 1), radius * 0.15, paint);
        if i % 3 == 0 {
            m = m.capsule([x, y, z], at(i), radius * 0.088, paint);
        }
    }
    m.cylinder([x - 0.42, y, z], 0, radius * 0.26, 1.05, GILT)
}

pub(super) fn radiator(hot: bool) -> Model {
    let iron = if hot {
        plain([0x211c1c, 0x453132, 0x674037, 0x99533d, 0xc78151])
    } else {
        OIL
    };
    let core = if hot {
        textured(EMBER, Texture::Glowing)
    } else {
        BLACK
    };
    let mut m = Model::new()
        .cylinder([2.5, 15., 1.], 2, 1.12, 47., COPPER)
        .cylinder([2.6, -13., 4.], 1, 1.4, 28., OIL)
        .cylinder([2.6, -13., 18.5], 1, 1.45, 28., OIL)
        .cylinder([2.5, 15., 22.], 0, 0.92, 2.7, GILT);
    for z in [3., 17.45, 28., 44.5] {
        m = m.cylinder([2.5, 15., z], 2, 1.61, 1.87, GILT);
    }
    // Light escapes between the fins. Their broad shoulders stay dark.
    for i in 0..8 {
        let y = -12. + 3.4 * i as f32;
        m = m
            .turned(
                [2.7, y, 2.3],
                &[
                    [1.32, 1.1, 0.],
                    [2.05, 1.51, 1.28],
                    [2.15, 1.53, 3.8],
                    [1.84, 1.08, 4.6],
                    [1.84, 1.08, 13.4],
                    [2.24, 1.47, 14.4],
                    [2.24, 1.47, 16.9],
                    [1.7, 1.38, 18.3],
                    [1.12, 0.85, 18.8],
                ],
                iron,
            )
            .capsule([4.5, y, 6.35], [4.5, y, 16.24], 0.42, COPPER);
        if i < 7 {
            m = m.cylinder([2.68, y + 1.7, 4.], 2, 1.46, 14., core);
        }
    }
    wheel(m, [5.2, 15., 22.], 3.05, plain(RED))
}

pub(super) fn bed() -> Model {
    let mut m = cars::sickbed()
        .ellipsoid(
            [0., -10.4, 15.3],
            [6.68, 3.66, 2.43],
            textured(LINEN, Texture::Creased),
        )
        .cylinder([-3., 12., 40.], 2, 2.09, 2.78, plain(PALE))
        .cylinder([-3., 12., 34.26], 2, 1.47, 1.28, GILT)
        .capsule([-3., 12., 34.26], [-2.25, 12.41, 26.], 0.23, plain(GLASS))
        .capsule([-2.25, 12.41, 26.], [-5.66, 11.38, 19.], 0.21, plain(GLASS))
        .capsule([-5.66, 11.38, 19.], [-6.5, 12., 15.], 0.21, plain(GLASS));
    for y in [-15., 15.] {
        let top = if y < 0. { 28. } else { 18. };
        m = m.capsule([-7.8, y, top], [7.8, y, top], 0.94, OIL);
        for x in [-7.53, 7.53] {
            m = m.capsule([x, y, 1.], [x, y, top], 0.86, OIL).ellipsoid(
                [x, y, top],
                [1.15; 3],
                GILT,
            );
        }
    }
    m.cuboid([-4., 16.22, 8.], [4., 16.5, 13.], plain(PAPER))
        .cuboid([-1.9, 16.45, 12.], [1.9, 16.9, 14.], GILT)
}

pub(super) fn trolley() -> Model {
    let mut m = cars::trolley().capsule([-5., 6., 20.2], [5., 6., 20.2], 0.64, OIL);
    for x in [-5., 5.] {
        m = m.capsule([x, 6., 15.], [x, 6., 20.2], 0.64, OIL).capsule(
            [x, -6., 17.6],
            [x, 6., 17.6],
            0.32,
            OIL,
        );
    }
    for (x, y) in [(0., -4.), (2.4, -4.), (3., -1.6)] {
        m = m.cylinder([x, y, 15.5], 2, 1., 2.8, plain(LINEN)).cylinder(
            [x, y, 18.24],
            2,
            0.56,
            0.12,
            plain(WOOD),
        );
    }
    m
}

pub(super) fn press() -> Model {
    let mut m = wheel(arsenal::press(), [4.57, 0., 33.], 6.82, plain(RED))
        .cylinder([3.81, 0., 33.], 0, 1.59, 2.5, OIL)
        .cylinder([5.44, 0., 38.94], 0, 0.64, 2.53, GILT)
        .capsule([6.7, 0., 38.94], [8.6, 0., 38.94], 0.97, plain(DARK_WOOD))
        .cylinder([-1., 0., 19.2], 2, 2.96, 2.84, COPPER)
        .cuboid([7., -4., 3.], [7.51, 4., 7.], OIL);
    for i in 0..5 {
        let y = i as f32 * 2.15 - 4.3;
        m = m.cylinder([5.5, y, 16.], 2, 0.79, 2.48, GILT).cylinder(
            [5.5, y, 18.48],
            2,
            0.48,
            0.97,
            COPPER,
        );
    }
    m
}

pub(super) fn forge() -> Model {
    let mut m = cars::forge(true).cuboid([9.84, -7.3, 11.], [10.13, 3.42, 12.6], OIL);
    for y in [-6., -3.5, -1., 1.5] {
        m = m.capsule([9.89, y, 2.88], [9.89, y, 11.53], 0.46, OIL);
    }
    // Tongs lie across the lip with the jaws in the coal.
    for side in [-1., 1.] {
        m = m
            .capsule([0., 2. + side, 20.8], [5.5, 3., 19.2], 0.51, OIL)
            .capsule([5.5, 3., 19.2], [13.2, 4. - side, 18.75], 0.47, OIL)
            .capsule(
                [10., 3.6 - side * 0.63, 19.],
                [13.53, 4. - side, 18.75],
                0.75,
                plain(DARK_WOOD),
            );
    }
    m.cylinder([5.5, 3., 18.64], 2, 0.74, 1.41, GILT)
}
