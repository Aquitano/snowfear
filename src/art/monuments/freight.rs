//! A freight road has a rail over its centreline, a receiving post on the
//! platform side and two piers carrying the office at the far end. Everything
//! above the opening starts at 54 pixels, clear of the tallest player poses.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Part {
    Pole,
    Pier,
    Desk,
    Office(Stop),
    Track(bool),
    Cargo(Land),
    Landing(bool),
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    let mut add = |part, model| models.push((Look::Freight(part), model));
    add(Part::Pole, pole());
    add(Part::Pier, pier(false));
    add(Part::Desk, pier(true));
    for collar in [true, false] {
        add(Part::Track(collar), track(collar));
    }
    for lit in [false, true] {
        add(Part::Landing(lit), landing(lit));
    }
    for land in Land::ALL {
        add(Part::Cargo(land), cargo(land));
    }
    for stop in Stop::ALL {
        if let Some(sign) = legend(stop) {
            add(Part::Office(stop), office(stop, sign));
        }
    }
}

const CAP: Material = textured(SNOW, Texture::Snow);
const BLACK: Material = plain(COAL);
const ENAMEL: Material = textured(HULL, Texture::Flaking(IRON)).rusty(0.35);
const GLASS_LIGHT: Material = textured(COLD_LIGHT, Texture::Glowing);
const BRICKWORK: Material = textured(BRICK, Texture::Plates(9., 5.)).grimy(0.52);

fn legend(stop: Stop) -> Option<&'static str> {
    use Stop::*;
    Some(match stop {
        Halt => "KILN",
        ColdStore => "THAW",
        Yard => "STEEL",
        Signals => "SWITCH",
        Pit => "PIT",
        Village => "SAP",
        Glasshouse => "GRAFT",
        Timber => "MILL",
        Lake => "FERRY",
        Camp => "AIRLIFT",
        Post => "MAST",
        Express => "MAIL",
        Parking => "METRO",
        Boulevard => "LUX",
        TowerBlock => "MARKET",
        IceShelf => "IVORY",
        Caravan => "WHALE",
        DrillCamp => "DRILL",
        Laboratory => "SUN",
        Array => "LENS",
        Ward => "SLEEP",
        _ => return None,
    })
}

fn pier(load: bool) -> Model {
    let mut m = Model::new()
        .cuboid([-8., -8., 0.], [8., 8., 7.], SANDSTONE)
        .cuboid([-6., -6., 6.], [6., 5., 56.], ENAMEL)
        .cuboid([-8., -7., 44.], [8., 7., 50.], IRONWORK)
        .cuboid([-7., -7., 52.], [7., 7., 56.], FRAME);
    for side in [-6., 4.] {
        m = m.cuboid([side, 4., 7.], [side + 2., 6., 48.], EDGE);
    }
    if load {
        // The small brass box and red handle are the part you hold.
        m = m
            .cuboid([-9., -3., 6.], [9., 8., 24.], FRAME)
            .cuboid([-8., -3., 21.], [8., 9., 30.], IRONWORK)
            .cuboid([-6., 9., 23.], [4., 10., 28.], BLACK)
            .cuboid([-5., 10., 24.], [2., 11., 27.], GLASS_LIGHT)
            .cuboid([-8., 1., 30.], [8., 10., 32.], CAP)
            .cuboid([-5., 8., 7.], [5., 10., 17.], ENAMEL)
            .cylinder([7., 3., 15.], 0, 3.8, 3., BLACK)
            .capsule([10., 4., 14.], [10., 10., 24.], 1.15, COPPER)
            .capsule([10., 9., 24.], [10., 13., 26.], 2.2, PAINT)
            .cuboid([-5., 6., 37.], [5., 8., 42.], LIGHT);
        for z in [10., 13.] {
            m = m.cuboid([-4., 10., z], [4., 11., z + 1.], BLACK);
        }
    } else {
        for z in [9., 15., 21., 27., 33., 39.] {
            m = m.cuboid([-5., 5., z], [5., 7., z + 2.], IRONWORK);
        }
        m = m.cuboid([-4., -8., 8.], [4., -5., 44.], PAINT);
    }
    m.outlined()
}

