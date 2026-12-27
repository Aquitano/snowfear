//! The six skylines. Large silhouettes, one luminous colour per industry and
//! smaller buildings that repeat its details along the approach. These are solid
//! models so the same stairs, gears and railings show up at eye level.

use std::f32::consts::TAU;

use super::{
    Land, Look,
    palette::*,
    raster::{Material, Model, Ramp, Texture, plain, textured},
};

const IRONWORK: Material = textured(IRON, Texture::Plates(12., 9.)).rusty(0.35);
const EDGE: Material = plain(IRON).rusty(0.25).snowed(0.52);
const PAINT: Material = textured(RED, Texture::Flaking(IRON)).rusty(0.2);
const FRAME: Material = textured(OCHRE, Texture::Flaking(IRON)).rusty(0.3);
const COPPER: Material = plain(BRASS).rusty(0.17);
const SANDSTONE: Material = textured(PANEL, Texture::Plates(16., 12.))
    .grimy(0.85)
    .snowed(0.85);
const SLATE: Material = textured(TEAL, Texture::Plates(9., 7.)).snowed(0.8);
const OAK: Material = textured(WOOD, Texture::Planks(2, 5.)).grimy(0.55);
const LIGHT: Material = textured(LAMPLIGHT, Texture::Glowing);
const HOT: Material = textured(EMBER, Texture::Glowing);
const JADE: Ramp = [0x16604d, 0x299774, 0x35d594, 0x98f6b6, 0xffffce];
const VIOLET: Ramp = [0x342268, 0x633cd4, 0x9c6ffa, 0xe7a6ff, 0xfce6ff];
const AZURE: Ramp = [0x112f72, 0x156299, 0x2ab9de, 0x87f4ff, 0xf3ffff];
const CRYSTAL: Material = textured(ICE, Texture::Flaking(RIME)).snowed(0.6);
const BONE: Material = textured(PAPER, Texture::Eaten(PALE, 0.16)).snowed(0.85);

pub fn ink(land: Land) -> Ramp {
    match land {
        Land::Woods => JADE,
        Land::Works => EMBER,
        Land::Waste => LEMON,
        Land::City => FLARE,
        Land::Ice => AZURE,
        Land::Institute => VIOLET,
    }
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for land in Land::ALL {
        let (large, small) = match land {
            Land::Works => (kiln(), crane()),
            Land::Woods => (shrine(), gate()),
            Land::Waste => (zeppelin(), vane()),
            Land::City => (clock(), viaduct()),
            Land::Ice => (skull(), crystals()),
            Land::Institute => (orrery(), lens()),
        };
        models.push((Look::Monument(land), large));
        models.push((Look::Outpost(land), small));
        models.push((Look::Activator(land), controls(land)));
    }
    models.extend([
        (Look::Bollard, bollard()),
        (Look::Battery, battery()),
        (Look::TramStop, tram_stop()),
        (Look::Handcar, handcar()),
        (Look::Airdrop, airdrop()),
        (Look::Strongbox(false), coffer(false)),
        (Look::Strongbox(true), coffer(true)),
    ]);
}

fn circle(n: usize, of: usize) -> [f32; 2] {
    let (s, c) = (TAU * n as f32 / of as f32).sin_cos();
    [c, s]
}

