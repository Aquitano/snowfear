//! Four places where heat does very different work. The big flywheels are
//! open all the way through, including the space between the two rims.

use super::*;

pub(super) fn wheel(m: Model, hub: [f32; 3], radius: f32, face: usize, rim: Material) -> Model {
    turn(m, hub, radius, face, rim, 0.)
}

fn turn(mut m: Model, hub: [f32; 3], radius: f32, face: usize, rim: Material, angle: f32) -> Model {
    let at = |i, r: f32, d: f32| {
        let (v, u) = (angle + TAU * i as f32 / 24.).sin_cos();
        let mut p = hub;
        p[face] += d;
        p[1 - face] += u * r;
        p[2] += v * r;
        p
    };
    m = m
        .cylinder(at(0, 0., -7.), face, radius * 0.21, 14., COPPER)
        .cylinder(at(0, 0., 7.), face, radius * 0.14, 2., IRONWORK);
    for i in 0..24 {
        for d in [-3., 3.] {
            m = m.capsule(at(i, radius, d), at(i + 1, radius, d), 2.3, rim);
        }
        m = m.capsule(at(i, radius, -3.), at(i, radius, 3.), 1.65, EDGE);
        if i % 3 == 0 {
            m = m
                .capsule(at(i, 0., 0.), at(i, radius, 0.), 2.15, rim)
                .ellipsoid(at(i, radius - 1., 5.), [1.75; 3], COPPER);
        }
    }
    m
}

/// Reed-white refrigeration tanks and a huge belt drive, warm coolant
/// steaming where the ice has let go of the pipe elbows.
pub(super) fn thawing_plant() -> Model {
    let frost = textured(RIME, Texture::Plates(14., 10.))
        .snowed(0.82)
        .grimy(0.49);
    let mut m = Model::new().shadow([1., 0.], [56., 55.]).cuboid(
        [-43., -40., 0.],
        [43., 40., 7.],
        SANDSTONE,
    );
    for (x, y, h, r) in [
        (-20., -19., 149., 22.),
        (23., -22., 106., 16.),
        (-24., 22., 88., 14.),
    ] {
        let bottom = 17.;
        for i in 0..4 {
            let [u, v] = circle(i, 4);
            m = m.cylinder(
                [x + u * r * 0.73, y + v * r * 0.73, 7.],
                2,
                2.8,
                14.,
                IRONWORK,
            );
        }
        m = m
            .cylinder([x, y, bottom], 2, r, h - bottom, frost)
            .cylinder([x, y, h], 2, r + 2.5, 6., SLATE)
            .cylinder([x, y, h + 6.], 2, r + 2., 4., plain(SNOW))
            .cylinder([x, y, h + 10.], 2, r * 0.48, 4., PAINT)
            .cylinder([x, y, h + 14.], 2, 3., 3., HOT);
        for n in 0..6 {
            let z = bottom + (h - bottom - 6.) * n as f32 * 0.2;
            let coat = if n == 4 { PAINT } else { IRONWORK };
            m = m.cylinder([x, y, z], 2, r + 1.6, if n == 4 { 8. } else { 3. }, coat);
        }
        let d = r * 0.74;
        m = m
            .cylinder([x + d, y + d, 23.], 2, 2.1, h - 33., COPPER)
            .cylinder([x + d + 1., y + d + 1., 27.], 2, 1.4, h - 42., HOT);
        for i in 0..7 {
            let [u, v] = circle(i, 15);
            let d = [11., 6., 16., 21., 13., 7., 13.][i];
            m = m.turned(
                [x + u * (r + 2.), y + v * (r + 2.), h + 6. - d],
                &[[0.2, 0.2, 0.], [2.5, 2.5, d]],
                CRYSTAL,
            );
        }
    }
    m = m
        .cuboid([-5., -4., 7.], [38., 36., 67.], SLATE)
        .cuboid([-6., -5., 66.], [40., 39., 70.], EDGE)
        .cuboid([38., 0., 21.], [40., 31., 55.], HOT)
        .cylinder([9., 39., 37.], 1, 25., 3., plain(COAL))
        .cylinder([9., 42., 37.], 1, 22., 1., HOT);
    for y in (0..32).step_by(5) {
        let y = y as f32;
        m = m.cuboid([40., y, 19.], [42., y + 2., 56.], EDGE);
    }
    for (x, y, h) in [(31., 12., 94.), (19., 24., 85.)] {
        m = m
            .cylinder([x, y, 70.], 2, 4., h - 70., PAINT)
            .capsule([x, y, h], [x - 24., y, h], 4., PAINT)
            .capsule([x - 24., y, h], [x - 24., -16., h], 4., PAINT)
            .cylinder([x, y, h - 12.], 2, 5., 4., EDGE);
    }
    m
}

