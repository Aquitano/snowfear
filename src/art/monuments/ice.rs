//! Across the ice. A sled party wintered under a whale's ribs. At the
//! next cut the screw is still biting into a vein of blue ice.

use super::*;

const BLUE: Material = textured(AZURE, Texture::Glowing);
const SNOWCAP: Material = plain(SNOW).snowed(0.8);

fn splinter(mut m: Model, x: f32, y: f32, r: f32, h: f32) -> Model {
    let edge = |z: f32| [x + r * 0.49, y + r * 0.54, z];
    m = m.turned(
        [x, y, 1.],
        &[
            [r, r * 0.86, 0.],
            [r * 0.84, r * 0.73, h * 0.7],
            [r * 0.55, r * 0.47, h * 0.89],
            [0.2, 0.2, h],
        ],
        CRYSTAL,
    );
    m.capsule(edge(9.), edge(h * 0.64), 1.25, BLUE)
        .capsule(edge(h * 0.64), [x, y, h], 0.87, BLUE)
}

pub(super) fn ribs() -> Model {
    let mut m =
        Model::new()
            .shadow([0., 0.], [68., 50.])
            .ellipsoid([0., 0., 5.], [69., 47., 10.], CRYSTAL);
    for (x, y, r, h) in [
        (-37., -31., 16., 142.),
        (-58., -11., 10., 103.),
        (-21., -40., 9., 92.),
        (17., -36., 14., 76.),
    ] {
        m = splinter(m, x, y, r, h);
    }
    // The spine bows back down into the ice behind the expedition hut.
    let backbone = |i: usize| {
        let x = i as f32 * 12. - 55.;
        let t = (x + 19.) / 82.;
        [x, -19. + 13. * t, 112. - 74. * t * t]
    };
    for i in 0..10 {
        let [x, y, z] = backbone(i);
        m = m.ellipsoid([x, y, z], [7., 9., 8.], BONE).capsule(
            [x, y, z],
            [x - 3., y - 7., z + 14.],
            3.,
            BONE,
        );
        if i < 9 {
            m = m.capsule(backbone(i), backbone(i + 1), 4.6, BONE);
        }
        let length = [32., 35., 41., 47., 51., 54., 55., 43., 32., 23.][i];
        let knee = [x + 3., y + length * 0.83, z * 0.79];
        let lower = [x + 6., y + length, z * 0.41];
        let tip = [x + 3., y + length * 0.83, 11.];
        // Several front ribs have snapped away to expose the shelter.
        m = m
            .capsule([x, y, z], [x, y + length * 0.43, z - 4.], 4.6, BONE)
            .capsule([x, y + length * 0.43, z - 4.], knee, 4., BONE)
            .capsule(
                [x, y, z + 6.],
                [x, y + length * 0.43, z + 1.],
                2.65,
                SNOWCAP,
            );
        if !(4..=6).contains(&i) {
            m = m
                .capsule(knee, lower, 3.8, BONE)
                .capsule(lower, tip, 2.4, BONE);
        } else {
            let icicle = 7. + (i * 3 % 5) as f32 * 2.;
            m = m.turned(
                [knee[0], knee[1], knee[2] - icicle],
                &[[0.25, 0.25, 0.], [2., 2., icicle]],
                CRYSTAL,
            );
        }
    }
    // A wide sledge. Its orange lamps are the visible route home.
    for y in [10., 34.] {
        m = m
            .capsule([-21., y, 10.], [47., y, 10.], 2.4, IRONWORK)
            .capsule([47., y, 10.], [56., y, 17.], 2.4, COPPER);
    }
    m = m
        .cuboid([-22., 3., 14.], [42., 41., 19.], OAK)
        .cuboid([-19., 6., 19.], [31., 37., 51.], PAINT)
        .cuboid([-15., 10., 30.], [32., 38., 44.], LIGHT)
        .cuboid([-22., 3., 50.], [34., 41., 54.], EDGE)
        .cuboid([-20., 4., 54.], [31., 40., 56.], SNOWCAP)
        .cylinder([25., 10., 50.], 2, 2.7, 21., IRONWORK)
        .cuboid([-4., 36., 19.], [7., 39., 49.], SLATE)
        .cuboid([33., 11., 19.], [44., 23., 36.], OAK);
    for i in 0..5 {
        let x = -17. + i as f32 * 11.;
        m = m.cuboid([x, 37., 21.], [x + 2., 39., 49.], COPPER);
    }
    for y in [15., 27.] {
        m = m.cuboid([31., y, 19.], [33., y + 2., 47.], COPPER);
    }
    m
}

