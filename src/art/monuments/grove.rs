//! Three more lives of the forest. A mill cut through by a water race,
//! the heated glass of the nursery, and the wreck that took root.

use super::*;

const BARK: Material = plain(DARK_WOOD).grimy(0.72).snowed(0.45);
const NEEDLE: Material = textured(NEEDLES, Texture::Eaten(GREEN, 0.21)).snowed(0.6);
const SAP: Material = textured(JADE, Texture::Glowing);

/// The race turns the pump shaft. The saw feeds its offcuts to the
/// firebox beside the door, with the hot return running under the grates.
pub(super) fn woodmill() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [56., 53.])
        .cuboid([-41., -36., 0.], [24., 36., 8.], SANDSTONE)
        .cuboid([-43., -36., 3.], [20., 34., 71.], OAK)
        .cuboid([-40., -37., 48.], [21., 35., 65.], LIGHT)
        .cuboid([-46., -40., 66.], [24., 38., 72.], SLATE)
        .cuboid([-40., -28., 72.], [-3., 0., 105.], OAK)
        .cuboid([-38., -26., 84.], [-2., 1., 98.], LIGHT)
        .cuboid(
            [25., -52., 1.],
            [47., 51., 10.],
            textured(TEAL, Texture::Pane(3)),
        )
        .cuboid([24., -52., 5.], [26., 51., 12.], EDGE)
        .cuboid([46., -52., 5.], [49., 51., 12.], EDGE)
        .cylinder([-30., -20., 95.], 2, 5., 51., IRONWORK)
        .cylinder([-30., -20., 141.], 2, 6., 7., PAINT);
    for i in 0..7 {
        let q = -37. + i as f32 * 9.;
        m = m.cuboid([q, 34., 8.], [q + 3., 36., 67.], BARK).cuboid(
            [19., q + 4., 8.],
            [23., q + 7., 66.],
            BARK,
        );
    }
    for i in 0..11 {
        let x = -46. + i as f32 * 6.;
        let z = 92. - (i as f32 - 5.).abs() * 4.;
        m = m
            .cuboid([x, -41., 70.], [x + 6., 39., z], BARK)
            .cuboid([x, -43., z], [x + 6., 42., z + 4.], EDGE)
            .cuboid([x, -44., z + 4.], [x + 6., 40., z + 6.], plain(SNOW));
    }
    m = m.cuboid([-42., -30., 104.], [0., 3., 109.], EDGE).cylinder(
        [19., 0., 47.],
        0,
        6.,
        30.,
        IRONWORK,
    );
    // The log deck runs along the back wall, clear of the front steps.
    for x in [-34., 12.] {
        m = m.cuboid([x, -51., 0.], [x + 4., -32., 14.], BARK);
    }
    for (y, z) in [(-40., 19.), (-50., 19.), (-45., 28.)] {
        m = m.cylinder([-45., y, z], 0, 5., 63., BARK).cylinder(
            [18., y, z],
            0,
            4.,
            1.,
            plain(WOOD),
        );
    }
    m = service_door(m, -24., 35., PAINT);
    // Ash pan, fire bars and a sloping feed full of pale split ends.
    m = m
        .cuboid([-6., 33., 2.], [20., 41., 36.], IRONWORK)
        .cuboid([-4., 41., 7.], [18., 43., 10.], EDGE)
        .cuboid([-2., 41., 14.], [16., 42., 26.], HOT)
        .cuboid([-4., 40., 30.], [18., 45., 34.], EDGE);
    for x in [0., 5., 10., 15.] {
        m = m.cylinder([x, 43., 13.], 2, 1., 14., IRONWORK).capsule(
            [x, 34., 36.],
            [x, 41., 41. + x % 4.],
            2.3,
            plain(WOOD),
        );
    }
    m.capsule([19., 37., 29.], [23., 37., 29.], 2.4, COPPER)
        .cylinder([23., 37., 0.], 2, 2.4, 29., COPPER)
        .cylinder([23., 37., 1.], 2, 4., 5., EDGE)
}