fn kiln() -> Model {
    let refractory = textured(BRICK, Texture::Bricks).grimy(0.7);
    let mut m = Model::new()
        .shadow([0., 0.], [52., 51.])
        .cuboid([-38., -38., 0.], [38., 38., 8.], SANDSTONE)
        .turned(
            [0., 0., 8.],
            &[
                [36., 36., 0.],
                [33., 33., 36.],
                [25., 25., 49.],
                [25., 25., 75.],
            ],
            refractory,
        )
        .cylinder([0., 0., 82.], 2, 28., 5., IRONWORK)
        .cylinder([0., 0., 87.], 2, 24., 2., HOT)
        .cylinder([0., 0., 89.], 2, 23., 1., LIGHT);
    // Two flues with steel ties and aircraft lights. The refractory glows
    // through the cracks between the iron hoops.
    for (x, y, h) in [(-27., -27., 183.), (14., -29., 140.)] {
        m = m
            .turned(
                [x, y, 4.],
                &[
                    [15., 15., 0.],
                    [13., 13., 62.],
                    [9., 9., h - 10.],
                    [10., 10., h],
                ],
                refractory,
            )
            .cylinder([x, y, h + 4.], 2, 8., 1., plain(COAL))
            .cylinder(
                [x + 7., y, h + 4.],
                2,
                1.8,
                3.,
                textured(FLARE, Texture::Glowing),
            );
        for n in 0..5 {
            let at = (h - 68.) * n as f32 / 4.;
            m = m.cylinder([x, y, 68. + at], 2, 14.8 - n as f32, 3., IRONWORK);
        }
        m = m.cylinder([x, y, h - 20.], 2, 10.4, 12., PAINT).cylinder(
            [x, y, h - 9.],
            2,
            10.5,
            6.,
            plain(PALE).grimy(0.4),
        );
    }
    for (z, r) in [(12., 37.), (37., 35.), (54., 31.), (74., 28.)] {
        m = m.cylinder([0., 0., z], 2, r, 4., IRONWORK).cylinder(
            [0., 0., z + 4.],
            2,
            r - 0.8,
            1.5,
            HOT,
        );
    }
    for n in 0..12 {
        let [x, y] = circle(n, 12);
        let at = |r: f32, z| [x * r, y * r, z];
        if n < 6 || n == 11 {
            m = m
                .capsule(at(37., 7.), at(35., 44.), 2.7, IRONWORK)
                .capsule(at(35., 44.), at(24., 59.), 2.6, IRONWORK)
                .capsule(at(24., 59.), at(26., 87.), 2.3, COPPER);
        }
        if n == 0 || n == 3 {
            m = m
                .cylinder(at(41., 8.), 2, 4.7, 66., PAINT)
                .capsule(at(41., 74.), at(25., 74.), 4.7, PAINT)
                .cylinder(at(41., 32.), 2, 5.6, 4., IRONWORK)
                .cylinder(at(41., 60.), 2, 5.6, 3., FRAME);
        }
    }
    // A pouring spout facing the viewer and the ladle beneath it.
    m.cuboid([18., 18., 20.], [36., 36., 38.], IRONWORK)
        .cuboid([25., 25., 23.], [37., 37., 34.], HOT)
        .cylinder([37., 37., 3.], 2, 10., 11., IRONWORK)
        .cylinder([37., 37., 14.], 2, 9., 1.5, HOT)
        .capsule([34., 34., 28.], [39., 39., 15.], 2.7, LIGHT)
}

fn crane() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [28., 25.])
        .cuboid([-21., -18., 0.], [21., 18., 6.], SANDSTONE)
        .cuboid([-22., -18., 72.], [22., 17., 79.], IRONWORK)
        .cuboid([-25., -9., 79.], [42., 8., 84.], FRAME)
        .cuboid([-19., -13., 84.], [5., 10., 91.], PAINT)
        .cuboid([-18., -12., 91.], [4., 9., 99.], plain(GLASS))
        .cuboid([-20., -14., 99.], [6., 11., 102.], EDGE)
        .capsule([1., -7., 101.], [41., -4., 84.], 1., EDGE)
        .capsule([1., 7., 101.], [41., 5., 84.], 1., EDGE)
        .cylinder([26., 0., 31.], 2, 12., 16., IRONWORK)
        .cylinder([26., 0., 47.], 2, 11., 1., HOT)
        .cylinder([26., 0., 38.], 2, 12.5, 3., FRAME);
    for s in [-1., 1.] {
        m = m.cylinder([26., s * 10., 44.], 2, 1.3, 36., EDGE);
        for y in [-12., 12.] {
            m = m
                .capsule([18. * s, y, 5.], [12. * s, y, 74.], 3., FRAME)
                .capsule([16. * s, y, 16.], [-12. * s, y, 67.], 1.3, IRONWORK);
        }
    }
    m
}

// A roof of overlapping eaves. Separate tiers leave dark bands between
// the undercroft, the bell and the lantern.
fn eaves(mut m: Model, radius: f32, at: f32) -> Model {
    for n in 0..5 {
        let r = radius * (1. - 0.145 * n as f32);
        let z = at + n as f32 * 4.;
        m = m.cuboid([-r, -r, z], [r, r, z + 5.], SLATE);
        if n == 0 {
            m = m.cuboid([-r - 1., -r - 1., z - 2.], [r + 1., r + 1., z], COPPER);
        }
    }
    for x in [-radius, radius] {
        for y in [-radius, radius] {
            m = m
                .capsule(
                    [x * 0.68, y * 0.68, at + 5.],
                    [x * 1.12, y * 1.12, at + 8.],
                    2.,
                    SLATE,
                )
                .ellipsoid([x, y, at - 6.], [2.5, 2.5, 4.], LIGHT);
        }
    }
    m
}