/// The crossarm reaches one tile over the road. The wheels pass below it.
fn pole() -> Model {
    crossarm(
        Model::new()
            .cuboid([-3., -3., 0.], [3., 3., 12.], IRONWORK)
            .cuboid([-2., -2., 11.], [2., 2., 100.], OAK),
    )
}

fn crossarm(m: Model) -> Model {
    m.cuboid([-3., -3., 73.], [3., 3., 77.], ENAMEL)
        .capsule([0., 1., 76.], [0., 12., 98.], 1.2, IRONWORK)
        .cuboid([-2., -5., 97.], [2., 20., 101.], IRONWORK)
        .cuboid([-3., -6., 101.], [3., 21., 103.], CAP)
        .cuboid([-1., 12., 92.], [1., 14., 97.], COPPER)
        .outlined()
}

fn landing(lit: bool) -> Model {
    let lens = if lit { LIGHT } else { plain(GLASS) };
    let mut m = pier(false)
        .cuboid([-5., -5., 55.], [5., 5., 94.], SLATE)
        .cuboid([-9., -21., 88.], [9., 8., 96.], ENAMEL)
        .cuboid([-10., -22., 96.], [10., 9., 99.], CAP)
        .cuboid([-7., -18., 85.], [7., -11., 89.], FRAME)
        .capsule([0., -4., 61.], [0., -19., 88.], 2., EDGE)
        .cylinder([6., -12., 92.], 0, 6., 4., FRAME)
        .cylinder([9., -12., 92.], 0, 3., 2., BLACK)
        .cuboid([-10., -6., 42.], [10., 9., 50.], IRONWORK)
        .cuboid([-8., 8., 43.], [8., 10., 48.], lens)
        .cuboid([-10., -6., 49.], [10., 9., 52.], CAP);
    for z in [62., 69., 76.] {
        m = m.cuboid([-6., -6., z], [6., 6., z + 2.], PAINT);
    }
    m.outlined()
}

/// Exactly one tile. End faces meet, so there is no outline on this piece.
fn track(collar: bool) -> Model {
    let mut m = Model::new()
        .cuboid([-8., -1., -1.], [8., 1., 1.], BLACK)
        .cuboid([-8., -1., 1.], [8., 1., 1.8], EDGE)
        .cuboid([-8., -3., 4.], [8., -2., 5.], BLACK);
    if collar {
        m = m.cuboid([-1., -4., -2.], [1., 2., 6.], IRONWORK).cuboid(
            [-1., 1., -2.],
            [1., 3., 1.],
            COPPER,
        );
    }
    m
}

/// The bottom of the case is 27 pixels below the track on the journey.
fn cargo(land: Land) -> Model {
    let paint = plain(ink(land)).rusty(0.16);
    let mut m = Model::new()
        .cuboid([-10., -6., 0.], [10., 6., 14.], OAK)
        .cuboid([-10., -7., 12.], [10., 7., 15.], paint)
        .cuboid([-11., -7., 0.], [11., 7., 3.], EDGE)
        .cuboid([-3., 7., 6.], [3., 8., 10.], LIGHT)
        .cuboid([-7., -2., 21.], [7., 2., 24.], IRONWORK);
    for side in [-1., 1.] {
        let x = 7. * side;
        m = m
            .cuboid([x - 1., -7., 2.], [x + 1., 7., 15.5], ENAMEL)
            .capsule([x, 0., 15.], [side * 2., 0., 23.], 1.1, COPPER)
            .cylinder([x * 0.65, -2., 27.], 1, 3., 5., BLACK)
            .cylinder([x * 0.65, 3., 27.], 1, 1.9, 1., FRAME);
    }
    m.outlined()
}

