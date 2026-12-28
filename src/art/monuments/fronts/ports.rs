use super::*;

const KHAKI: Material = textured(LINEN, Texture::Creased).grimy(0.73);
const NAVY: Material = textured(DENIM, Texture::Creased);

/// The camp's hanging stores. Six pears left in straw in an open crate.
pub(super) fn stores() -> Model {
    let mut m = Model::new()
        .cuboid([-38., -7., 53.], [38., 8., 75.], OAK)
        .cuboid([-42., -9., 50.], [42., 14., 55.], EDGE)
        .cuboid([-5., 7., 46.], [5., 12., 50.], LIGHT);
    for x in [-24., 24.] {
        m = m
            .cylinder([x, 0., 0.], 2, 2.4, 86., EDGE)
            .capsule([x, 0., 34.], [x * 0.52, 0., 51.], 1.6, FRAME)
            .cuboid([x - 6., 7., 55.], [x + 6., 12., 71.], PAINT);
    }
    m = typeface(m, "12", [0., 9., 58.], 3., plain(PAPER));
    // Folded canvas, tied more tightly at the left of the ridge.
    for i in 0..9 {
        let w = 46. - i as f32 * 4.8;
        let z = 75. + i as f32 * 2.4;
        m = m.cuboid([-w, -13., z], [w, 17., z + 3.], KHAKI);
    }
    for y in [-12., 17.] {
        m = m.capsule([-48., y, 75.], [0., y, 99.], 1.5, EDGE).capsule(
            [0., y, 99.],
            [48., y, 75.],
            1.5,
            EDGE,
        );
    }
    m = m.cuboid([18., 8., 53.], [40., 22., 62.], OAK);
    for (i, z) in [63., 63., 63., 63., 66., 66.].into_iter().enumerate() {
        let x = 20. + 4.4 * i as f32 - if i >= 4 { 11. } else { 0. };
        m = m
            .ellipsoid([x, 18., z], [2.2, 2.2, 2.5], plain(LEMON))
            .cylinder([x, 18., z + 1.], 2, 1.3, 3., plain(GREEN));
    }
    m
}

/// The cabin clamped to the radio mast is wrapped in striped parachute
/// cloth. Its two pennants have frozen mid-flight.
pub(super) fn aerial() -> Model {
    let mut m = Model::new()
        .cuboid([-22., -13., 62.], [22., 13., 87.], IRONWORK)
        .cuboid([-26., -14., 60.], [26., 15., 64.], FRAME)
        .cuboid([-8., 11., 58.], [8., 15., 61.], LIGHT);
    m = panes(m, [0., 14., 68.], 4, 13., LIGHT);
    for x in [-20., 20.] {
        m = m
            .capsule([0., 0., 36.], [x, 10., 62.], 1.85, EDGE)
            .cylinder([x, 5., 83.], 2, 0.95, 41., PALE_METAL);
        for i in 0..5 {
            let at = x - 5. * (i as f32 + 1.);
            let z = 109. + i as f32 * 1.4;
            m = m.cuboid(
                [at, 4., z + i as f32],
                [at + 5., 6., z + 12.],
                if i <= 1 { PAINT } else { KHAKI },
            );
        }
    }
    for i in -4i32..=4 {
        let x = i as f32 * 6.;
        let fall = (i.abs() * i.abs()) as f32 * 0.75;
        m = m.cuboid(
            [x - 3., -17., 97. - fall],
            [x + 3., 18., 101. - fall],
            if i.abs() % 3 == 0 { PAINT } else { KHAKI },
        );
    }
    m
}

/// A mail sorter built over the gangway with a canvas sack slung
/// between the two cars and an envelope picked out in cream on red.
pub(super) fn sorting() -> Model {
    let mut m = Model::new();
    for x in [-40., 40.] {
        m = m
            .cuboid([x - 3., -6., 0.], [x + 3., 7., 69.], SLATE)
            .cuboid([x - 4., -7., 17.], [x + 4., 8., 22.], PALE_METAL)
            .capsule([x, 2., 31.], [x * 0.68, 2., 58.], 2.2, COPPER);
    }
    m = m
        .cuboid([-46., -10., 56.], [46., 9., 83.], PAINT)
        .cuboid([-49., -11., 54.], [49., 11., 59.], SLATE)
        .cuboid([-10., 9., 51.], [10., 12., 55.], HOT)
        .cuboid([-16., 9., 62.], [16., 10., 79.], plain(PAPER));
    for x in [-15., 15.] {
        m = m.capsule([x, 11., 78.], [0., 11., 68.], 1., PAINT).capsule(
            [x, 11., 63.],
            [x * 0.37, 11., 70.],
            0.85,
            PAINT,
        );
        m = panes(m, [x * 2., 10., 64.], 2, 13., LIGHT);
    }
    for x in [20., 36.] {
        m = m.capsule([x, 11., 59.], [28., 15., 52.], 1.2, TAR);
    }
    m = m
        .ellipsoid([28., 15., 42.], [7., 5.5, 10.], KHAKI)
        .cuboid([23., 12., 49.], [33., 19., 52.], NAVY)
        .cuboid([26., 19., 40.], [31., 21., 46.], plain(PAPER));
    eave(m, [0., 15., 83.], 51., 28., SLATE)
}
