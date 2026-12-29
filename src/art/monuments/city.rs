//! The last cinema on the line and the pharmacy at the night market.

use super::*;

const NEON: Material = textured(FLARE, Texture::Glowing);
const NIGHT: Material = textured(DENIM, Texture::Plates(12., 9.)).snowed(0.55);
const WINDOWS: Material = textured(GLASS, Texture::Pane(5));

/// Twin ticket booths, a marquee of individual bulbs and a vertical sign
/// whose letters are bent glass tubes, including when seen from the street.
pub(super) fn cinema() -> Model {
    let cladding = textured(
        [0x251824, 0x3f1e32, 0x66283b, 0x994352, 0xb5686e],
        Texture::Plates(18., 12.),
    );
    let mut m = Model::new()
        .shadow([0., 0.], [56., 56.])
        .cuboid([-43., -41., 0.], [43., 41., 6.], SANDSTONE)
        .cuboid([-40., -39., 6.], [40., 32., 94.], cladding)
        .cuboid([-42., -40., 91.], [42., 35., 97.], EDGE)
        .cuboid([-41., -39., 97.], [41., 34., 99.], plain(SNOW))
        .cuboid([-34., -32., 99.], [22., 21., 110.], SLATE)
        .cuboid([-19., -18., 110.], [14., 7., 118.], PAINT);
    for face in [0, 1] {
        let q = |a, b: f32, z| {
            if face == 0 {
                [a, b + 7., z]
            } else {
                [b + 7., a, z]
            }
        };
        // Two full-height leaves under the canopy. A ticket hatch is
        // built into each side of the vestibule, at a standing height.
        m = m
            .cuboid(q(-31., 23., 3.), q(31., 34., 55.), WINDOWS)
            .cuboid(q(-33., 32., 1.), q(33., 36., 4.), EDGE)
            .cuboid(q(-42., 20., 56.), q(43., 42., 60.), NIGHT)
            .cuboid(q(-42., 36., 60.), q(43., 42., 76.), plain(PANEL))
            .cuboid(q(-43., 20., 75.), q(44., 43., 79.), EDGE)
            .cuboid(q(-43., 42., 75.), q(44., 44., 77.), NEON);
        for n in 0..15 {
            let a = -40. + n as f32 * 5.7;
            m = m.ellipsoid(q(a, 42., 58.), [1.4; 3], LIGHT);
            let mut rng = fastrand::Rng::with_seed(19 + n);
            for row in 0..2 {
                let h = 63. + row as f32 * 6.;
                if rng.bool() {
                    m = m.cuboid(q(a, 42., h), q(a + 3., 42.8, h + 3.), plain(COAL));
                }
            }
        }
        for a in [-30., 0., 30.] {
            m = m.cuboid(q(a - 1., 26., 4.), q(a + 1., 35., 56.), COPPER);
        }
        for sign in [-1., 1.] {
            let a = sign * 5.;
            m = m.capsule(q(a, 36., 21.), q(a, 36., 32.), 1.3, COPPER);
        }
        m = m
            .cuboid(q(-29., 34., 20.), q(29., 35., 22.), FRAME)
            .cuboid(q(-41., 29., 5.), q(-31., 37., 39.), PAINT)
            .cuboid(q(-41., 37., 23.), q(-31., 38., 36.), LIGHT)
            .cuboid(q(-42., 37., 21.), q(-30., 40., 24.), EDGE);
    }
    // The projector hangs from the lip of the canopy, above head height.
    m = m
        .cuboid([-5., 42., 53.], [5., 49., 59.], IRONWORK)
        .cylinder([0., 49., 56.], 1, 3., 2., COPPER)
        .cylinder([0., 51., 56.], 1, 2., 1., LIGHT)
        .cuboid([1., 10., 78.], [35., 37., 169.], NIGHT)
        .cuboid([-2., 6., 168.], [38., 40., 173.], EDGE)
        .cuboid([4., 9., 173.], [32., 36., 178.], NEON);
    for x in [1., 35.] {
        m = m.cylinder([x, 38., 78.], 2, 1.8, 88., NEON);
    }
    for y in [12., 27., 33.] {
        m = m.cylinder([36., y, 78.], 2, 1.3, 85., LIGHT);
    }
    // L U X
    for (p, q) in [
        ([9., 160.], [9., 136.]),
        ([9., 136.], [27., 136.]),
        ([9., 125.], [9., 104.]),
        ([9., 104.], [13., 101.]),
        ([13., 101.], [23., 101.]),
        ([23., 101.], [27., 104.]),
        ([27., 104.], [27., 125.]),
        ([9., 97.], [27., 81.]),
        ([9., 81.], [27., 97.]),
    ] {
        m = m.capsule([p[0], 39., p[1]], [q[0], 39., q[1]], 1.95, LIGHT);
    }
    m
}