fn office(stop: Stop, legend: &str) -> Model {
    let land = stop.land();
    let border = plain(ink(land));
    let m = Model::new()
        .cuboid([-43., -9., 54.], [43., 9., 59.], IRONWORK)
        .cuboid([-46., -10., 59.], [46., 10., 62.], EDGE)
        .cuboid([-39., -7., 60.], [39., 7., 83.], ENAMEL)
        .cuboid([-40., 6., 59.], [40., 10., 81.], BLACK)
        .cuboid([-39., 10., 59.], [39., 12., 61.], border)
        .cuboid([-39., 10., 79.], [39., 12., 81.], border)
        .cuboid([-43., -9., 81.], [43., 13., 84.], IRONWORK)
        .cuboid([-44., -10., 84.], [44., 14., 87.], CAP)
        // The right end carries the cable drive over the loading desk.
        .cuboid([25., -1., 85.], [39., 21., 97.], IRONWORK)
        .cuboid([25., -1., 97.], [39., 21., 100.], CAP)
        .cylinder([32., 20., 91.], 1, 6., 4., FRAME)
        .cylinder([32., 24., 91.], 1, 3., 2., BLACK);
    let pitch = if legend.len() >= 7 { 2.15 } else { 2.7 };
    let mut m = typeface(m, legend, [-6., 10., 70. - 2.5 * pitch], pitch, LIGHT);
    for i in -3i32..=3 {
        let x = 34. - 2. * i.abs() as f32;
        let z = 69. + i as f32 * 2.;
        m = m.cuboid(
            [x - 2.5, 10., z],
            [x + 1., 12., z + 2.1],
            textured(ink(land), Texture::Glowing),
        );
    }
    match land {
        Land::Works => iron(m, stop),
        Land::Woods => timber(m, stop),
        Land::Waste => mail(m, stop),
        Land::City => cinema(m, stop),
        Land::Ice => frost(m, stop),
        Land::Institute => optics(m, stop),
    }
    .outlined()
}

/// The long face of the pole, the underside of the rail and the dial
/// above the road are hidden from the overhead camera.
pub(in crate::art) fn from_the_road(part: Part) -> Option<Model> {
    match part {
        Part::Pole => Some(timber_pole()),
        Part::Track(collar) => Some(girder(collar)),
        Part::Office(stop) => Some(with_clock(office(stop, legend(stop)?))),
        _ => None,
    }
}

/// A single trunk in a cast iron shoe. The two pins pass right through the timber.
fn timber_pole() -> Model {
    let trunk = textured(WOOD, Texture::Log).grimy(0.35);
    let mut m = Model::new()
        .cylinder([0., 0., 0.], 2, 3.28, 1.65, IRONWORK)
        .cylinder([0., 0., 1.5], 2, 2.66, 10.48, ENAMEL)
        .cylinder([0., 0., 2.35], 2, 2.92, 0.72, BLACK)
        .cylinder([0., 0., 11.58], 2, 2.96, 1.16, EDGE)
        .cylinder([0., 0., 11.7], 2, 1.94, 86.4, trunk)
        .cylinder([0., 0., 16.32], 2, 2.12, 1.24, IRONWORK)
        .cylinder([0., 0., 69.5], 2, 2.12, 1.24, IRONWORK);
    for z in [8., 75.] {
        m = m.cylinder([-3.29, 0., z], 0, 0.76, 6.58, COPPER);
    }
    crossarm(m)
}

/// A rolled flange under the rail and a brace reaching from the flange to
/// the return cable. The underside is what one sees from the road.
fn girder(collar: bool) -> Model {
    let m = track(collar)
        .cuboid([-8., -1.6, -1.6], [8., 1.6, -0.72], IRONWORK)
        .cuboid([-8., -3.2, 3.75], [8., -1.8, 4.6], ENAMEL);
    if !collar {
        return m;
    }
    m.cuboid([-1., -3.8, -2.3], [1., 2.4, -1.75], FRAME)
        .capsule([-7.6, 0., 0.], [0., -2.5, 4.5], 0.57, COPPER)
        .capsule([7.6, 0., 0.], [0., -2.5, 4.5], 0.57, COPPER)
}