/// The third tin left a clean patch on the sill.
pub(super) fn seed_window(clear: bool) -> Model {
    let mut m = Model::new()
        .cuboid([-22., 0., 0.], [22., 3., 21.], COPPER)
        .cuboid([-23., 0., -1.], [23., 9., 2.], OAK);
    if !clear {
        return m.cuboid([-20., 3., 2.], [20., 5., 19.], CRYSTAL);
    }
    m = m
        .cuboid([-20., 3., 2.], [20., 4., 19.], plain(SOOT))
        .cuboid([1., 4., 2.], [9., 8., 2.5], plain(PALE));
    for (x, name) in [(-15., "IDA"), (-5., "LEO"), (15., "EVA")] {
        m = m
            .cuboid([x - 4., 4., 2.], [x + 4., 8., 13.], PAINT)
            .cuboid([x - 4.4, 4., 12.], [x + 4.4, 8.4, 14.], COPPER)
            .cuboid([x - 4., 8., 4.], [x + 4., 8.3, 10.], plain(PAPER));
        for (i, letter) in name.bytes().enumerate() {
            let ink = platforms::letter(letter);
            for bit in 0..15 {
                if ink & (1 << bit) != 0 {
                    let left = x - 3.3 + (i * 4 + 2 - bit % 3) as f32 * 0.6;
                    let base = 5. + (bit / 3) as f32 * 0.8;
                    m = m.cuboid(
                        [left, 8.3, base],
                        [left + 0.6, 8.6, base + 0.8],
                        plain(SOOT),
                    );
                }
            }
        }
    }
    m
}

/// A hot house made of two unequal gables. Each side of the greenhouse is
/// made of individual panes. A tree has broken the high ridge.
pub(super) fn nursery() -> Model {
    let glass = textured(
        [0x0c282d, 0x195352, 0x267575, 0x48a998, 0x8fecca],
        Texture::Pane(5),
    );
    let mut m = Model::new().shadow([0., 0.], [56., 54.]).cuboid(
        [-43., -39., 0.],
        [43., 39., 17.],
        SANDSTONE,
    );
    for (x, r, h) in [(-18., 21., 97.), (21., 16., 61.)] {
        m = m
            .cuboid([x - r, -36., 17.], [x + r, 36., h], glass)
            .cuboid([x - r - 2., -39., h], [x + r + 2., 39., h + 4.], COPPER)
            .cuboid([x - r - 1., -37., 21.], [x + r + 1., 37., 24.], SAP);
        for i in 0..7 {
            let y = -36. + i as f32 * 12.;
            for sign in [-1., 1.] {
                let edge = x + r * sign;
                m = m.cylinder([edge, y, 15.], 2, 1.5, h - 13., COPPER).capsule(
                    [edge + sign * 2., y, h + 2.],
                    [x, y, h + r + 5.],
                    1.7,
                    COPPER,
                );
            }
        }
        for i in 0..5 {
            let q = x - r + r * 0.5 * i as f32;
            m = m.cylinder([q, 37., 17.], 2, 1.55, h - 15., EDGE);
        }
        for u in 0..8 {
            let q = x - r + u as f32 * r * 0.25;
            let top = h + r - (x - q - r * 0.125).abs() + 2.;
            m = m
                .cuboid([q, -36., h], [q + r * 0.25, 36., top], glass)
                .cuboid([q, -36., top], [q + r * 0.25, 36., top + 1.6], plain(RIME));
        }
        for z in [32., (h + 31.) * 0.5, h - 8.] {
            m = m.cuboid([x - r - 2., -38., z], [x + r + 2., 38., z + 2.], COPPER);
        }
    }
    // The tall bay has the door and the seed cupboard above it. In the
    // low bay, seedlings sit in a trough on top of the water coils.
    m = service_door(m, -18., 39., SLATE);
    m = m
        .cuboid([1., 35., 3.], [39., 39., 28.], IRONWORK)
        .cuboid([2., 36., 27.], [38., 43., 34.], OAK)
        .cuboid([4., 38., 34.], [36., 42., 35.], plain(DARK_WOOD));
    for i in 0..5 {
        let x = 6. + i as f32 * 7.;
        let tip = 41. + 3. * (i as f32).sin();
        m = m
            .capsule([x, 40., 34.], [x, 40., tip], 1., NEEDLE)
            .ellipsoid([x + 1.7, 40., tip], [2.8, 1.4, 1.6], plain(LEAF))
            .ellipsoid([x - 1.6, 40., tip - 2.], [2.4, 1.4, 1.5], NEEDLE);
    }
    for z in [8., 15., 22.] {
        m = m.cylinder([5., 41., z], 0, 1.8, 30., COPPER);
    }
    for x in [5., 35.] {
        m = m
            .cylinder([x, 41., 0.], 2, 2.2, 24., COPPER)
            .cylinder([x, 41., 1.], 2, 3.4, 4., EDGE);
    }
    // A short flue outside the glass carries the boiler exhaust clear of the panes.
    m = m.cylinder([38., 17., 7.], 2, 5., 94., IRONWORK).cylinder(
        [38., 17., 99.],
        2,
        6.5,
        5.,
        EDGE,
    );
    for (x, y, z) in [
        (-48., 0., 145.),
        (-9., 28., 142.),
        (14., -12., 163.),
        (-29., -23., 176.),
    ] {
        m = m.capsule([-18., -6., 93.], [x, y, z], 5.5, BARK);
        for k in 0..9 {
            let [u, v] = circle(k, 9);
            let d = [11., 16., 19., 23., 13., 20., 16., 22., 14.][k];
            let h = z + (k % 3) as f32 * 5.;
            m = m
                .capsule([x, y, z], [x + u * d, y + v * d, h - 6.], 4.6, NEEDLE)
                .ellipsoid(
                    [x + u * d * 0.8, y + v * d * 0.8, h - 1.],
                    [6., 6., 3.],
                    plain(SNOW),
                );
            if k % 3 == 1 {
                m = m.ellipsoid([x + u * d, y + v * d, h - 12.], [2.5, 2.5, 3.], SAP);
            }
        }
    }
    m
}