fn shrine() -> Model {
    let jade = textured(JADE, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [52., 52.])
        .cuboid([-42., -42., 0.], [42., 42., 5.], SANDSTONE)
        .cuboid([-37., -37., 5.], [37., 37., 9.], SANDSTONE)
        .cuboid([-34., -34., 9.], [34., 34., 13.], OAK)
        .cylinder([0., 0., 13.], 2, 17., 6., plain(STONE))
        .cylinder([0., 0., 19.], 2, 15., 1.5, jade)
        .ellipsoid([0., 0., 30.], [6., 6., 9.], COPPER)
        .turned(
            [0., 0., 31.],
            &[
                [23., 23., 0.],
                [23., 23., 4.],
                [17., 17., 12.],
                [15., 15., 32.],
                [9., 9., 39.],
                [4., 4., 43.],
            ],
            textured(BRASS, Texture::Flaking(TEAL)),
        )
        .cylinder([0., 0., 35.], 2, 23., 2., jade)
        .cylinder([0., 0., 54.], 2, 16.8, 2., jade)
        .cylinder([0., 0., 72.], 2, 5., 12., IRONWORK);
    for x in [-26., 26.] {
        for y in [-26., 26.] {
            m = m
                .cylinder([x, y, 12.], 2, 6., 8., plain(STONE))
                .cylinder([x, y, 20.], 2, 4.3, 59., PAINT)
                .cylinder([x, y, 21.], 2, 5., 5., COPPER)
                .cylinder([x, y, 66.], 2, 5., 4., COPPER)
                .cuboid([x - 6., y - 6., 71.], [x + 6., y + 6., 79.], OAK)
                .capsule([x, y, 52.], [x * 0.24, y, 79.], 2., OAK)
                .capsule([x, y, 52.], [x, y * 0.24, 79.], 2., OAK);
        }
    }
    m = eaves(m, 42., 80.);
    m = m
        .cuboid([-21., -21., 99.], [21., 21., 117.], OAK)
        .cuboid([-20., -22., 102.], [19., 22., 113.], jade)
        .cuboid([-22., -20., 102.], [22., 19., 113.], jade);
    for p in [-18., -9., 0., 9., 18.] {
        m = m
            .cuboid([p - 1., -23., 100.], [p + 1., 23., 116.], OAK)
            .cuboid([-23., p - 1., 100.], [23., p + 1., 116.], OAK);
    }
    m = eaves(m, 32., 117.);
    m = m.cuboid([-11., -11., 133.], [11., 11., 145.], PAINT);
    m = eaves(m, 21., 144.);
    m.cylinder([0., 0., 162.], 2, 2., 24., COPPER)
        .ellipsoid([0., 0., 174.], [5., 5., 6.], jade)
}

fn gate() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [26., 23.])
        .cuboid([-19., -8., 0.], [19., 8., 7.], SANDSTONE)
        .cuboid([-12., -8., 7.], [12., 8., 17.], OAK)
        .cuboid([-24., -4., 49.], [24., 4., 54.], OAK)
        .capsule([-20., 0., 44.], [0., 0., 34.], 1.3, COPPER)
        .capsule([20., 0., 44.], [0., 0., 34.], 1.3, COPPER)
        .ellipsoid(
            [0., 0., 29.],
            [7., 7., 9.],
            textured(JADE, Texture::Glowing),
        );
    for x in [-16., 16.] {
        m = m
            .cylinder([x, 0., 0.], 2, 4., 52., PAINT)
            .cylinder([x, 0., 1.], 2, 6., 10., plain(STONE))
            .cylinder([x, 0., 42.], 2, 4.6, 2., COPPER);
    }
    eaves(m, 24., 55.)
}