/// Centre of the double-sided clock, with the hands in eyes/stage.rs.
/// The poles hide the end of the sign. Hang the clock past the cable
/// so both faces are visible from the road.
pub const CLOCK: Vec3 = Vec3::new(-45., 42., 76.);

fn with_clock(m: Model) -> Model {
    let [x, y, z] = CLOCK.to_array();
    let face = textured(
        [0x3b3426, 0x736047, 0x947f56, 0xb9a376, 0xd5c594],
        Texture::Glowing,
    );
    let mut m = m
        .cuboid([x - 2., -4., 55.], [x + 4., 3., 119.], IRONWORK)
        .cuboid([x - 3., -5., 117.], [x + 5., 4., 120.], COPPER)
        .cuboid([x - 2., -4., 120.], [x + 4., 3., 122.], CAP)
        .cuboid([x - 2., -7., 100.], [x + 2., y + 6., 104.], ENAMEL)
        .cuboid([x - 2.5, 1., 104.], [x + 2.5, y + 6., 106.], CAP)
        .capsule([x, 1., 116.], [x, y, 103.], 1.12, IRONWORK)
        .cylinder([x, y, z + 12.], 2, 1.85, 13., IRONWORK)
        .cylinder([x, y, z + 15.], 2, 2.6, 1.5, COPPER)
        // The bezels step inwards on both sides of the same drum.
        .cylinder([x - 2.4, y, z], 0, 14.4, 4.8, ENAMEL)
        .cylinder([x - 3., y, z], 0, 14., 6., COPPER)
        .cylinder([x - 3.7, y, z], 0, 13.6, 7.4, BLACK)
        .cylinder([x - 3.9, y, z], 0, 12.6, 7.8, COPPER)
        .cylinder([x - 4.1, y, z], 0, 11., 8.2, face)
        .cylinder([x - 6.1, y, z], 0, 1.12, 12.2, BLACK);
    for side in [-1., 1.] {
        m = m
            .ellipsoid([x + side * 6.1, y, z], [0.35, 0.82, 0.82], COPPER)
            .capsule([x, y, z + 14.], [x, y + side * 8., z + 12.], 1.55, CAP)
            .capsule(
                [-40., side * 4., 55.],
                [-32., side * 4., 43.],
                1.6,
                IRONWORK,
            );
        let at = |i: i32, n: i32, r: f32| {
            let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
            [x + 4.3 * side, y + r * s, z + r * c]
        };
        for i in 0..24 {
            m = m.capsule(at(i, 24, 11.1), at(i + 1, 24, 11.1), 0.58, ENAMEL);
        }
        for i in 0..60 {
            let tick = |r| at(i, 60, r);
            m = if i % 15 == 0 {
                m.capsule(tick(7.5), tick(9.8), 0.49, BLACK)
            } else if i % 5 == 0 {
                m.capsule(tick(8.3), tick(9.8), 0.36, BLACK)
            } else {
                m.capsule(tick(9.72), tick(10.2), 0.12, BLACK)
            };
        }
    }
    m
}

