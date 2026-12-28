use super::*;

const ULTRA: Material = textured(VIOLET, Texture::Glowing);
const ENAMEL: Material = textured(PALE, Texture::Plates(14., 21.)).grimy(0.52);

fn surround(mut m: Model, width: f32, posts: f32, colour: Material) -> Model {
    for x in [-posts, posts] {
        m = m
            .cuboid([x - 3., -4., 0.], [x + 3., 5., 60.], ENAMEL)
            .cuboid([x - 2., 5., 9.], [x + 2., 7., 35.], colour)
            .cuboid([x - 4., -5., 0.], [x + 4., 6., 8.], EDGE);
    }
    m.cuboid([-width, -8., 52.], [width, 11., 60.], ENAMEL)
        .cuboid([-15., 7., 47.], [15., 16., 52.], colour)
        .cuboid([-width, 10., 54.], [width, 12., 58.], DARK)
}

/// A model of the local star system stands over the entrance. The third
/// point on the blue orbit is a dark wooden bead.
pub(super) fn diagram() -> Model {
    let mut m = surround(Model::new(), 50., 24., ULTRA)
        .cuboid([-41., -4., 58.], [41., 7., 107.], SLATE)
        .cuboid([-36., 6., 61.], [36., 9., 103.], DARK)
        .ellipsoid([0., 11., 82.], [7., 5., 7.], LIGHT);
    for (radius, mat, tilt) in [(16., ULTRA, 0.42), (31., BLUE, -0.26)] {
        let around = |a: f32| {
            let x = radius * a.cos();
            [x, 11., 82. + radius * 0.47 * a.sin() + tilt * x]
        };
        for i in 0..28 {
            let at = around(i as f32 * TAU / 28.);
            m = m.capsule(at, around((i + 1) as f32 * TAU / 28.), 0.86, mat);
            if [0, 11, 21].contains(&i) {
                let stone = if i == 21 && radius > 20. {
                    OAK
                } else {
                    PALE_METAL
                };
                m = m.ellipsoid(at, [3., 3., 3.], stone);
            }
        }
    }
    eave(m, [0., 16., 106.], 44., 26., ENAMEL)
}

/// The receiver has two ranks of vertical pickups. The painted trace
/// on the panel is the last signal they heard.
pub(super) fn receiver() -> Model {
    let mut m = surround(Model::new(), 48., 24., PALM)
        .cuboid([-46., -7., 59.], [46., 7., 84.], SLATE)
        .cuboid([-39., 7., 62.], [39., 9., 81.], DARK);
    let wave = [
        0., 0., 2., -3., 0., 4., -5., 1., 0., 0., -2., 7., -8., 1., 0., 0.,
    ];
    for (i, pair) in wave.windows(2).enumerate() {
        let x = -37.5 + i as f32 * 5.;
        m = m.capsule(
            [x, 10., 71. + pair[0]],
            [x + 5., 10., 71. + pair[1]],
            0.88,
            PALM,
        );
    }
    m = eave(m, [0., 13., 83.], 47., 24., PALE_METAL);
    for (i, h) in [31., 39., 23., 17., 34., 29., 47.].into_iter().enumerate() {
        let x = -36. + i as f32 * 12.;
        m = m
            .cylinder([x, 0., 89.], 2, 1.3, h, EDGE)
            .cylinder(
                [x, 0., 87. + h],
                2,
                2.,
                4.,
                if i % 3 == 0 { PALM } else { PALE_METAL },
            )
            .cylinder([x, 0., 88.], 2, 3.8, 5., IRONWORK);
    }
    m
}

/// Three little paper stars cut from patient charts are still taped to
/// the transom above the bed bay. A fourth hangs by a thread.
pub(super) fn stars() -> Model {
    let mut m = Model::new()
        .cuboid([-32., -9., 55.], [32., 9., 98.], ENAMEL)
        .cuboid([-30., -5., 60.], [30., 11., 93.], plain(GLASS))
        .cuboid([-34., -11., 52.], [34., 14., 57.], SLATE)
        .cuboid([-12., 9., 48.], [12., 14., 52.], COLD);
    for (x, z, r) in [
        (-20., 79., 7.),
        (0., 74., 10.),
        (19., 82., 6.),
        (37., 52., 7.5),
    ] {
        for i in 0..5 {
            let a = i as f32 * TAU / 5.;
            let px = x + a.sin() * r;
            let pz = z + a.cos() * r;
            m = m.capsule(
                [x, 13., z],
                [px, 13., pz],
                1.2,
                if x == 0. { ULTRA } else { LIGHT },
            );
        }
    }
    m = m
        .cuboid([-34., -13., 98.], [39., 15., 102.], PALE_METAL)
        .cylinder([37., 13., 59.], 2, 0.58, 40., EDGE);
    for i in 0..3 {
        let x = -27. + i as f32 * 16.;
        m = m.cuboid([x, 10., 94.], [x + 13., 13., 96.], COLD);
    }
    m
}