fn zeppelin() -> Model {
    let silk = textured(PAPER, Texture::Creased).grimy(0.33).snowed(0.48);
    let mut m = Model::new()
        .shadow([0., 0.], [68., 38.])
        .cuboid([-38., -35., 0.], [38., 35., 6.], SANDSTONE)
        .cuboid([-28., -16., 6.], [28., 16., 14.], IRONWORK)
        .cuboid([-30., -13., 41.], [32., 13., 50.], PAINT)
        .cuboid([-24., -11., 50.], [30., 11., 61.], LIGHT)
        .cuboid([-26., -13., 61.], [32., 13., 65.], SLATE)
        .ellipsoid([0., 0., 111.], [102., 37., 39.], silk)
        .ellipsoid([74., 0., 111.], [29., 24., 25.4], PAINT)
        .ellipsoid([96., 0., 111.], [9., 10., 10.], COPPER)
        .capsule([100., 0., 111.], [112., 0., 111.], 2., EDGE)
        .ellipsoid([112., 0., 111.], [2.5, 2.5, 2.5], LIGHT);
    // Fins, with an old polar service stripe on both planes.
    for j in 0..5 {
        let x = -112. + 10. * j as f32;
        let r = 43. - j as f32 * 4.5;
        let paint = if j == 1 { silk } else { PAINT };
        m = m
            .cuboid([x, -2., 111. - r], [x + 10., 2., 111. + r], paint)
            .cuboid([x, -r, 109.], [x + 10., r, 113.], paint);
    }
    for i in [-78., -57., -38., -19., 0., 19., 38., 57., 78.] {
        let radial = (1.0_f32 - (i / 102.) * (i / 102.)).sqrt();
        m = m.ellipsoid(
            [i, 0., 111.],
            [2., 37. * radial + 0.9, 39. * radial + 0.9],
            COPPER,
        );
    }
    for y in [-1., 1.] {
        m = m
            .ellipsoid([9., 37. * y, 111.], [20., 1.7, 10.], PAINT)
            .ellipsoid([9., 38.3 * y, 111.], [9., 1.4, 6.], silk)
            .ellipsoid([-31., 21. * y, 52.], [14., 6., 6.], IRONWORK)
            .capsule([-46., 21. * y, 37.], [-46., 21. * y, 67.], 1.6, OAK)
            .capsule([-42., 21. * y, 52.], [-48., 21. * y, 52.], 2.7, COPPER);
        for x in [-1., 1.] {
            m = m
                .cylinder([33. * x, 30. * y, 4.], 2, 5.5, 15., IRONWORK)
                .cylinder([33. * x, 30. * y, 16.], 2, 6., 4., FRAME)
                .capsule([33. * x, 30. * y, 15.], [70. * x, 22. * y, 99.], 1., EDGE)
                .capsule(
                    [22. * x, 11. * y, 64.],
                    [37. * x, 34. * y, 108.],
                    1.,
                    IRONWORK,
                );
        }
    }
    for x in (-24..=30).step_by(9) {
        let a = x as f32;
        m = m.cuboid([a - 1., -12., 50.], [a + 1., 12., 61.], IRONWORK);
    }
    m
}

fn vane() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [21., 22.])
        .cylinder([0., 0., 0.], 2, 19., 6., SANDSTONE)
        .cylinder([0., 0., 4.], 2, 7., 38., FRAME)
        .cylinder([0., 0., 42.], 2, 3., 59., PAINT)
        .cylinder([0., 0., 93.], 2, 4., 5., LIGHT)
        .capsule([-22., 0., 81.], [27., 0., 81.], 1.6, COPPER)
        .capsule([-21., 0., 81.], [-12., 0., 88.], 2., FRAME)
        .capsule([-21., 0., 81.], [-12., 0., 74.], 2., FRAME);
    for i in 0..5 {
        let x = 20. + 6. * i as f32;
        let r = 9. - i as f32;
        m = m.cylinder(
            [x, 0., 81. - 1.5 * i as f32],
            0,
            r,
            6.,
            if i % 2 == 0 { PAINT } else { plain(PALE) },
        );
    }
    for i in 0..4 {
        let [x, y] = circle(i, 4);
        m = m.capsule([18. * x, 18. * y, 3.], [2. * x, 2. * y, 44.], 2.2, IRONWORK);
    }
    m
}