/// The upper windows are lit from the charging floor. The generators and
/// furnaces have different stack heights and the switchyard has no chimney.
fn iron(mut m: Model, stop: Stop) -> Model {
    let vents = match stop {
        Stop::Halt => [54., 35.],
        Stop::ColdStore => [20., 20.],
        Stop::Yard => [28., 47.],
        Stop::Signals => [0., 0.],
        _ => [37., 52.],
    };
    m = m
        .cuboid([-42., -18., 85.], [24., 5., 109.], BRICKWORK)
        .cuboid([-44., -20., 108.], [26., 7., 112.], EDGE)
        .cuboid([-45., -21., 112.], [27., 8., 115.], CAP)
        .cuboid([-38., 5., 91.], [20., 6., 104.], BLACK);
    for i in 0..8 {
        let x = -36. + i as f32 * 7.;
        let pane = if stop == Stop::ColdStore {
            GLASS_LIGHT
        } else {
            HOT
        };
        m = m.cuboid(
            [x, 6., 92.],
            [x + 5., 7., 102.],
            if i == 5 { plain(GLASS) } else { pane },
        );
    }
    m = m.cuboid([-40., 7., 98.], [23., 8., 99.5], BLACK);
    for (x, h) in [-32., -15.].into_iter().zip(vents) {
        if h == 0. {
            m = m
                .cuboid([x - 1., -7., 114.], [x + 1., -4., 143.], ENAMEL)
                .cuboid([x - 3., -4., 137.], [x + 10., -1., 140.], PAINT)
                .cylinder(
                    [x, -1., 138.5],
                    1,
                    3.8,
                    1.5,
                    textured(JADE, Texture::Glowing),
                );
            continue;
        }
        let top = 114. + h;
        m = m
            .cylinder([x, -7., 113.], 2, 6.6, h, BRICKWORK)
            .cylinder([x, -7., top - 8.], 2, 7., 5., plain(RIME))
            .cylinder([x, -7., top - 2.], 2, 7.8, 3., EDGE)
            .cylinder([x, -7., top + 1.], 2, 5.8, 1., BLACK);
    }
    // A pressure line enters the roof through the inspection cupboard.
    m.cuboid([0., -13., 114.], [20., 0., 127.], SLATE)
        .capsule([13., 0., 119.], [13., 14., 119.], 2.7, COPPER)
        .capsule([13., 14., 119.], [13., 14., 85.], 2.7, COPPER)
        .cuboid([-1., -14., 127.], [21., 1., 130.], CAP)
}

/// A pair of braces under a timber roof and one load of raw logs. The
/// taller the stack the closer the office stands to the sawmill.
fn timber(mut m: Model, stop: Stop) -> Model {
    let logs = match stop {
        Stop::Lake => 1,
        Stop::Village => 2,
        Stop::Glasshouse => 3,
        _ => 4,
    };
    m = m.cuboid([-48., -20., 85.], [22., 7., 90.], OAK);
    for x in [-42., 13.] {
        m = m
            .cuboid([x, -17., 89.], [x + 5., -12., 124.], OAK)
            .cuboid([x, 3., 89.], [x + 5., 8., 124.], OAK)
            .cuboid([x - 1., 1., 95.], [x + 6., 9., 99.], EDGE);
    }
    for i in 0..logs {
        for j in 0..logs - i {
            let x = -30. + 9.5 * j as f32 + 4.75 * i as f32;
            let z = 94.5 + 8. * i as f32;
            m = m
                .cylinder([x, -18., z], 1, 5., 24., plain(DARK_WOOD))
                .cylinder([x, 6., z], 1, 4., 1., plain(WOOD))
                .cylinder([x, 7., z], 1, 2.1, 0.8, plain(PAPER));
        }
    }
    m = m
        .capsule([-41., 8., 106.], [-27., 8., 123.], 2.2, OAK)
        .capsule([15., 8., 102.], [-3., 8., 123.], 2.2, OAK)
        .cuboid([-45., -9., 119.], [22., -7., 123.], OAK)
        .cuboid([-44., 6., 118.], [22., 10., 124.], OAK)
        .cuboid(
            [0., -10., 95.],
            [10., -6., 116.],
            textured(JADE, Texture::Glowing),
        );
    // Stepped boards carry a pitched layer of snow.
    for i in 0..7 {
        let y = -24. + i as f32 * 6.;
        let z = 123. + (3 - i32::abs(3 - i)) as f32 * 3.4;
        m = m.cuboid([-51., y, z], [25., y + 6., z + 3.5], OAK).cuboid(
            [-52., y, z + 3.5],
            [26., y + 6., z + 8.],
            CAP,
        );
    }
    for (x, h) in [(-46., 9.), (-39., 5.), (9., 6.), (14., 11.), (18., 7.)] {
        m = m.cuboid([x, 16., 123. - h], [x + 1.7, 18., 125.], plain(RIME));
    }
    m
}

