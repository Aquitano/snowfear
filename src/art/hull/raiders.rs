//! Across the second track. The same scarlet boiler and split stripes
//! flash past the windows in the opening and return during a chase.
//! Passenger insignia are reserved for the player's four carriages.

use super::*;

const HIDE: Material = textured(
    [0x090d13, 0x151722, 0x302730, 0x4c4347, 0x71646b],
    Texture::Plates(27., 13.),
)
.grimy(0.7)
.snowed(0.23);
const ENAMEL: Material = textured(
    [0x251019, 0x561524, 0x982a2c, 0xc74e3a, 0xe68c58],
    Texture::Flaking(HULL),
)
.grimy(0.65)
.snowed(0.16);
const BAND: Material = plain(PALE).grimy(0.54).snowed(0.16);
const AXLE: Material = plain(IRON).rusty(0.56);
const BLACK: Material = plain(COAL);
const HEAT: Material = textured(
    [0x7d0818, 0xe51e26, 0xff4630, 0xff8942, 0xffd69a],
    Texture::Glowing,
);
const BEAM: Material = textured(
    [0xe23828, 0xff642a, 0xff9d47, 0xffcf82, 0xfff4dd],
    Texture::Glowing,
);
const PIPE: Material = plain(RUST).grimy(0.4);

/// One long wedge with the headlight tucked behind its leading plate.
/// The red lantern on the running board is at (3.9, -11.25, 39).
pub(in crate::art) fn engine() -> Model {
    let sloping = cut([0., -0.65, 1.], [0., -227., 48.]);
    let sides = [
        cut([1., -0.43, 0.], [68., -177., 0.]),
        cut([-1., -0.43, 0.], [-4., -177., 0.]),
        cut([1., 0., 1.], [68., 0., 54.]),
        cut([-1., 0., 1.], [-4., 0., 54.]),
        sloping,
    ];
    let mut m = Model::new()
        .cuboid([-3., -202., 10.], [58., -10., 32.], HIDE)
        .carved([-4., -233., 5.], [68., -159., 76.], &sides, HIDE)
        .carved([-5., -235., 13.], [69., -159., 19.], &sides, ENAMEL)
        .cuboid([-7., -170., 26.], [71., -12., 31.], AXLE)
        .cuboid([61., -169., 28.], [72., -13., 31.5], ENAMEL);
    for x in [-1., 65.] {
        let side = if x < 0. { -1. } else { 1. };
        // Sliding braces of the plough. The pale teeth face the track.
        for j in 0..5 {
            let d = j as f32;
            let x = x - side * 5. * d;
            let y = -185. - 11. * d;
            m = m
                .capsule([x, y - 8., 6.], [x + 5. * side, y + 6., 27.], 3., BAND)
                .capsule([x, y - 9., 5.], [x, y - 7., 11.], 3.2, AXLE);
        }
        m = m
            .capsule([x, -179., 41.], [x - side * 21., -226., 41.], 3.7, ENAMEL)
            .capsule([x, -177., 43.], [x - side * 19., -221., 43.], 1.45, BEAM);
    }
    m = m
        .cuboid([62., -190., 32.], [69., -170., 49.], HIDE)
        .cuboid([69., -187., 35.], [70., -172., 44.], HEAT)
        .cylinder([32., -199., 62.], 1, 13., 27., AXLE)
        .cylinder([32., -204., 62.], 1, 11., 6., ENAMEL)
        .cylinder([32., -205., 62.], 1, 8., 1., BEAM);

    // Riveted pressure drum. Twin runs of piping split around the cab.
    m = m.cylinder([32., -176., 56.], 1, 28., 102., HIDE);
    for y in [-174., -144., -114., -83.] {
        m = m.cylinder([32., y, 56.], 1, 30., 4., ENAMEL).cylinder(
            [32., y + 4., 56.],
            1,
            29.,
            1.5,
            BAND,
        );
    }
    for z in [38., 45.] {
        m = m.cylinder([64., -165., z], 1, 2.25, 112., PIPE);
        for y in [-148., -97., -61.] {
            m = m.cylinder([64., y, z], 1, 3.2, 4., AXLE);
        }
    }
    // A row of cooling slits shows through the teeth of the heat shield.
    m = m.cuboid([55., -166., 50.], [63., -88., 67.], AXLE).cuboid(
        [63., -164., 53.],
        [64., -91., 64.],
        HEAT,
    );
    for j in 0..12 {
        let y = -165. + j as f32 * 6.4;
        m = m.capsule([64., y, 52.], [64., y + 4., 66.], 1.8, HIDE);
    }
    for (y, h) in [(-152., 117.), (-123., 106.)] {
        m = m
            .cuboid([17., y - 11., 77.], [47., y + 11., 89.], AXLE)
            .cuboid([20., y - 7., 89.], [44., y + 7., h], HIDE)
            .cuboid([19., y - 8., h - 8.], [45., y + 8., h - 4.], ENAMEL)
            .cuboid([22., y - 6., h], [42., y + 6., h + 0.6], BLACK);
        for x in [24., 29., 34., 39.] {
            m = m.cuboid([x, y - 6., h + 0.6], [x + 2., y + 6., h + 1.], HEAT);
        }
    }
    cab(wheels(m))
}

