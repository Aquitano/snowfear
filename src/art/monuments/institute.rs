//! The machines of the Institute. Visible structure even in the dark.
//! A steerable radio dish on a split yoke, a bank of cold sleep capsules.

use super::*;

const UV: Material = textured(VIOLET, Texture::Glowing);
const PORCELAIN: Material = textured(RIME, Texture::Plates(14., 9.))
    .grimy(0.55)
    .snowed(0.45);

pub(super) fn antenna() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [56., 53.])
        .cylinder([0., 0., 0.], 2, 39., 12., SANDSTONE)
        .cylinder([0., 0., 12.], 2, 34., 8., SLATE)
        .cylinder([0., 0., 20.], 2, 32., 4., UV)
        .cylinder([0., 0., 24.], 2, 32., 4., EDGE);
    for sign in [-1., 1.] {
        let q = |x: f32, z| [(x - 22.) * sign, (x + 22.) * sign, z];
        m = m
            .capsule(q(-13., 27.), q(0., 89.), 5.3, EDGE)
            .capsule(q(13., 27.), q(0., 89.), 5.3, SLATE)
            .capsule(q(0., 89.), [0., 0., 89.], 4.6, COPPER)
            .ellipsoid(q(0., 89.), [9.; 3], SLATE)
            .capsule(q(-10., 43.), q(10., 43.), 3.8, PAINT);
    }
    // A paraboloid tilted towards one side. The three stays meet at the
    // receiver. Its inner panels stop short of the exposed outer ribs.
    let axis = Vec3::new(0.19, 0.72, 0.85).normalize();
    let up = axis.cross(Vec3::X).normalize();
    let across = up.cross(axis);
    let centre = Vec3::new(-7., -18., 104.);
    let at = |i, r: f32| {
        let [u, v] = circle(i, 32);
        centre + (u * across + v * up) * r + axis * (r * r * 0.0065)
    };
    let focus = centre + axis * 61.;
    m = m
        .capsule([0., 0., 72.], centre, 10., SLATE)
        .ellipsoid(centre, [13.; 3], IRONWORK)
        .ellipsoid(centre + axis * 8., [8.; 3], UV)
        .ellipsoid(focus, [5.; 3], UV)
        .capsule(focus, focus + axis * 9., 2., COPPER);
    for i in 0..32 {
        for r in [16., 31., 46., 58.] {
            let paint = if r == 58. { PORCELAIN } else { COPPER };
            m = m.capsule(at(i, r), at(i + 1, r), 1.65, paint);
        }
        for j in 0..4 {
            let r = 10. + 12. * j as f32;
            m = m.capsule(at(i, r), at(i, r + 12.), 1.2, EDGE);
            if j < 3 && !(22..=25).contains(&i) {
                for s in 0..3 {
                    let r = r + s as f32 * 4.;
                    m = m.capsule(at(i, r), at(i + 1, r), 2.3, PORCELAIN);
                }
            }
        }
        if i % 4 == 0 {
            m = m.ellipsoid(at(i, 58.), [2.4; 3], UV);
        }
        if [5, 15, 26].contains(&i) {
            m = m.capsule(at(i, 45.), focus, 1.3, SLATE);
        }
    }
    m
}

pub(super) fn sleep_engine() -> Model {
    let fluid = textured(
        [0x25183c, 0x52377e, 0x7846b4, 0xba7fe7, 0xf5c3fc],
        Texture::Pane(5),
    );
    let inside = plain(DENIM).grimy(0.8);
    let mut m = Model::new()
        .shadow([0., 0.], [56., 54.])
        .cuboid([-41., -39., 0.], [41., 39., 9.], SANDSTONE)
        .cuboid([-38., -38., 9.], [38., 38., 17.], SLATE)
        .cuboid([-26., -28., 12.], [23., 23., 39.], IRONWORK);
    for (x, y, h, r) in [
        (-20., -20., 151., 19.),
        (25., -10., 112., 16.),
        (-11., 24., 100., 15.),
    ] {
        let z = 36. + (h - 48.) * 0.44;
        m = m
            .cylinder([x, y, 13.], 2, r + 3., 16., IRONWORK)
            .cylinder([x, y, 28.], 2, r + 2., 3., UV)
            .cylinder([x, y, 31.], 2, r + 1., 6., PORCELAIN)
            .cylinder([x, y, 37.], 2, r, h - 37., fluid)
            .cylinder([x, y, h - 12.], 2, r + 1., 3., UV)
            .cylinder([x, y, h - 9.], 2, r + 2., 13., SLATE)
            .cylinder([x, y, h + 4.], 2, r + 1., 6., EDGE)
            .cylinder([x, y, h + 10.], 2, r - 5., 3., PAINT)
            .cylinder([x, y, h + 13.], 2, 3., 4., UV);
        for i in 0..4 {
            let [u, v] = circle(i, 4);
            let d = r + 1.;
            m = m
                .cylinder([x + u * d, y + v * d, 19.], 2, 2., h - 14., PORCELAIN)
                .cylinder([x + u * d, y + v * d, h * 0.5], 2, 2.4, 6., COPPER);
        }
        m = m
            .cylinder([x - 6., y - 6., 37.], 2, 4., h - 43., UV)
            .ellipsoid([x, y, z + 16.], [5., 5., 7.], inside)
            .ellipsoid([x, y, z + 2.], [7., 7., 10.5], inside)
            .capsule([x + 2., y + 4., z], [x + 5., y + 4., z - 14.], 2.7, inside)
            .capsule([x - 3., y, z], [x - 3., y - 4., z - 15.], 2.7, inside)
            .capsule(
                [x + 3., y + 4., z + 6.],
                [x - 2., y + 5., z + 13.],
                2.2,
                inside,
            )
            .capsule([x, y, z + 22.], [x - 10., y, h - 15.], 1.4, IRONWORK)
            .capsule([x, y, h + 12.], [x - 4., y - 11., h + 22.], 3.1, COPPER)
            .capsule([x - 4., y - 11., h + 22.], [-23., -32., 163.], 3.2, COPPER);
    }
    // Graph paper and an illuminated pulse trace on the console.
    m = m
        .cuboid([12., 13., 10.], [36., 38., 54.], EDGE)
        .cuboid([13., 38., 28.], [35., 40., 52.], plain(COAL))
        .cuboid([11., 37., 25.], [36., 47., 28.], SLATE);
    let trace = [
        [15., 39.],
        [19., 39.],
        [22., 47.],
        [25., 32.],
        [27., 39.],
        [33., 39.],
    ];
    for p in trace.windows(2) {
        m = m.capsule(
            [p[0][0], 41., p[0][1]],
            [p[1][0], 41., p[1][1]],
            1.2,
            textured(JADE, Texture::Glowing),
        );
    }
    for i in 0..4 {
        m = m.cylinder(
            [15. + i as f32 * 5., 43., 28.],
            2,
            1.4,
            1.8,
            if i == 0 { HOT } else { LIGHT },
        );
    }
    m
}