fn clock() -> Model {
    let facade = textured(STONE, Texture::Panels(12., 17.)).grimy(0.7);
    let neon = textured(FLARE, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [55., 55.])
        .cuboid([-41., -41., 0.], [41., 41., 9.], SANDSTONE)
        .cuboid([-36., -36., 9.], [36., 36., 43.], IRONWORK)
        .cuboid([-32., -32., 42.], [32., 32., 146.], facade)
        .cuboid([-34., -34., 94.], [34., 34., 149.], SLATE)
        .cuboid([-39., -39., 149.], [39., 39., 155.], SANDSTONE)
        .cuboid([-30., -30., 155.], [30., 30., 164.], COPPER)
        .cuboid([-20., -20., 164.], [20., 20., 173.], IRONWORK)
        .turned(
            [0., 0., 173.],
            &[
                [18., 18., 0.],
                [13., 13., 10.],
                [4., 4., 16.],
                [1., 1., 34.],
            ],
            SLATE,
        )
        .ellipsoid([0., 0., 206.], [3., 3., 3.], neon);
    for (r, z) in [(43., 38.), (38., 87.), (37., 142.), (30., 161.)] {
        m = m.cuboid([-r, -r, z], [r, r, z + 5.], EDGE).cuboid(
            [-r - 1., -r - 1., z + 2.],
            [r + 1., r + 1., z + 3.5],
            neon,
        );
    }
    for p in [-29., -20., 20., 29.] {
        m = m
            .cuboid([p - 2., -36., 6.], [p + 2., 36., 88.], SANDSTONE)
            .cuboid([-36., p - 2., 6.], [36., p + 2., 88.], SANDSTONE);
    }
    // Readable from either street. Both hands have stopped at twelve past six.
    for axis in [0, 1] {
        let at = |depth, u, z| {
            if axis == 0 {
                [depth, u, z]
            } else {
                [u, depth, z]
            }
        };
        m = m
            .cuboid(at(-37., -13., 9.), at(37., 13., 32.), plain(GLASS))
            .cuboid(at(-38., -1., 9.), at(38., 1., 32.), COPPER)
            .cuboid(at(-38., -14., 29.), at(38., 14., 31.), LIGHT)
            .cylinder(at(32., 0., 117.), axis, 24., 5., IRONWORK)
            .cylinder(at(37., 0., 117.), axis, 22., 2., COPPER)
            .cylinder(at(39., 0., 117.), axis, 20., 1., LIGHT);
        for i in 0..12 {
            let [u, v] = circle(i, 12);
            m = m.capsule(
                at(40., 18. * u, 117. + 18. * v),
                at(40., 15. * u, 117. + 15. * v),
                1.,
                IRONWORK,
            );
        }
        let right = if axis == 0 { -1. } else { 1. };
        m = m
            .capsule(
                at(41., 0., 117.),
                at(41., 14. * right, 122.),
                1.35,
                IRONWORK,
            )
            .capsule(at(41., 0., 117.), at(41., -right, 108.), 1.7, IRONWORK)
            .cylinder(at(41., 0., 117.), axis, 2.8, 2., PAINT);
    }
    m
}

fn viaduct() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [32., 20.])
        .cuboid([-22., -18., 0.], [22., 18., 5.], SANDSTONE)
        .cuboid([-32., -18., 50.], [32., 18., 59.], IRONWORK)
        .cuboid(
            [-33., -19., 57.],
            [33., 19., 59.],
            textured(FLARE, Texture::Glowing),
        )
        .cuboid([-28., -12., 60.], [28., 12., 66.], PAINT)
        .cuboid([-27., -11., 66.], [27., 11., 79.], LIGHT)
        .cuboid([-29., -13., 78.], [29., 13., 83.], SLATE);
    for x in [-17., 17.] {
        m = m
            .cuboid([x - 4., -9., 5.], [x + 4., 9., 51.], SANDSTONE)
            .capsule([x, 0., 29.], [0., 0., 49.], 5., SANDSTONE);
    }
    for i in -3..=3 {
        let x = i as f32 * 8.;
        m = m.cuboid([x - 1., -12., 66.], [x + 1., 12., 79.], IRONWORK);
    }
    m
}