const AXLES: [f32; 4] = [-129., -98., -67., -36.];
const RADIUS: f32 = 14.;
const HUB: f32 = RADIUS + RAIL_HEIGHT;
pub const FRAMES: u8 = 16;

fn wheels(mut m: Model) -> Model {
    m = bogie(m, -174., RAIL, 8.)
        .cylinder([57., -14., 10.], 0, 7., 9., AXLE)
        .cylinder([66., -14., 10.], 0, 4., 1., ENAMEL)
        .cuboid([65., -202., 11.], [73., -164., 23.], HIDE)
        .cuboid([73., -198., 14.], [74., -168., 20.], ENAMEL);
    for y in AXLES {
        m = m
            .cylinder([53., y, HUB], 0, RADIUS, 14., AXLE)
            .cylinder([67., y, HUB], 0, 12., 1., ENAMEL)
            .cylinder([68., y, HUB], 0, 9., 1.4, BLACK);
    }
    m
}

/// The train runs towards -y. A point at the bottom of the rim has to
/// travel towards +y as quickly as the track itself.
pub fn phase(distance: f32) -> u8 {
    let turns = distance * 16. / (std::f32::consts::TAU * RADIUS);
    ((turns.rem_euclid(1.) * f32::from(FRAMES)).round() as u8) % FRAMES
}

/// All four crankpins have the same throw. The crosshead is constrained
/// to the horizontal and connects to the second axle with a fixed rod.
pub(in crate::art) fn running_gear(frame: u8) -> Model {
    use std::f32::consts::TAU;
    let angle = f32::from(frame) * TAU / f32::from(FRAMES);
    let (sin, cos) = angle.sin_cos();
    let (dy, dz) = (cos * 7., sin * 7.);
    let mut m = Model::body();
    for y in AXLES {
        for j in 0..4 {
            let (s, c) = (angle + j as f32 * TAU / 8.).sin_cos();
            m = m.capsule(
                [69.5, y - 10. * c, HUB - 10. * s],
                [69.5, y + 10. * c, HUB + 10. * s],
                1.22,
                ENAMEL,
            );
        }
        m = m
            .cylinder([69., y, HUB], 0, 3.8, 2., BAND)
            .cylinder([71., y, HUB], 0, 2.4, 1., AXLE)
            .cylinder([70., y + dy, HUB + dz], 0, 3.24, 5., BAND)
            .cylinder([75., y + dy, HUB + dz], 0, 1.56, 1., ENAMEL);
    }
    let y = AXLES[1] + dy;
    let slider = y - (55. * 55. - dz * dz).sqrt();
    m.capsule(
        [72., AXLES[0] + dy, HUB + dz],
        [72., AXLES[3] + dy, HUB + dz],
        1.65,
        AXLE,
    )
    .cylinder([72., -170., HUB], 1, 2.15, slider + 170., BAND)
    .cuboid(
        [69., slider - 4., HUB - 4.],
        [75., slider + 4., HUB + 4.],
        AXLE,
    )
    .capsule([74., slider, HUB], [74., y, HUB + dz], 1.72, PIPE)
    .cylinder([75., slider, HUB], 0, 2.4, 1.5, BAND)
}