/// A billet passes between rollers. Long rows of rivets and counterweights
/// repeat the same spacing from the bed up to the high traverse.
pub(super) fn rolling_mill() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [57., 59.])
        .cuboid([-45., -39., 0.], [45., 39., 10.], SANDSTONE)
        .cuboid([-61., -20., 11.], [62., 20., 17.], IRONWORK)
        .cuboid([-56., -14., 26.], [63., 14., 31.], HOT)
        .cuboid([-51., -11., 30.], [62., 11., 32.], LIGHT);
    for i in -5..=5 {
        let x = i as f32 * 11.;
        m = m.cylinder([x, -22., 21.], 1, 5., 44., EDGE).cylinder(
            [x, 22., 21.],
            1,
            2.8,
            2.,
            COPPER,
        );
    }
    for y in [-31., 31.] {
        m = m
            .cuboid([-34., y - 7., 10.], [34., y + 7., 19.], IRONWORK)
            .cuboid([-24., y - 5., 32.], [24., y + 5., 105.], SLATE)
            .cuboid([-39., y - 9., 107.], [39., y + 9., 121.], FRAME);
        for x in [-23., 23.] {
            m = m
                .cylinder([x, y, 17.], 2, 7., 108., IRONWORK)
                .cylinder([x, y, 115.], 2, 5., 24., COPPER)
                .cylinder([x, y, 133.], 2, 8., 8., EDGE);
            for z in [24., 38., 55., 80., 99.] {
                m = m.cylinder([x, y, z], 2, 8., 3., FRAME);
            }
        }
        for i in 0..6 {
            let x = i as f32 * 9. - 23.;
            m = m.ellipsoid([x, y + 9., 113.], [2.; 3], EDGE);
        }
    }
    m = m
        .cylinder([0., -37., 57.], 1, 24., 80., IRONWORK)
        .cylinder([0., -24., 57.], 1, 24.5, 48., COPPER)
        .cuboid([-22., -28., 98.], [22., 28., 118.], PAINT)
        .cuboid([-22., -18., 123.], [26., 27., 149.], SLATE)
        .cuboid([-20., -13., 132.], [27., 28., 144.], LIGHT)
        .cuboid([-27., -23., 149.], [31., 32., 153.], SANDSTONE)
        .cylinder([-16., -15., 153.], 2, 1.3, 27., EDGE)
        .ellipsoid([-16., -15., 180.], [3.; 3], HOT);
    for i in 0..5 {
        let a = i as f32 * 10. - 15.;
        m = m
            .cuboid([a, 27., 129.], [a + 2., 29., 147.], IRONWORK)
            .cuboid([26., a, 129.], [28., a + 2., 147.], IRONWORK);
    }
    m
}

