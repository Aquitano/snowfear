//! Under the airship route. At the Post a burst envelope is still tangled
//! in the moorings. The Express has an intact twin-wing mail plane on skis.

use super::*;

const LINEN: Material = textured(PAPER, Texture::Creased).grimy(0.52).snowed(0.35);
const COAT: Material = textured(RED, Texture::Plates(14., 8.))
    .rusty(0.38)
    .snowed(0.42);

pub(super) fn moorings() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [58., 51.])
        .cylinder([0., 0., 0.], 2, 39., 9., SANDSTONE)
        .cylinder([0., 0., 9.], 2, 31., 6., SLATE)
        .cylinder([0., 0., 15.], 2, 25., 23., IRONWORK)
        .cylinder([0., 0., 23.], 2, 26., 6., FRAME)
        .cylinder([0., 0., 37.], 2, 28., 4., EDGE);
    for i in 0..4 {
        let at = |i, z| {
            let [u, v] = circle(i, 4);
            let d = if z > 120. {
                11.
            } else {
                23. - (z - 40.) * 0.15
            };
            [u * d, v * d, z]
        };
        m = m.capsule(at(i, 37.), at(i, 120.), 2.9, SLATE).capsule(
            at(i, 120.),
            at(i, 140.),
            2.7,
            SLATE,
        );
        for n in 0..4 {
            let z = 40. + n as f32 * 20.;
            m = m.capsule(at(i, z), at(i + 1, z), 1.6, EDGE).capsule(
                at(i, z),
                at(i + 1, z + 20.),
                1.8,
                PAINT,
            );
        }
        let [u, v] = circle(i, 4);
        m = m
            .cylinder([u * 45., v * 45., 0.], 2, 5., 15., OAK)
            .cylinder([u * 45., v * 45., 13.], 2, 6., 3., COPPER)
            .capsule([u * 45., v * 45., 14.], at(i, 115.), 0.83, IRONWORK);
    }
    m = m
        .cylinder([0., 0., 122.], 2, 20., 6., IRONWORK)
        .cylinder([0., 0., 128.], 2, 15., 16., LIGHT)
        .cylinder([0., 0., 144.], 2, 18., 4., EDGE)
        .capsule([-7., 0., 163.], [0., 0., 148.], 3.7, PAINT)
        .capsule([7., 0., 163.], [0., 0., 148.], 3.7, PAINT)
        .capsule([-10., 0., 163.], [10., 0., 163.], 1.6, EDGE);
    // The broken nose of the envelope. Each rib is torn off at a different
    // length. Two of the canvas gores survived on the upper side.
    for i in 0..11 {
        let end = [25, 31, 33, 26, 22, 18, 29, 25, 24, 18, 12][i];
        let along = |k: usize, j: usize| {
            let angle = j as f32 * 0.076;
            let (s, c) = angle.sin_cos();
            let [a, b] = circle(k, 11);
            let length = 52. * c;
            let width = 33. * s;
            [-43. + a * width, -20. + b * width, 69. + length]
        };
        for j in 0..end {
            let k = 6 + j;
            let a = along(i, k);
            let material = if i % 2 == 0 { FRAME } else { IRONWORK };
            m = m.capsule(a, along(i, k + 1), 1.34, material);
            if j % 5 == 1 && j < 13 {
                m = m.capsule(a, along(i + 1, k), 1.15, EDGE);
            }
            if (i == 6 || i == 7) && (5..15).contains(&j) {
                m = m.capsule(a, along(i + 1, k), 3.7, if j < 9 { COAT } else { LINEN });
            }
        }
    }
    m = m
        .cuboid([-34., 18., 4.], [-7., 42., 40.], OAK)
        .cuboid([-32., 21., 21.], [-6., 43., 34.], LIGHT)
        .cuboid([-38., 14., 40.], [-4., 45., 45.], EDGE);
    works::wheel(m, [21., 29., 24.], 17., 0, PAINT)
}