fn cab(mut m: Model) -> Model {
    let brow = cut([0., -1., 0.82], [0., -87., 72.]);
    m = m
        .carved([-4., -88., 31.], [68., -11., 93.], &[brow], HIDE)
        .carved([-6., -83., 90.], [70., -10., 96.], &[brow], ENAMEL)
        .cuboid([-6., -68., 96.], [70., -9., 100.], HIDE)
        .cuboid([4., -62., 100.], [60., -12., 104.], LOUVRES)
        .cuboid([68., -84., 57.], [69., -11., 63.], ENAMEL)
        .cuboid([68., -75., 65.], [69., -16., 86.], BLACK)
        .cuboid([20., -11., 10.], [44., 1., 18.], AXLE);
    for j in 0..4 {
        let y = -72. + 14. * j as f32;
        m = m
            .cuboid([69., y, 69.], [70., y + 11., 81.], BEAM)
            .cuboid([70., y, 77.], [71., y + 11., 79.], AXLE)
            .cuboid(
                [10. + j as f32 * 12., -11., 64.],
                [18. + j as f32 * 12., -10., 81.],
                HEAT,
            );
    }
    for y in [-75., -62., -49.] {
        m = m.capsule([69., y, 35.], [69., y + 11., 55.], 2.54, BAND);
    }
    m = m
        .cuboid([68., -31., 32.], [69., -14., 55.], ENAMEL)
        .cuboid([15., -11., 18.], [49., -10., 58.], AXLE)
        .cuboid([18., -10., 19.], [46., -9., 55.], LOUVRES);
    for x in [9., 55.] {
        m = m
            .cuboid([x - 3., -11., 43.], [x + 3., -9., 50.], HEAT)
            .cylinder([x, -39., 104.], 2, 5.5, 4., AXLE);
    }
    for x in [21., 43.] {
        m = m.cylinder([x, -54., 104.], 1, 5., 34., ENAMEL);
    }
    m
}

/// The three freight silhouettes repeat on the long train that passes
/// during the opening. The lamps map to the corridor behind the louvres.
pub(in crate::art) fn freight(load: u8) -> Model {
    let mut m = undercarriage()
        .cuboid([-3., -1., 9.], [68., CAR + 1., 28.], HIDE)
        .carved(
            [FAR, 0., 28.],
            [NEAR, CAR, 73.],
            &[NEAR_CHAMFER, FAR_CHAMFER],
            HIDE,
        )
        .cuboid([NEAR, 0., 23.], [70., CAR, 28.], ENAMEL)
        .cuboid([NEAR, 0., 58.], [70., CAR, 61.], ENAMEL)
        .cuboid([8., -2., 73.], [56., CAR + 2., 77.], AXLE);
    // Red viewing slits run through the side of every hold.
    for i in 0..6 {
        let at = i as f32 * 24.;
        m = m
            .cuboid([68., at, 27.], [71., at + 3., 63.], AXLE)
            .cuboid([69., at + 5., 34.], [70., at + 22., 56.], LOUVRES)
            .cuboid([70., at + 6., 42.], [71., at + 21., 49.], HEAT)
            .cuboid([71., at + 6., 45.], [71.5, at + 21., 46.5], BLACK);
    }
    for y in [12., 118.] {
        m = m.cuboid([63., y, 15.], [71., y + 14., 21.], AXLE).cuboid(
            [71., y + 2., 17.],
            [72., y + 12., 20.],
            BEAM,
        );
    }
    for i in 0..=load {
        let x = 20. + i as f32 * 10.;
        m = m.capsule([x, CAR + 1., 34.], [x + 10., CAR + 1., 55.], 3., BAND);
    }
    m = match load {
        // Insulated pressure tanks bound to cradles.
        0 => {
            for x in [20., 44.] {
                m = m.capsule([x, 21., 87.], [x, 126., 87.], 11.7, ENAMEL);
                for y in [24., 72., 116.] {
                    m = m.cylinder([x, y, 87.], 1, 12.4, 6., AXLE).cylinder(
                        [x, y + 2., 87.],
                        1,
                        12.7,
                        2.,
                        BAND,
                    );
                }
            }
            m
        }
        // Ribbed skylights above the cages.
        1 => {
            for y in [8., 52., 96.] {
                m = m.cuboid([10., y, 77.], [54., y + 38., 84.], HIDE).cuboid(
                    [13., y + 3., 84.],
                    [51., y + 35., 85.],
                    HEAT,
                );
                for j in 0..6 {
                    let at = y + 3. + j as f32 * 6.;
                    m = m.cuboid([10., at, 84.], [54., at + 2., 87.], AXLE);
                }
                m = m.cuboid([29., y, 84.], [34., y + 38., 88.], HIDE);
            }
            m
        }
        // A recovery boom folded down between two cable drums.
        _ => {
            for y in [16., 126.] {
                m = m.cylinder([11., y, 89.], 0, 12., 42., LOUVRES);
                for x in [10., 49.] {
                    m = m.cylinder([x, y, 89.], 0, 13., 4., ENAMEL);
                }
            }
            for x in [17., 47.] {
                m = m
                    .cuboid([x - 3., 31., 77.], [x + 3., 111., 85.], ENAMEL)
                    .cuboid([x - 3., 31., 94.], [x + 3., 111., 100.], ENAMEL);
                for j in 0..5 {
                    let y = 31. + 16. * j as f32;
                    let (a, b) = if j % 2 == 0 { (83., 96.) } else { (96., 83.) };
                    m = m.capsule([x, y, a], [x, y + 16., b], 2.2, BAND);
                }
            }
            m
        }
    };
    on_bogies(m, WHEELS)
}