/// A dispatcher's glazed cabin, its wing canopy held by yellow struts.
fn mail(mut m: Model, stop: Stop) -> Model {
    let tail = match stop {
        Stop::Post => -44.,
        Stop::Express => 11.,
        _ => -25.,
    };
    m = m
        .cuboid([-39., -16., 86.], [21., 6., 97.], FRAME)
        .cuboid([-35., -14., 97.], [17., 6., 117.], plain(GLASS))
        .cuboid([-42., -18., 116.], [24., 9., 120.], ENAMEL)
        .cuboid([-42., -17., 120.], [24., 9., 123.], CAP)
        .cuboid([-35., 7., 100.], [17., 9., 112.], LIGHT);
    for x in [-35., -22., -9., 4., 17.] {
        m = m.cuboid([x, 6., 96.], [x + 2., 10., 117.], EDGE);
    }
    for x in [-29., 5.] {
        m = m
            .capsule([x, 0., 121.], [x - 8., 1., 134.], 1.6, FRAME)
            .capsule([x, 0., 121.], [x + 8., 1., 134.], 1.6, FRAME);
    }
    m = m
        .cuboid([-58., -10., 134.], [42., 6., 138.], PAINT)
        .cuboid([-43., -11., 134.], [27., 7., 139.], FRAME)
        .cuboid([-59., -9., 138.], [43., 6., 141.], CAP)
        .cylinder([tail, -3., 138.], 2, 1.3, 25., BLACK)
        .capsule([tail - 6., -3., 159.], [tail + 8., -3., 159.], 1.4, FRAME)
        .cuboid([tail - 3., -6., 160.], [tail + 3., 0., 165.], HOT);
    if stop == Stop::Express {
        m = m.cuboid([-38., 6., 91.], [-7., 8., 94.], PAINT).cuboid(
            [-38., 6., 87.],
            [-7., 8., 90.],
            plain(PAPER),
        );
    }
    m
}

/// Backlit arrows imitate an old tram advert. Sheets of stainless steel
/// fold round the two projecting corners of the tall, stepped marquee.
fn cinema(mut m: Model, stop: Stop) -> Model {
    let neon = textured(
        if stop == Stop::Parking { AZURE } else { FLARE },
        Texture::Glowing,
    );
    let extra = match stop {
        Stop::Parking => 1,
        Stop::Boulevard => 2,
        _ => 3,
    };
    for i in 0..extra {
        let w = 34. - i as f32 * 6.;
        let z = 86. + 16. * i as f32;
        m = m
            .cuboid([-10. - w, -15., z], [-10. + w, 8., z + 15.], ENAMEL)
            .cuboid([-11. - w, -16., z + 12.], [-9. + w, 10., z + 16.], EDGE)
            .cuboid([-10. - w, 8., z + 4.], [-10. + w, 9., z + 7.5], neon);
    }
    m = m
        .cuboid([-24., -13., 91.], [-4., 11., 144.], BLACK)
        .cuboid([-25., -14., 142.], [-3., 12., 147.], EDGE)
        .cuboid([-26., -14., 147.], [-2., 12., 150.], CAP);
    for z in [99., 114., 129.] {
        m = m
            .capsule([-21., 12., z], [-14., 12., z + 6.], 1.8, LIGHT)
            .capsule([-7., 12., z], [-14., 12., z + 6.], 1.8, LIGHT);
    }
    for x in [-36., 10.] {
        m = m.cuboid([x, -7., 85.], [x + 5., 11., 118.], SLATE).cuboid(
            [x + 1., 11., 87.],
            [x + 4., 12., 115.],
            neon,
        );
    }
    for i in 0..11 {
        let x = -37. + 7. * i as f32;
        m = m.cuboid([x, 11., 82.], [x + 2., 14., 84.], LIGHT);
    }
    m
}