/// The gantry of a deep mine. Two cable drums wind a single cage of hot ore.
pub(super) fn headframe(near: bool) -> Model {
    let beams = textured(DARK_WOOD, Texture::Planks(0, 5.)).snowed(0.38);
    let mut m = Model::new();
    if !near {
        m = m
            .shadow([0., 0.], [56., 53.])
            .cuboid([-42., -39., 0.], [42., 39., 9.], SANDSTONE)
            .cuboid([-27., -18., 9.], [27., 28., 10.], plain(COAL))
            .cuboid([-19., -15., 10.], [20., 24., 11.], HOT);
    }
    let height = 153.;
    for s in [-1., 1.] {
        let t = |a: f32, y: f32| [s * (32. - 10. * a), y * (35. - 27. * a), 9. + a * height];
        for y in [-1., 1.] {
            if (y > 0.) != near {
                continue;
            }
            m = m.capsule(t(0., y), t(1., y), 4.4, beams).cuboid(
                [s * 32. - 6., y * 35. - 6., 6.],
                [s * 32. + 6., y * 35. + 6., 19.],
                IRONWORK,
            );
        }
        if (s > 0.) == near {
            for i in 0..4 {
                let a = i as f32 * 0.25;
                for y in [-1., 1.] {
                    m = m.capsule(t(a, y), t(a + 0.25, -y), 1.85, FRAME);
                }
                m = m.capsule(t(a + 0.25, -1.), t(a + 0.25, 1.), 2.75, beams);
            }
        }
        if near {
            continue;
        }
        let x = s * 15.;
        m = m
            .cylinder([x, 10., 10.], 2, 1.3, 151., IRONWORK)
            .capsule([x, -14., 165.], [x, -50., 20.], 1.3, IRONWORK)
            .cylinder([x - 6., 0., 163.], 0, 15., 12., PAINT)
            .cylinder([x + 6., 0., 163.], 0, 7., 2., COPPER);
    }
    if !near {
        return m
            .cuboid([-30., -13., 134.], [30., 13., 141.], IRONWORK)
            .cuboid([-32., -21., 180.], [32., 21., 185.], EDGE)
            .cuboid([-24., -16., 141.], [-21., -12., 182.], FRAME)
            .cuboid([21., 12., 141.], [24., 16., 182.], FRAME);
    }
    for i in 0..15 {
        let z = 20. + 8. * i as f32;
        m = m.capsule(
            [30., 33. - i as f32 * 1.6, z],
            [36., 33. - i as f32 * 1.6, z],
            1.25,
            EDGE,
        );
    }
    for x in [30., 36.] {
        m = m.capsule([x, 35., 11.], [x, 9., 138.], 1.1, COPPER);
    }
    for x in [-21., 21.] {
        m = m.cuboid([x - 4., 14., 125.], [x + 4., 22., 134.], LIGHT);
    }
    m
}

/// Guides go all the way to the bottom. The cage moves along them
/// and its load goes dark when the pit is flooded.
pub(super) fn cage(wet: bool) -> Model {
    let mut m = Model::new()
        .cuboid([-19., -5., 0.], [19., 25., 5.], IRONWORK)
        .cuboid(
            [-18., -4., 5.],
            [18., 24., 23.],
            if wet { SLATE } else { HOT },
        )
        .cuboid([-19., -5., 37.], [19., 25., 43.], FRAME);
    for i in 0..7 {
        let x = -18. + i as f32 * 6.;
        m = m.cylinder([x, 25., 5.], 2, 1.4, 32., IRONWORK);
        let y = if i % 2 == 0 { 14. } else { 6. };
        m = m.ellipsoid(
            [x, y, 21.],
            [6., 7., 6. + i as f32 % 4.],
            if i % 3 == 0 && !wet {
                LIGHT
            } else {
                plain(COAL)
            },
        );
    }
    for x in [-19., 19.] {
        for i in 0..5 {
            m = m.cylinder([x, -5. + i as f32 * 6., 5.], 2, 1.2, 32., IRONWORK);
        }
        m = m.cuboid([x - 1., 3., 37.], [x + 1., 17., 43.], LIGHT);
    }
    m
}