pub(super) fn auger(near: bool) -> Model {
    let mut m = Model::new();
    if !near {
        m = m
            .shadow([0., 0.], [55., 57.])
            .cylinder([0., 0., 0.], 2, 43., 7., CRYSTAL)
            .cylinder([0., 0., 7.], 2, 28., 4., IRONWORK)
            .cylinder([0., 0., 11.], 2, 24., 1.5, BLUE)
            .cylinder([0., 0., 86.], 2, 7., 49., SLATE)
            .cylinder([0., 0., 90.], 2, 13., 37., FRAME)
            .cuboid([-23., -22., 125.], [23., 22., 136.], EDGE)
            .cuboid([-17., -17., 136.], [19., 19., 164.], PAINT)
            .cuboid([-13., -18., 142.], [20., 20., 155.], LIGHT)
            .cuboid([-22., -22., 164.], [24., 24., 170.], EDGE);
    }
    for n in 0..4 {
        if (n == 0) != near {
            continue;
        }
        let [u, v] = circle(1 + n * 2, 8);
        let point = |k: f32| [u * (50. - 5. * k), v * (50. - 5. * k), 8. + k * 25.];
        m = m.capsule(point(0.), point(5.), 3.8, FRAME).cylinder(
            [u * 50., v * 50., 0.],
            2,
            8.,
            14.,
            IRONWORK,
        );
        for i in 0..5 {
            let k = i as f32;
            let [a, b, z] = point(k);
            m = m.ellipsoid([a, b, z], [4.3; 3], EDGE);
            if n == 0 || n == 3 {
                continue;
            }
            let [c, d, w] = point(k + 1.);
            m = m.capsule([a, b, z], [-d, c, w], 1.6, IRONWORK).capsule(
                [c, d, w],
                [-b, a, z],
                1.6,
                IRONWORK,
            );
        }
    }
    if !near {
        for x in [-12., -1., 10.] {
            m = m.cuboid([x, 19., 141.], [x + 2., 21., 160.], SLATE);
        }
        m = m.cylinder([-13., 3., 170.], 2, 1.2, 22., EDGE).ellipsoid(
            [-13., 3., 192.],
            [2.5; 3],
            HOT,
        );
    }
    for (x, y, r, h) in [
        (-22., 33., 12., 44.),
        (35., -14., 13., 61.),
        (15., 40., 9., 23.),
        (-36., -19., 16., 93.),
    ] {
        if near == (x + y > 0.) {
            m = splinter(m, x, y, r, h);
        }
    }
    m
}

/// The flight has a 22.56 pixel pitch. Rotating in eighths of a turn
/// keeps the cutting edge continuous across the last frame.
pub(super) fn screw(frame: u8) -> Model {
    let mut m = Model::new()
        .cylinder([0., 0., 0.], 2, 7., 81., SLATE)
        .cylinder([0., 0., 71.], 2, 11., 9., PAINT);
    for i in 0..52 {
        let point = |n: usize, r: f32| {
            let [u, v] = circle(n + usize::from(frame) * 2, 16);
            [u * r, v * r, 2. + n as f32 * 1.41]
        };
        m = m
            .capsule(point(i, 15.), point(i + 1, 15.), 2.9, EDGE)
            .capsule(point(i, 14.), point(i, 6.), 2.4, COPPER)
            .capsule(point(i, 18.), point(i + 1, 18.), 1.24, BLUE);
    }
    m
}