pub(super) fn plane() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [77., 60.])
        .cuboid([-37., -31., 0.], [37., 31., 6.], SLATE)
        .cuboid([-34., -32., 6.], [34., 32., 23.], IRONWORK)
        .cuboid([-36., -35., 23.], [36., 35., 28.], FRAME)
        .ellipsoid([2., 0., 80.], [63., 16., 16.], COAT)
        .ellipsoid([-37., 0., 80.], [49., 9., 10.], LINEN)
        .ellipsoid([-71., 0., 96.], [13., 2.2, 24.], COAT)
        .ellipsoid([-68., 0., 88.], [14., 27., 2.6], COAT)
        .ellipsoid([-72., 0., 104.], [7., 2.7, 7.], LINEN)
        .ellipsoid([-72., 0., 104.], [4.3, 3., 4.3], PAINT)
        .cylinder([48., 0., 80.], 0, 16., 12., IRONWORK)
        .cylinder([60., 0., 80.], 0, 13., 4., COPPER)
        .cylinder([64., 0., 80.], 0, 7., 8., PAINT)
        .ellipsoid([72., 0., 80.], [4.2, 4.2, 4.2], EDGE);
    for i in 0..10 {
        let [u, v] = circle(i, 10);
        m = m
            .cylinder([48., 14. * u, 80. + 14. * v], 0, 3.8, 12., SLATE)
            .cylinder([56., 14. * u, 80. + 14. * v], 0, 4., 1.4, EDGE);
    }
    for s in [-1., 1.] {
        let y = s * 19.;
        m = m
            .cuboid([-29., y - 3., 29.], [49., y + 3., 33.], OAK)
            .capsule([48., y, 31.], [59., y, 37.], 2.65, COPPER)
            .capsule([-19., y, 32.], [11., y, 64.], 2.3, EDGE)
            .capsule([38., y, 32.], [17., y, 64.], 2.8, EDGE);
        for z in [66., 112.] {
            m = m
                .ellipsoid([17., 0., z], [20., 79., 3.8], COAT)
                .ellipsoid([17., s * 56., z + 1.], [16., 12., 3.], LINEN)
                .ellipsoid([17., s * 56., z + 2.], [10., 7., 3.], COAT)
                .capsule([0., 0., z], [7., s * 66., z], 1.7, COPPER);
            for k in 0..5 {
                let w = s * (13. + 9. * k as f32);
                m = m.capsule([4., w, z + 1.], [31., w, z + 1.], 1.7, PAINT);
            }
        }
        for x in [9., 24.] {
            m = m
                .capsule([x, s * 52., 68.], [x, s * 54., 111.], 2., SLATE)
                .capsule([x, s * 16., 68.], [x, s * 20., 111.], 1.45, EDGE)
                .capsule([x, s * 54., 111.], [x, s * 16., 68.], 0.7, IRONWORK)
                .capsule([x, s * 52., 68.], [x, s * 20., 111.], 0.7, IRONWORK);
        }
        m = m.ellipsoid(
            [17., 78. * s, 112.],
            [2.6, 2., 2.5],
            if s > 0. { HOT } else { LIGHT },
        );
    }
    // A brass-edged windscreen and the ice mail cases under the wing.
    m = m
        .ellipsoid([-13., 0., 94.], [14., 11., 4.], COPPER)
        .ellipsoid([-13., 0., 96.], [12., 9., 3.], plain(COAL))
        .ellipsoid(
            [-4., 0., 99.],
            [3., 10., 10.],
            textured(GLASS, Texture::Pane(5)),
        )
        .ellipsoid([-4., 0., 106.], [2.7, 6., 1.7], LIGHT);
    for (x, y) in [(-23., 38.), (-4., 41.), (-22., 57.)] {
        m = m
            .cuboid([x, y, 1.], [x + 16., y + 15., 16.], OAK)
            .cuboid([x + 6., y - 1., 1.], [x + 9., y + 16., 17.], COPPER)
            .cuboid([x + 5., y + 9., 17.], [x + 12., y + 13., 18.], plain(PAPER));
    }
    m
}

pub(super) fn propeller(frame: u8) -> Model {
    let mut m = Model::new();
    for s in [-1., 1.] {
        let (u, v) = (frame as f32 * TAU / 16.).sin_cos();
        let at = |r: f32| [0., s * u * r, s * v * r];
        m = m
            .capsule(at(0.), at(33.), 2.5, OAK)
            .capsule(at(31.), at(36.), 2.55, FRAME);
    }
    m
}