/// The pharmacy trades through the hatch below its cross. A covered
/// counter faces the street, with two storeys of stock above it.
pub(super) fn market() -> Model {
    let facade = textured(STONE, Texture::Plates(12., 17.)).grimy(0.55);
    let mut m = Model::new()
        .shadow([0., 0.], [53., 55.])
        .cuboid([-41., -40., 0.], [40., 39., 6.], SANDSTONE)
        .cuboid([-39., -38., 6.], [38., 35., 64.], IRONWORK)
        .cuboid([-37., -37., 64.], [36., 33., 124.], facade)
        .cuboid([-37., -37., 124.], [15., 24., 180.], facade)
        .cuboid([-40., -40., 178.], [18., 27., 184.], EDGE)
        .cuboid([-38., -38., 184.], [16., 25., 187.], plain(SNOW))
        .cylinder([-30., -31., 187.], 2, 1.1, 21., EDGE)
        .ellipsoid([-30., -31., 208.], [2.5; 3], HOT);
    for (z, x, y) in [(64., 36., 33.), (124., 15., 24.)] {
        m = m.cuboid([-40., -40., z - 4.], [39., 37., z + 1.], EDGE);
        for i in 0..2 {
            let left = -32. + i as f32 * 23.;
            let pane = if i == 0 { WINDOWS } else { LIGHT };
            m = m
                .cuboid([left, y, z + 17.], [left + 17., y + 1., z + 44.], pane)
                .cuboid([x, left, z + 17.], [x + 1., left + 17., z + 44.], WINDOWS)
                .cuboid(
                    [left + 7., y + 1., z + 17.],
                    [left + 9., y + 2., z + 44.],
                    IRONWORK,
                )
                .cuboid([left - 1., y, z + 14.], [left + 18., y + 4., z + 17.], EDGE);
        }
    }
    m = service_door(m, -21., 36., SLATE)
        .cuboid([-2., 34., 21.], [36., 37., 49.], plain(SOOT))
        .cuboid([-2., 37., 31.], [36., 39., 33.], OAK)
        .cuboid([-3., 34., 18.], [39., 45., 22.], OAK)
        .cuboid([0., 36., 4.], [35., 38., 18.], PAINT);
    for i in 0..6 {
        let x = 1. + i as f32 * 6.;
        let cloth = if i % 2 == 0 { PAINT } else { plain(PAPER) };
        m = m
            .cuboid([x, 33., 52.], [x + 6., 47., 55.], cloth)
            .cuboid([x, 46., 46.], [x + 6., 48., 54.], cloth)
            .cylinder([x + 2., 39., 33.], 2, 2., 6. + x % 4., COPPER)
            .cylinder([x + 2., 39., 35.], 2, 2.2, 3., plain(PAPER));
    }
    let mint = textured(JADE, Texture::Glowing);
    m.cuboid([35., -4., 65.], [42., 27., 109.], SLATE)
        .cuboid([42., 0., 83.], [44., 23., 91.], mint)
        .cuboid([42., 8., 75.], [44., 15., 99.], mint)
}

/// The only reel that will still run. A speed skater in a pilot's cap and
/// a long scarf. The extended leg crosses behind the other on each stroke.
pub(super) fn skater(stride: u8, forward: bool) -> Model {
    let way = if forward { Vec2::X } else { -Vec2::X };
    let q = |x: f32, y: f32, z: f32| (way * x + way.perp() * y).extend(z);
    let time = stride as f32 * TAU / 8.;
    let bounce = (time * 2.).cos() * 1.3;
    let film = textured(
        [0x364961, 0x7f9eae, 0x89b8cf, 0xb5e0ec, 0xd7f4f3],
        Texture::Glowing,
    );
    let flare = textured(
        [0x839191, 0x9ab8b8, 0xf2daac, 0xfff3d9, 0xffffe8],
        Texture::Glowing,
    );
    let scarf = textured(
        [0x4b1f26, 0x8c1d32, 0x982032, 0xce2635, 0xff613d],
        Texture::Glowing,
    );
    let shade = textured(
        [0x070c1e, 0x0d1523, 0x102039, 0x182444, 0x293f5d],
        Texture::Glowing,
    );
    let chin = 33. + bounce;
    let mut m = Model::body()
        .capsule(q(-1., 0., 18. + bounce), q(4., 0., 26. + bounce), 6.1, film)
        .ellipsoid(q(7., 0., chin), [4.4, 4.1, 4.6], flare)
        .ellipsoid(q(5., 0., chin + 2.4), [5.4, 4.8, 4.5], shade)
        .capsule(q(7., 0., chin + 3.1), q(12., 0., chin + 2.4), 1.34, film)
        .capsule(q(2., 0., chin - 2.5), q(6., 0., chin - 3.8), 3.4, scarf);
    for side in [-1., 1.] {
        let p = side * time.sin();
        let knee = q(4. + p * 6., side * 3.5, 10.1 + bounce);
        let x = -4. + p * 10.;
        let y = side * (4. - p * 3.);
        let z = 2.1 + (-p).max(0.).powi(2) * 4.2;
        let elbow = q(1. - p * 8., side * 6.3, 21. + bounce);
        let hand = q(4. - p * 15., side * 7., 24. + bounce - p * 3.);
        m = m
            .capsule(
                q(4., side * 3.7, chin + 1.),
                q(5., side * 4., chin - 2.),
                1.75,
                shade,
            )
            .capsule(q(-2., side * 2., 17. + bounce), knee, 3.45, shade)
            .capsule(knee, q(x, y, z + 1.3), 2., film)
            .capsule(q(x - 1., y, z), q(x + 4., y, z), 1.8, shade)
            .capsule(q(x - 3., y, z - 1.55), q(x + 5., y, z - 1.55), 0.75, flare)
            .capsule(q(4., side * 3.8, 25. + bounce), elbow, 2.6, film)
            .capsule(elbow, hand, 1.84, film)
            .ellipsoid(hand, [1.95; 3], flare);
    }
    let mut from = q(3., 1., chin - 3.);
    for i in 1..6 {
        let x = i as f32;
        let to = q(
            3. - x * 4.2,
            1.5,
            chin - 3. + x * 0.71 + (time * 2. + x).sin() * 2.,
        );
        m = m.capsule(from, to, 2.05, scarf);
        from = to;
    }
    m
}