/// The case lifter stands against the blue edge of a pressure ridge.
/// Survey flags shelter behind the peaks, marked out in a different colour
/// along the whale road.
fn frost(mut m: Model, stop: Stop) -> Model {
    let heights = match stop {
        Stop::IceShelf => [56., 34., 24., 16., 31., 45.],
        Stop::Caravan => [30., 51., 36., 25., 19., 23.],
        _ => [26., 19., 30., 59., 38., 13.],
    };
    for (i, h) in heights.into_iter().enumerate() {
        let x = -40. + 11. * i as f32;
        let y = if i % 2 == 0 { -9. } else { -2. };
        for r in 0..5 {
            let w = 9. - r as f32 * 1.65;
            let x = x + (i as f32 - 2.) * r as f32 * 0.52;
            let z = 84. + (h / 5.) * r as f32;
            m = m.cuboid(
                [x - w, y - w, z],
                [x + w, y + w, z + h / 5. + 1.],
                if r == 4 { CAP } else { CRYSTAL },
            );
            if r < 3 {
                m = m.cuboid(
                    [x + 1., y + w, z],
                    [x + 2.6, y + w + 1., z + h / 5.],
                    GLASS_LIGHT,
                );
            }
        }
    }
    for (x, z) in [(-31., 151.), (16., 133.)] {
        let paint = if stop == Stop::Caravan { FRAME } else { PAINT };
        m = m
            .cylinder([x, 9., 86.], 2, 1.2, z - 86., BLACK)
            .cuboid([x, 8., z - 11.], [x + 10., 10., z], paint)
            .cuboid([x + 10., 8., z - 11.], [x + 18., 10., z - 2.], paint)
            .cuboid([x + 6., 9., z - 10.], [x + 9., 11., z - 1.], plain(PAPER));
    }
    for (i, h) in [13., 7., 5., 8., 4.].into_iter().enumerate() {
        let x = -43. + 3. * i as f32;
        m = m.cuboid([x, 14., 85. - h], [x + 1.5, 15., 85.], plain(RIME));
    }
    m
}

/// A timing rack synchronised to one of three Institute laboratories.
fn optics(mut m: Model, stop: Stop) -> Model {
    let tube = textured(VIOLET, Texture::Glowing);
    m = m
        .cuboid([-42., -17., 84.], [23., 7., 94.], SANDSTONE)
        .cuboid([-37., -10., 93.], [20., 4., 126.], BLACK)
        .cuboid([-44., -16., 125.], [22., 9., 131.], SANDSTONE)
        .cuboid([-44., -17., 131.], [23., 10., 135.], CAP);
    for i in 0..5 {
        let x = -34. + 11. * i as f32;
        m = m
            .cylinder([x, 5., 93.], 2, 4.7, 33., EDGE)
            .cylinder(
                [x, 5., 98.],
                2,
                4.6,
                23.,
                if i % 2 == 0 { tube } else { plain(GLASS) },
            )
            .cylinder([x, 5., 107.], 2, 5.1, 3., EDGE);
    }
    if stop == Stop::Array {
        for i in 0..5 {
            let x = -35. + 12. * i as f32;
            m = m
                .cylinder([x, -5., 132.], 2, 1., 19. + i as f32 * 3., EDGE)
                .cylinder([x, -5., 150. + i as f32 * 3.], 2, 2., 2., HOT);
        }
    } else if stop == Stop::Ward {
        m = m
            .cuboid([-22., -10., 133.], [0., 3., 155.], SANDSTONE)
            .cuboid([-14., 3., 135.], [-8., 4., 153.], tube)
            .cuboid([-20., 3., 141.], [-2., 4., 147.], tube);
    } else {
        m = m
            .cylinder([-13., -4., 133.], 2, 11., 6., IRONWORK)
            .ellipsoid([-13., -4., 145.], [11., 11., 11.], tube);
        for i in 0..16 {
            let at = |i| {
                let [x, y] = circle(i, 16);
                [-13. + x * 23., -4. + y * 14., 145. + x * 8.]
            };
            m = m.capsule(at(i), at(i + 1), 1.25, EDGE);
        }
    }
    m
}