// A fossilised head protrudes from the ice. Its eye sockets, jaws and ribs
// are separate so they still form a silhouette from behind.
fn skull() -> Model {
    let light = textured(AZURE, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [48., 51.])
        .ellipsoid([0., 0., 1.], [48., 42., 12.], CRYSTAL)
        .ellipsoid([0., 0., 38.], [31., 31., 35.], plain(GLASS))
        .ellipsoid([0., 0., 58.], [36., 35., 32.], BONE)
        .ellipsoid([17., 17., 47.], [28., 28., 14.], BONE)
        .ellipsoid([23., 23., 18.], [26., 26., 7.], BONE)
        .ellipsoid([4., 4., 14.], [41., 42., 5.], CRYSTAL);
    for (x, y, h, r) in [
        (-32., -11., 118., 16.),
        (-3., -37., 139., 17.),
        (-23., -31., 165., 22.),
        (29., -27., 84., 14.),
        (-26., 31., 77., 15.),
    ] {
        m = m
            .turned(
                [x, y, 4.],
                &[
                    [r, r, 0.],
                    [0.8 * r, 0.85 * r, h * 0.65],
                    [0.55 * r, 0.4 * r, h * 0.89],
                    [1., 1., h],
                ],
                CRYSTAL,
            )
            .capsule(
                [x + r * 0.45, y + r * 0.74, 30.],
                [x, y, h - 12.],
                1.3,
                light,
            );
    }
    for s in [-1., 1.] {
        let at = |d: f32, w: f32, h| [d + s * w, d - s * w, h];
        m = m
            .ellipsoid(at(18., 17., 62.), [10., 10., 11.], plain(COAL))
            .ellipsoid(at(22., 20., 61.), [4., 4., 5.], light)
            .capsule(at(15., 23., 71.), at(23., 6., 69.), 5., BONE)
            .capsule(at(23., 17., 41.), at(31., 23., 16.), 6., BONE)
            .capsule(at(31., 23., 16.), at(37., 27., 21.), 4., BONE)
            .capsule(at(37., 27., 21.), at(36., 30., 41.), 2.5, BONE)
            .ellipsoid(at(34., 4., 48.), [4., 4., 5.], plain(COAL));
        // The horns curl inward around a cleft in the glacier.
        for n in 0..10 {
            let from = |u: f32| at(0.5 - u * 0.75, 22. + 19. * (u * 0.37).sin(), 72. + 7.0 * u);
            let u = n as f32;
            m = m.capsule(from(u), from(u + 1.), 8. - 0.68 * u, BONE);
        }
        for i in 0..4 {
            let w = 2. + 4. * i as f32;
            let d = 35. - 0.035 * w * w;
            m = m.capsule(
                at(d, w, 39.),
                at(d - 1.5, w, 29. + (i % 2) as f32 * 3.),
                2.3,
                BONE,
            );
        }
    }
    m
}

fn crystals() -> Model {
    let mut m =
        Model::new()
            .shadow([0., 0.], [28., 27.])
            .ellipsoid([0., 0., 0.5], [26., 24., 6.], CRYSTAL);
    for (x, y, r, h) in [
        (-7., -4., 12., 94.),
        (8., -13., 9., 58.),
        (-10., 10., 9., 44.),
        (8., 7., 10., 34.),
    ] {
        m = m
            .turned(
                [x, y, 2.],
                &[[r, r, 0.], [r * 0.75, r, h * 0.67], [0.1, 0.1, h]],
                CRYSTAL,
            )
            .capsule(
                [x + r * 0.6, y + r * 0.78, 8.],
                [x, y, h - 4.],
                1.2,
                textured(AZURE, Texture::Glowing),
            );
    }
    m
}

