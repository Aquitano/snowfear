//! The last cinema on the line and a cluster of flats above the night market.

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
        m = m
            .cuboid(q(-29., 22., 6.), q(29., 34., 36.), WINDOWS)
            .cuboid(q(-42., 20., 37.), q(43., 48., 43.), NIGHT)
            .cuboid(q(-42., 38., 43.), q(43., 48., 57.), plain(PANEL))
            .cuboid(q(-43., 20., 56.), q(44., 49., 60.), EDGE)
            .cuboid(q(-43., 47., 56.), q(44., 50., 58.), NEON);
        for n in 0..15 {
            let a = -40. + n as f32 * 5.7;
            m = m.ellipsoid(q(a, 48., 41.), [1.4; 3], LIGHT);
            let mut rng = fastrand::Rng::with_seed(19 + n);
            // The letters on the changeable board have been taken down.
            for row in 0..2 {
                let h = 45. + row as f32 * 6.;
                if rng.bool() {
                    m = m.cuboid(q(a, 48., h), q(a + 3., 48.8, h + 3.), plain(COAL));
                }
            }
        }
        for a in [-33., -24., -16., -8., 0., 8., 16., 24., 33.] {
            m = m
                .cuboid(q(a - 1., 26., 6.), q(a + 1., 35., 36.), COPPER)
                .cuboid(q(a - 1., 24., 63.), q(a + 1., 28., 87.), FRAME);
        }
        for a in [-29., 24.] {
            m = m
                .cuboid(q(a - 6., 28., 5.), q(a + 6., 45., 25.), PAINT)
                .cuboid(q(a - 5., 32., 14.), q(a + 5., 46., 23.), LIGHT)
                .cuboid(q(a - 7., 32., 22.), q(a + 7., 49., 26.), EDGE)
                .cuboid(q(a - 6., 45., 8.), q(a + 6., 46., 10.), NEON);
        }
        for z in [69., 75., 81.] {
            m = m.cuboid(q(-40., 27., z), q(41., 29., z + 2.), NEON);
        }
    }
    m = m
        .cuboid([1., 10., 56.], [35., 37., 169.], NIGHT)
        .cuboid([-2., 6., 168.], [38., 40., 173.], EDGE)
        .cuboid([4., 9., 173.], [32., 36., 178.], NEON);
    for x in [1., 35.] {
        m = m.cylinder([x, 38., 59.], 2, 1.8, 107., NEON);
    }
    for y in [12., 27., 33.] {
        m = m.cylinder([36., y, 67.], 2, 1.3, 96., LIGHT);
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
        ([9., 90.], [27., 66.]),
        ([9., 66.], [27., 90.]),
    ] {
        m = m.capsule([p[0], 39., p[1]], [q[0], 39., q[1]], 1.95, LIGHT);
    }
    m
}

/// Three ages of concrete around a roof garden. There is one flat with
/// a greenhouse, one scaffold with fire escapes, and a striped stall below.
pub(super) fn market() -> Model {
    let mut m = Model::new().shadow([0., 0.], [53., 55.]).cuboid(
        [-43., -43., 0.],
        [43., 43., 7.],
        SANDSTONE,
    );
    let facade = textured(STONE, Texture::Plates(12., 17.)).grimy(0.55);
    for (x, y, w, d, floors) in [
        (-40., -39., 45., 43., 9),
        (7., -30., 32., 48., 6),
        (-38., 6., 47., 32., 4),
    ] {
        let roof = 9. + 19. * floors as f32;
        m = m
            .cuboid([x, y, 7.], [x + w, y + d, roof], facade)
            .cuboid(
                [x - 2., y - 2., roof],
                [x + w + 2., y + d + 2., roof + 5.],
                EDGE,
            )
            .cuboid(
                [x + 3., y + 4., roof + 5.],
                [x + 19., y + 21., roof + 13.],
                SLATE,
            );
        for u in 0..3 {
            for j in 0..floors {
                let p = x + 2. + u as f32 * (w - 2.) / 3.;
                let q = y + 2. + u as f32 * (d - 2.) / 3.;
                let z = 13. + 19. * j as f32;
                let pane = match (u * 5 + j * 3 + floors) % 7 {
                    0 | 1 => LIGHT,
                    2 if j < 3 => NEON,
                    _ => WINDOWS,
                };
                m = m
                    .cuboid([p, y + d, z], [p + 7., y + d + 1., z + 10.], pane)
                    .cuboid([x + w, q, z], [x + w + 1., q + 7., z + 10.], pane)
                    .cuboid([p - 1., y + d, z - 2.], [p + 8., y + d + 3., z], EDGE)
                    .cuboid([x + w, q - 1., z - 2.], [x + w + 3., q + 8., z], EDGE);
            }
        }
        for j in 0..floors {
            let z = 12. + j as f32 * 19.;
            let a = x + w * 0.37;
            m = m
                .cuboid([x, y + d, z - 3.], [a, y + d + 7., z], SLATE)
                .capsule([x, y + d + 7., z + 7.], [a, y + d + 7., z + 7.], 0.9, EDGE);
            for u in 0..4 {
                m = m.cylinder(
                    [x + (a - x) * u as f32 / 3., y + d + 7., z],
                    2,
                    0.65,
                    7.,
                    PAINT,
                );
            }
        }
    }
    m = m
        .cuboid([10., 20., 6.], [41., 40., 37.], OAK)
        .cuboid([9., 19., 18.], [42., 41., 34.], LIGHT)
        .cuboid([7., 18., 13.], [44., 44., 18.], SLATE)
        .cylinder([-30., -31., 189.], 2, 1.1, 19., EDGE)
        .ellipsoid([-30., -31., 208.], [2.5; 3], NEON);
    for j in 0..7 {
        let x = 5. + j as f32 * 6.;
        let coat = if j % 2 == 0 { PAINT } else { plain(PAPER) };
        m = m.cuboid([x, 20., 34.], [x + 6., 47., 38.], coat).cuboid(
            [x, 46., 27.],
            [x + 6., 48., 36.],
            coat,
        );
    }
    for y in [-28., -20.] {
        m = m.cylinder([43., y, 11.], 2, 1.3, 109., PAINT);
    }
    for i in 0..14 {
        let z = 15. + 7.5 * i as f32;
        m = m.capsule([43., -28., z], [43., -20., z], 0.76, EDGE);
    }
    // The tall rectangular pharmacy sign, with a turquoise neon cross.
    let mint = textured(JADE, Texture::Glowing);
    m.cuboid([37., 1., 65.], [45., 18., 107.], SLATE)
        .cuboid([45., 2., 85.], [47., 17., 91.], mint)
        .cuboid([45., 7., 78.], [47., 12., 98.], mint)
        .cuboid([7., -30., 110.], [40., 20., 113.], NEON)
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