/// A stranded ferry. The stem stands high on one shelf of the lake, oars
/// trapped under it. A pair of spruce grow where the funnel used to be.
pub(super) fn ferry() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [65., 46.])
        .ellipsoid([4., 0., 6.], [61., 41., 9.], CRYSTAL)
        .ellipsoid([-10., -18., 9.], [52., 29., 9.], plain(SNOW));
    for (i, w) in [24., 29., 30., 30., 30., 30., 29., 28., 25., 21., 14., 7.]
        .into_iter()
        .enumerate()
    {
        let x = -58. + i as f32 * 10.;
        let z = 21. + i as f32 * 2.2;
        m = m
            .cuboid([x, -w, 6.], [x + 10., w, z], BARK)
            .cuboid([x, -w - 1., z - 11.], [x + 10., w + 1., z - 5.], PAINT)
            .cuboid([x, -w - 2., z - 3.], [x + 10., w + 2., z + 1.], EDGE);
        for s in [-1., 1.] {
            m = m.cylinder([x, w * s, z], 2, 1., 11., COPPER).capsule(
                [x, w * s, z + 11.],
                [x + 10., w * s, z + 13.],
                0.85,
                EDGE,
            );
        }
    }
    m = m
        .cuboid([-38., -19., 28.], [8., 19., 69.], SLATE)
        .cuboid([-35., -20., 52.], [9., 20., 64.], LIGHT)
        .cuboid([-41., -24., 68.], [13., 24., 73.], EDGE)
        .cylinder([29., 0., 40.], 2, 2.7, 114., BARK)
        .capsule([29., -32., 109.], [29., 32., 109.], 2., COPPER)
        .capsule([29., 0., 149.], [60., 0., 49.], 0.92, EDGE)
        .capsule([29., 0., 150.], [-50., 20., 34.], 0.86, IRONWORK);
    for (x, y, z) in [(-28., 1., 141.), (-14., -11., 175.)] {
        m = m.capsule([x, y, 69.], [x - 8., y, z], 3.2, BARK);
        for i in 0..6 {
            for j in 0..6 {
                let [u, v] = circle(i * 5 + j, 6);
                let d = 23. - i as f32 * 3.6;
                let h = z - d * 1.94;
                let to = [x - 8. + u * d, y + v * d, h - d * 0.56];
                m = m.capsule([x - 7., y, h], to, 3., NEEDLE);
                if (i + j) % 3 != 0 {
                    m = m.capsule(
                        [x - 7., y, h + 2.],
                        [to[0], to[1], to[2] + 2.],
                        1.9,
                        plain(SNOW),
                    );
                }
            }
        }
    }
    for i in 0..8 {
        let x = 26. - i as f32 * 4.;
        let y = 4. * (i as f32 * 0.8).sin();
        m = m.cuboid(
            [x, y, 132.],
            [x + 4.5, y + 2., 148.],
            if i == 2 { EDGE } else { PAINT },
        );
    }
    for i in 0..5 {
        let x = -35. + i as f32 * 10.;
        m = m.cuboid([x, 19., 47.], [x + 2., 21., 66.], OAK);
    }
    m.ellipsoid([29., 0., 155.], [3.; 3], LIGHT)
        .cuboid([36., 11., 45.], [51., 19., 61.], IRONWORK)
        .cuboid([37., 12., 61.], [50., 18., 64.], SAP)
}