fn orrery() -> Model {
    let sun = textured(VIOLET, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [56., 52.])
        .cylinder([0., 0., 0.], 2, 44., 8., SANDSTONE)
        .cylinder([0., 0., 8.], 2, 37., 4., IRONWORK)
        .cylinder([0., 0., 12.], 2, 35., 3., sun)
        .cylinder([0., 0., 15.], 2, 33., 7., SLATE)
        .turned(
            [0., 0., 22.],
            &[
                [30., 30., 0.],
                [16., 16., 12.],
                [9., 9., 23.],
                [14., 14., 28.],
            ],
            COPPER,
        )
        .cylinder([0., 0., 48.], 2, 18., 3., IRONWORK)
        .cylinder([0., 0., 51.], 2, 14., 2., sun)
        .cylinder([0., 0., 51.], 2, 2., 123., COPPER)
        .ellipsoid([0., 0., 100.], [22., 22., 22.], sun)
        .ellipsoid([0., 0., 172.], [5., 5., 5.], LIGHT);
    // Inclined meridian, equator and ecliptic. Orbs are located exactly on
    // their tracks, even when the observatory is seen from below.
    for (ring, r, tilt, turn) in [
        (0, 61., 1.39_f32, 2.24_f32),
        (1, 54., 0.26, -0.6),
        (2, 43., -0.98, 0.47),
    ] {
        let (st, ct) = tilt.sin_cos();
        let (sa, ca) = turn.sin_cos();
        let at = |i| {
            let [u, v] = circle(i, 32);
            [
                (ca * u - sa * v * ct) * r,
                (sa * u + ca * v * ct) * r,
                100. + v * st * r,
            ]
        };
        for i in 0..32 {
            let metal = if i % 8 == 0 {
                LIGHT
            } else if ring == 2 {
                SLATE
            } else {
                COPPER
            };
            m = m.capsule(at(i), at(i + 1), if ring == 0 { 2.8 } else { 1.8 }, metal);
        }
        m = m
            .ellipsoid(at(5 + 11 * ring), [6., 6., 6.], SLATE)
            .ellipsoid(at(21 + 11 * ring), [4., 4., 4.], sun);
    }
    for i in 0..8 {
        let [x, y] = circle(i, 8);
        m = m
            .cylinder([36. * x, 36. * y, 8.], 2, 3.8, 14., COPPER)
            .cylinder([36. * x, 36. * y, 22.], 2, 3., 4., sun);
    }
    m
}

fn lens() -> Model {
    let violet = textured(VIOLET, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [24., 24.])
        .cylinder([0., 0., 0.], 2, 19., 6., SANDSTONE)
        .cylinder([0., 0., 6.], 2, 13., 8., SLATE)
        .cylinder([0., 0., 14.], 2, 10., 3., violet)
        .cylinder([0., 0., 17.], 2, 7., 17., IRONWORK)
        .ellipsoid([0., 0., 58.], [10., 10., 10.], violet);
    for i in 0..20 {
        let at = |i| {
            let [u, v] = circle(i, 20);
            [u * 21., -u * 21., 58. + 30. * v]
        };
        m = m.capsule(
            at(i),
            at(i + 1),
            3.7,
            if i % 5 == 0 { SLATE } else { COPPER },
        );
    }
    m
}

fn bollard() -> Model {
    Model::new()
        .shadow([0., 0.], [10., 10.])
        .cuboid([-8., -8., 0.], [8., 8., 4.], IRONWORK)
        .cuboid([-7., -7., 4.], [7., 7., 23.], SANDSTONE)
        .cuboid([-7.6, -7.6, 13.], [7.6, 7.6, 19.], FRAME)
        .cuboid([-7.8, -7.8, 15.], [7.8, 7.8, 17.], IRONWORK)
        .cuboid([-6., -6., 23.], [6., 6., 26.], EDGE)
}

fn battery() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [10., 9.])
        .cuboid([-7., -7., 0.], [7., 7., 3.], IRONWORK)
        .cuboid([-7., -7., 13.], [7., 7., 16.], PAINT)
        .cuboid([-4., -4., 16.], [4., 4., 18.], FRAME);
    for x in [-3.6, 3.6] {
        for y in [-3.6, 3.6] {
            m = m
                .cylinder([x, y, 3.], 2, 3.2, 10., HOT)
                .cylinder([x, y, 7.], 2, 3.4, 2., COPPER);
        }
    }
    m
}

fn coffer(open: bool) -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [13., 11.])
        .cuboid([-10., -7., 0.], [10., 7., 12.], SLATE)
        .cuboid([-8., -5., 12.], [8., 5., 13.], plain(COAL))
        .cuboid([-11., -8., 1.], [11., 8., 3.], COPPER)
        .cuboid([-11., -8., 9.], [11., 8., 11.], COPPER);
    if open {
        m = m.cuboid([-11., -10., 10.], [11., -6., 24.], FRAME);
    } else {
        m = m
            .cuboid([-11., -8., 12.], [11., 8., 17.], FRAME)
            .cuboid([-2., -9., 5.], [2., 9., 15.], LIGHT)
            .cuboid([-3., -3., 17.], [3., 3., 19.], LIGHT);
    }
    m
}