/// Keep the gangway and the whole length of the jumping edge clear.
/// The metal fittings on the passenger's side lie outside the deck or
/// share the cage's cell. The bars move with the captive in its model.
pub(in crate::art) fn deck(mut m: Model, car: u8) -> Model {
    m = m
        .cuboid([0., 0., FLOOR], [4., CAR, FLOOR + 0.35], ENAMEL)
        .cuboid([5., 0., FLOOR], [6., CAR, FLOOR + 0.3], BAND)
        .cuboid([62., 0., FLOOR], [66., CAR, FLOOR + 1.], ENAMEL);
    for y in [7., 101.] {
        // Non-slip landing strips, no raised bars on the jumping side.
        for j in 0..4 {
            let at = y + j as f32 * 8.;
            m = m.cuboid([0., at, FLOOR + 0.35], [4., at + 3., FLOOR + 0.6], BAND);
        }
    }
    for y in [30., 70., 110.] {
        m = m
            .cuboid([67., y - 7., 7.], [68., y + 7., 15.], AXLE)
            .cuboid([68., y - 5., 9.], [69., y + 5., 12.], HEAT);
    }
    // A cradle around the chest and the foot of the cage.
    for y in [32., 80.] {
        m = m
            .cuboid([47., y - 1., FLOOR], [65., y + 17., FLOOR + 1.], AXLE)
            .cuboid([48., y, FLOOR + 1.], [64., y + 16., FLOOR + 1.4], BLACK);
    }
    for i in 0..=car {
        let y = 57. + i as f32 * 6.;
        m = m.cuboid([46., y, FLOOR], [60., y + 3., FLOOR + 0.5], BAND);
    }
    match car {
        0 => {
            for y in [6., 54.] {
                m = m.cylinder([70., y, 16.], 1, 4.7, 20., ENAMEL);
                for d in [1., 15.] {
                    m = m.cylinder([70., y + d, 16.], 1, 5.4, 3., BAND);
                }
            }
        }
        1 => {
            for y in [1., 48., 93.] {
                m = m
                    .cuboid([64., y, 16.], [68., y + 32., 23.], LOUVRES)
                    .cuboid([64., y, 23.], [68., y + 32., 24.], ENAMEL);
            }
        }
        _ => {
            for y in [12., 63., 134.] {
                m = m.cylinder([64., y, 17.], 0, 8.5, 11., LOUVRES);
                for x in [64., 74.] {
                    m = m.cylinder([x, y, 17.], 0, 9., 2., ENAMEL);
                }
            }
        }
    }
    m
}

#[test]
fn the_rod_runs_one_cycle_in_one_wheel_circumference() {
    let around = std::f32::consts::TAU * RADIUS / 16.;
    let mut poses = std::collections::HashSet::new();
    for frame in 0..FRAMES {
        let at = around * f32::from(frame) / f32::from(FRAMES);
        assert_eq!(phase(at), frame);
        assert_eq!(phase(at + around), frame);
        assert_eq!(phase(at - around), frame);
        assert!(poses.insert(running_gear(frame).draw().0.data.unwrap()));
    }
}