/// Three signal bridges climb an open truss above the cable hut.
pub(super) fn switchyard() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [50., 50.])
        .cuboid([-41., -36., 0.], [41., 36., 7.], SANDSTONE)
        .cuboid(
            [-37., -31., 7.],
            [37., 31., 44.],
            textured(BRICK, Texture::Plates(12., 5.)),
        )
        .cuboid([-38., -32., 27.], [38., 32., 39.], LIGHT)
        .cuboid([-42., -36., 45.], [42., 36., 50.], SLATE)
        .cuboid([-41., -36., 50.], [39., 35., 52.], plain(SNOW));
    for n in 0..8 {
        let x = n as f32 * 10. - 36.;
        m = m.cuboid([x, 31., 25.], [x + 2., 33., 42.], OAK);
    }
    for n in 0..7 {
        let y = n as f32 * 10. - 31.;
        m = m.cuboid([37., y, 23.], [39., y + 2., 42.], OAK);
    }
    for s in [-1., 1.] {
        let point = |n: f32, d: f32| [s * 10., d * 10., 52. + n * 24.];
        for d in [-1., 1.] {
            m = m.capsule(point(0., d), point(5., d), 2.75, EDGE);
            for k in 0..5 {
                let a = k as f32;
                m = m
                    .capsule(point(a, d), point(a + 1., -d), 1.2, PAINT)
                    .capsule(
                        point(a, d),
                        [-s * 10., d * 10., 76. + a * 24.],
                        1.1,
                        IRONWORK,
                    );
            }
        }
    }
    for (x, z, dy, coat) in [
        (-50.0_f32, 78., 16., HOT),
        (49., 112., -13., LIGHT),
        (-25., 153., 14., HOT),
    ] {
        let s = x.signum();
        m = m
            .capsule([0., 0., z], [x, 0., z], 3.7, SLATE)
            .capsule([0., 0., z - 20.], [x - 3. * s, 0., z], 1.9, EDGE)
            .cylinder([x, 0., z], 2, 2.4, 31., PAINT)
            .capsule(
                [x, 0., z + 15.],
                [x + 27. * s, 0., z + 15. + dy],
                3.9,
                PAINT,
            )
            .capsule(
                [x + 20. * s, 0., z + 15. + dy * 0.75],
                [x + 26. * s, 0., z + 15. + dy],
                4.,
                plain(PAPER),
            )
            .cylinder([x, -4., z + 15.], 1, 10., 8., IRONWORK)
            .cylinder([x, 4., z + 15.], 1, 6., 2., coat)
            .cuboid([x - 10., -5., z + 24.], [x + 10., 9., z + 26.], EDGE);
    }
    m.cuboid([-15., -15., 171.], [15., 15., 174.], EDGE)
        .cylinder([5., -4., 174.], 2, 1.6, 22., COPPER)
        .ellipsoid([5., -4., 197.], [2.5; 3], HOT)
}

/// Industrial wheels repeat every eighth of a turn. The mill has one new spoke.
pub(super) fn flywheel(stop: Stop, frame: u8) -> Model {
    let angle = frame as f32 * TAU / if stop == Stop::Timber { 32. } else { 64. };
    let (radius, face, rim) = match stop {
        Stop::ColdStore => (25., 1, SLATE),
        Stop::Yard => (33., 1, PAINT),
        Stop::Timber => (36., 0, FRAME),
        Stop::Parking => (21., 0, PAINT),
        _ => unreachable!(),
    };
    let mut m = turn(Model::new(), [0.; 3], radius, face, rim, angle);
    if stop == Stop::Timber {
        let (s, c) = angle.sin_cos();
        let spoke = |r: f32| [1.5, c * r, s * r];
        m = m.capsule(spoke(6.), spoke(34.), 2.9, plain(PALE));
        for i in 0..16 {
            let (s, c) = (angle + TAU * i as f32 / 16.).sin_cos();
            let y = c * 38.;
            let z = s * 38.;
            m = m.cuboid([-9., y - 2., z - 2.], [9., y + 2., z + 2.], OAK);
        }
    }
    m
}