fn tram_stop() -> Model {
    Model::new()
        .shadow([0., 0.], [10., 9.])
        .cuboid([-7., -7., 0.], [7., 7., 6.], SANDSTONE)
        .cylinder([0., 0., 6.], 2, 2., 39., IRONWORK)
        .cuboid([-6., -5., 14.], [6., 5., 24.], PAINT)
        .cuboid([-7., -6., 21.], [7., 6., 24.], LIGHT)
        .cylinder([0., -3., 44.], 1, 10., 6., PAINT)
        .cylinder([0., -3.5, 44.], 1, 8., 7., LIGHT)
        .cuboid([-5., -4., 45.], [5., 4., 47.], IRONWORK)
        .cuboid([-1., -4., 38.], [1., 4., 46.], IRONWORK)
}

fn controls(land: Land) -> Model {
    let light = textured(ink(land), Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [10., 10.])
        .cuboid([-8., -8., 0.], [8., 8., 4.], IRONWORK)
        .cuboid([-6., -6., 4.], [6., 6., 16.], SLATE)
        .cuboid([-7., -7., 12.], [7., 7., 14.], light)
        .cuboid([-8., -8., 16.], [8., 8., 20.], COPPER);
    m = match land {
        Land::Works => m
            .cylinder([0., 0., 20.], 2, 2., 8., EDGE)
            .cylinder([0., 0., 26.], 2, 8., 3., PAINT)
            .cylinder([0., 0., 29.], 2, 3., 2., light),
        Land::Woods => m
            .capsule([-6., -6., 19.], [-6., -6., 39.], 1.8, OAK)
            .capsule([-6., -6., 39.], [4., 4., 39.], 1.8, OAK)
            .turned(
                [1., 1., 25.],
                &[[6., 6., 0.], [4., 4., 4.], [3., 3., 10.], [1., 1., 13.]],
                COPPER,
            )
            .ellipsoid([1., 1., 24.], [2., 2., 3.], light),
        Land::Waste => m
            .cylinder([0., 0., 20.], 2, 5., 9., FRAME)
            .cylinder([0., 0., 29.], 2, 4., 7., light)
            .cylinder([0., 0., 36.], 2, 5., 2., IRONWORK),
        Land::City => m
            .capsule([0., 0., 20.], [-5., 0., 35.], 1.4, IRONWORK)
            .capsule([-5., -4., 35.], [-5., 4., 35.], 2.2, light),
        Land::Ice => m.cylinder([0., 0., 19.], 2, 4., 10., IRONWORK).capsule(
            [-7., 0., 30.],
            [7., 0., 30.],
            2.,
            light,
        ),
        Land::Institute => m.cylinder([0., 0., 20.], 2, 5., 3., IRONWORK).ellipsoid(
            [0., 0., 29.],
            [5., 5., 5.],
            light,
        ),
    };
    m
}

fn handcar() -> Model {
    let mut m = Model::new()
        .shadow([0., 0.], [15., 10.])
        .cuboid([-14., -10., 2.], [14., 10., 5.], PAINT)
        .cuboid([-14., -10., 5.], [14., 10., 7.], FRAME)
        .cuboid([-14., -10., 4.], [14., 10., 5.], LIGHT);
    for x in [-10., 10.] {
        m = m
            .cylinder([x, -10., 3.], 1, 3., 20., EDGE)
            .cylinder([x, -9., 6.], 2, 1.3, 17., IRONWORK)
            .capsule([x, -9., 22.], [x, 4., 22.], 1.3, COPPER);
    }
    m
}

fn airdrop() -> Model {
    let mut m = Model::new()
        .cuboid([-7., -7., 0.], [7., 7., 12.], OAK)
        .cuboid([-7.5, -7.5, 8.], [7.5, 7.5, 10.], FRAME)
        .cuboid([-2., -7.5, 0.], [2., 7.5, 13.], LIGHT);
    for i in 0..8 {
        let [x, y] = circle(i, 8);
        let silk = if i % 2 == 0 {
            PAINT
        } else {
            textured(PAPER, Texture::Creased)
        };
        m = m
            .ellipsoid([x * 12., y * 12., 51.], [11., 11., 7.], silk)
            .capsule([x * 21., y * 21., 50.], [x * 6., y * 6., 10.], 0.7, COPPER);
    }
    m.ellipsoid([0., 0., 55.], [16., 16., 7.], PAINT)
}
