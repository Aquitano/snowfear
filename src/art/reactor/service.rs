//! The entrances on the way to the core. The first operator's booth
//! faces the railway. At the gate there is a second booth, high above
//! the airlock and flanked by the ventilation and switchgear stacks.

use super::*;
use crate::art::monuments::typeface;

const FROST: Material = textured(SNOW, Texture::Snow);
const STEEL: Material = textured(HULL, Texture::Plates(14., 8.))
    .rusty(0.55)
    .snowed(0.7);
const NIGHT: Material = plain(COAL);
const HAZE: Material = textured(LAMPLIGHT, Texture::Glowing);
const HOT: Material = textured(EMBER, Texture::Glowing);
const ICE_BLUE: Material = textured(COLD_LIGHT, Texture::Glowing);
const ANVIL: Material = textured(TEAL, Texture::Folds(4.)).grimy(0.5).snowed(0.42);
const BRASSWORK: Material = plain(BRASS).rusty(0.3);

fn windows(mut m: Model, [x, y, z]: [f32; 3], count: i32) -> Model {
    let left = x - 5. * count as f32;
    let right = x + 5. * count as f32;
    m = m.cuboid([left - 2., y - 2., z - 2.], [right + 2., y, z + 17.], METAL);
    for i in 0..count {
        let start = left + 10. * i as f32;
        let pane = if (i + 2) % 5 == 0 { plain(GLASS) } else { HAZE };
        m = m.cuboid([start, y, z], [start + 8., y + 1., z + 14.], pane);
        if i % 3 == 0 {
            m = m.cuboid([start, y + 1., z], [start + 4., y + 2., z + 5.], NIGHT);
        }
    }
    m.cuboid(
        [left - 1., y + 1., z + 9.],
        [right, y + 2., z + 10.5],
        METAL,
    )
    .cuboid([left - 3., y - 4., z - 4.], [right + 2., y + 5., z], STEEL)
    .cuboid(
        [left - 2., y + 2., z - 1.],
        [right + 1., y + 5., z + 1.5],
        FROST,
    )
}

/// The rails stand above the crosswalk. Keep clear below z=50 so that
/// the gate and the person opening it are always visible in the cutaway.
pub(super) fn airlock() -> Model {
    let m = Model::new()
        .cuboid([-70., -39., 50.], [82., 7., 63.], STEEL)
        .cuboid([-72., -38., 63.], [84., 8., 66.], FROST)
        .cuboid([-50., -34., 59.], [44., 6., 104.], ANVIL)
        .cuboid([-53., -36., 102.], [47., 10., 107.], STEEL)
        .cuboid([-54., -38., 107.], [48., 11., 111.], FROST)
        .cuboid([-48., 6., 63.], [42., 9., 68.], STRIPE)
        .cuboid([-45., 6., 69.], [41., 9., 75.], METAL)
        .cuboid([-39., 9., 70.], [31., 10., 73.], HOT)
        .cuboid([-28., -27., 109.], [7., -4., 123.], STEEL)
        .cuboid([-29., -28., 123.], [8., -3., 126.], FROST)
        .cylinder([-12., -15., 125.], 2, 8., 3., METAL)
        .cylinder([-12., -15., 128.], 2, 6., 1., NIGHT);
    let mut m = windows(m, [-14., 6., 82.], 6);
    m = m.cuboid([15., 6., 77.], [44., 9., 101.], NIGHT);
    m = typeface(m, "08", [29.5, 9., 80.], 3.7, HAZE);
    // The personnel walk. The flood lamps sit below the rail at the two
    // ends. A few icicles under the grate reach below the lintel.
    m = m.cuboid([-66., 6., 53.], [66., 24., 56.], STEEL).cuboid(
        [-66., 21., 56.],
        [66., 25., 57.5],
        FROST,
    );
    for x in (-64..=64).step_by(16) {
        let x = x as f32;
        m = m.cuboid([x - 1., 22., 56.], [x + 1., 24., 69.], STRIPE);
    }
    m = m.cuboid([-66., 22., 68.], [66., 24., 70.], STRIPE).cuboid(
        [-66., 22., 62.],
        [66., 24., 63.],
        METAL,
    );
    for side in [-1., 1.] {
        let x = side * 33.;
        m = m
            .cuboid([x - 9., 13., 50.], [x + 9., 23., 54.], METAL)
            .cuboid([x - 7., 14., 49.], [x + 7., 22., 51.], ICE_BLUE);
        for (off, h) in [(3., 5.), (9., 8.), (12., 4.)] {
            m = m.cylinder([x + side * off, 23., 55. - h], 2, 1.1, h, plain(RIME));
        }
    }
    // The intake tower has a field of dark, split louvres and a red
    // aircraft warning rail, with a matching line above the two signs.
    m = m
        .cuboid([46., -40., 53.], [79., 4., 139.], STEEL)
        .cuboid([47., 4., 81.], [78., 6., 124.], NIGHT)
        .cuboid([43., -43., 138.], [82., 8., 143.], METAL)
        .cuboid([43., -42., 143.], [82., 8., 147.], FROST)
        .cuboid([61., -23., 147.], [64., -20., 174.], STEEL)
        .cuboid([59., -25., 172.], [66., -18., 177.], HAZARD)
        .cuboid([45., 2., 128.], [80., 6., 132.], HAZARD);
    for i in 0..7 {
        let z = 84. + 6. * i as f32;
        m = m.cuboid([49., 6., z], [77., 10., z + 2.7], CHALK);
    }
    // Two insulated high voltage terminals, incoming cables and a
    // small inspection ladder down the side of the control room.
    for x in [-67., -50.] {
        m = m.cylinder([x, -17., 64.], 2, 7., 8., STEEL).cylinder(
            [x, -17., 66.],
            2,
            3.8,
            53.,
            PIPE,
        );
        for z in [80., 87., 94., 101., 108.] {
            m = m.cylinder([x, -17., z], 2, 6.6, 3., CHALK);
        }
        m = m
            .capsule([x, -17., 119.], [x + 17., -21., 102.], 1.3, NIGHT)
            .ellipsoid([x, -17., 119.], [4., 4., 3.], BRASSWORK);
    }
    for x in [45., 54.] {
        m = m.cylinder([x, 12., 58.], 2, 1., 86., STRIPE);
    }
    for z in (60..144).step_by(7) {
        m = m.cuboid([44., 11., z as f32], [55., 13., z as f32 + 1.], STRIPE);
    }
    // An enamel yellow-and-black radiation warning on the free end.
    m = m
        .cuboid(
            [-68., 8., 71.],
            [-44., 11., 96.],
            textured(BRASS, Texture::Glowing),
        )
        .cylinder([-56., 11., 83.5], 1, 2.1, 1.5, NIGHT);
    for i in 0..3 {
        for piece in 0..4 {
            let a = TAU * (i as f32 / 3. + (piece as f32 - 1.5) / 22.);
            let [dx, dz] = [a.sin(), -a.cos()];
            m = m.capsule(
                [-56. + dx * 5., 12., 83.5 + dz * 5.],
                [-56. + dx * 9., 12., 83.5 + dz * 9.],
                1.43,
                NIGHT,
            );
        }
    }
    m.outlined()
}

/// Protective jackets on either side of the door. They sort independently
/// from the high gantry, so the player can walk right beside the concrete.
pub(super) fn gate_post() -> Model {
    let mut m = Model::new()
        .cuboid([-10., -7., 0.], [10., 8., 56.], CHALK)
        .cuboid([-9., 8., 0.], [9., 9., 53.], ANVIL)
        .cuboid([-9., 9., 4.], [9., 11., 14.], STRIPE)
        .cuboid([-4., 10., 18.], [4., 12., 44.], NIGHT)
        .cuboid([-2., 12., 20.], [2., 13., 43.], HOT);
    for x in [-8., 8.] {
        m = m.cylinder([x, 11., 3.], 2, 1.6, 50., PIPE);
        for z in [13., 24., 38.] {
            m = m.cylinder([x, 11., z], 2, 2., 2., METAL);
        }
    }
    m.outlined()
}

/// A relay cabinet and an abandoned dispatcher's office. The dial by the
/// window has an empty hub. Its red wheel is in the snow at the player's feet.
pub(super) fn dispatch() -> Model {
    let m = Model::new()
        .cuboid([-51., -6., 0.], [50., 8., 52.], STEEL)
        .cuboid([-50., 8., 8.], [46., 9., 29.], ANVIL)
        .cuboid([-53., -8., 50.], [51., 19., 54.], METAL)
        .cuboid([-54., -9., 54.], [52., 20., 58.], FROST)
        .cuboid([-30., -4., 58.], [28., 9., 71.], ANVIL)
        .cuboid([-31., -4., 71.], [29., 10., 74.], FROST);
    let mut m = windows(m, [-10., 9., 29.], 6);
    m = typeface(m, "GATE", [-1., 9., 59.], 2., HAZE)
        .cuboid([24., 8., 16.], [44., 11., 46.], STRIPE)
        .cylinder([34., 11., 32.], 1, 8., 2., METAL)
        .cylinder([34., 13., 32.], 1, 5., 1., NIGHT)
        .cylinder([34., 14., 32.], 1, 1.4, 1.8, BRASSWORK)
        .cuboid([-37., 11., 17.], [10., 13., 20.], PIPE)
        .cuboid([-33., 11., 22.], [-15., 14., 24.], ICE_BLUE);
    for x in [-46., 18.] {
        m = m
            .cylinder([x, 10., 3.], 2, 2., 46., PIPE)
            .cylinder([x, 10., 24.], 2, 2.5, 2., METAL);
    }
    for x in [-40., -29., 8., 35.] {
        let h = 8. + x * 0.1;
        m = m.cylinder([x, 18., 54. - h], 2, 0.9, h, plain(RIME));
    }
    m.cuboid([-35., -5., 57.], [-32., -2., 96.], METAL)
        .cuboid([-44., -5., 85.], [-23., -2., 87.], METAL)
        .cuboid([-37., -7., 94.], [-30., 0., 98.], HAZARD)
        .outlined()
}

/// A panel high over the generator. Each chute feeds one contactor.
/// The posts and the bus bars stay dark until the last breaker closes.
pub(super) fn board(charge: u8) -> Model {
    let line = if charge == 4 { ICE_BLUE } else { METAL };
    let mut m = Model::new()
        .cuboid([-56., -6., 4.], [56., 7., 76.], ARMOUR)
        .cuboid([-56., 6., 52.], [56., 10., 76.], ANVIL)
        .cuboid([-55., 10., 51.], [55., 11., 54.], STRIPE)
        .cuboid([-56., -4., 75.], [56., 14., 78.], METAL)
        .cuboid([-55., 9., 71.], [55., 12., 73.], line);
    for stage in 0..4 {
        let x = (f32::from(stage) - 1.5) * 22.;
        let on = charge > stage;
        let signal = if on { HAZE } else { plain(GLASS) };
        m = m
            .cuboid([x - 9., 9., 55.], [x + 9., 12., 70.], NIGHT)
            .cuboid([x - 8., 12., 56.], [x + 8., 13., 61.], signal)
            .cuboid([x - 7., 12., 63.], [x + 6., 13., 69.], CHALK)
            .capsule(
                [x, 14.2, 63.],
                [x + if on { 3. } else { -4. }, 14.2, 68.],
                0.7,
                plain(RED),
            )
            .cylinder([x, 10., 22.], 2, 3.8, 29., METAL)
            .cylinder([x, 10., 44.], 2, 4.2, 3., signal);
    }
    for side in [-1., 1.] {
        let x = side * 51.;
        m = m.cylinder([x, 12., 3.], 2, 3.2, 57., PIPE);
        for z in [8., 24., 37., 49.] {
            m = m.cylinder([x, 12., z], 2, 3.8, 3., BRASSWORK);
        }
        m = m.cylinder([x, 10., 59.], 2, 3.4, 8., line).cuboid(
            [x - 4., 11., 68.],
            [x + 4., 15., 70.],
            STRIPE,
        );
    }
    m.outlined()
}

/// Three glass filter columns with individual bypass lines. The centre
/// column carries the clean feed. The sight glasses glow as the salt falls.
pub(super) fn filter_bank(on: bool) -> Model {
    let green = textured(
        [0x124040, 0x098978, 0x28c597, 0x78edc6, 0xeaffd1],
        Texture::Glowing,
    );
    let lamp = if on { green } else { HOT };
    let mut m = Model::new()
        .cuboid([-36., -6., 1.], [36., 6., 76.], ANVIL)
        .cuboid([-37., 2., 67.], [36., 12., 71.], ARMOUR)
        .cuboid([-36., 11., 66.], [36., 14., 68.], lamp)
        .cuboid([-36., 7., 57.], [36., 10., 60.], BRASSWORK)
        .cuboid([-36., 6., 14.], [36., 9., 17.], METAL);
    for (i, x) in [-21., 0., 21.].into_iter().enumerate() {
        let top = if i == 1 { 58. } else { 51. };
        let glass = if !on {
            plain(GLASS)
        } else if i == 1 {
            textured(MAP_LIGHT, Texture::Glowing)
        } else {
            green
        };
        m = m
            .cylinder([x, 6., 4.], 2, 9., 12., ARMOUR)
            .cylinder([x, 6., 16.], 2, 7., top - 16., glass)
            .cylinder([x, 6., top], 2, 9., 6., METAL)
            .cylinder([x, 6., top + 6.], 2, 4., 66. - top - 6., PIPE)
            .cylinder(
                [x + 3., 12., 18.],
                2,
                0.83,
                top - 19.,
                if on { ICE_BLUE } else { plain(PALE) },
            )
            .cylinder([x - 8., 13., 12.], 2, 1.3, top - 9., BRASSWORK)
            .cylinder([x - 8., 13., 21.], 2, 1.7, 8., lamp);
        for z in [15., 28., top - 3.] {
            m = m.cylinder([x, 6., z], 2, 8., 2., STEEL);
        }
        for tick in 0..6 {
            let z = 31. + 2.5 * tick as f32;
            m = m.cuboid(
                [x - 4., 12.5, z],
                [x - (tick % 2) as f32 * 2., 13.4, z + 0.9],
                METAL,
            );
        }
    }
    m = typeface(m, "A", [-29., 7., 69.], 1.3, HAZE);
    m.outlined()
}

/// The downstream intake. The striped wheel housing is attached to the
/// back wall. It takes the full depth of that wall, right up to the sill.
pub(super) fn intake(on: bool) -> Model {
    let flow = if on {
        textured(BLUE, Texture::Glowing)
    } else {
        plain(GLASS)
    };
    let lamp = if on {
        textured(MAP_LIGHT, Texture::Glowing)
    } else {
        HOT
    };
    let mut m = Model::new()
        .cuboid([-39., -6., 2.], [39., 6., 77.], ARMOUR)
        .cuboid([-38., 6., 59.], [37., 9., 74.], ANVIL)
        .cuboid([-38., 7., 63.], [37., 10., 66.], lamp)
        .cylinder([0., 6., 34.], 1, 27., 3., STRIPE)
        .cylinder([0., 9., 34.], 1, 24., 1., NIGHT)
        .cylinder([0., 10., 34.], 1, 21., 1., flow)
        .cylinder([0., 11., 34.], 1, 14., 1., METAL);
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        m = m.cylinder([25. * a.sin(), 9., 34. + 25. * a.cos()], 1, 1.1, 1.5, NIGHT);
    }
    for x in [-32., 32.] {
        m = m
            .cylinder([x, 10., 2.], 2, 4., 55., PIPE)
            .cylinder([x, 10., 12.], 2, 4.4, 8., lamp)
            .cylinder([x, 10., 31.], 2, 4.4, 15., flow)
            .capsule([x, 10., 57.], [x, 1., 57.], 4., PIPE);
        for z in [7., 22., 28., 49.] {
            m = m.cylinder([x, 10., z], 2, 5., 2.3, METAL);
        }
    }
    typeface(m, "B", [-30., 8., 67.], 1.55, HAZE).outlined()
}

/// The six blades turn by one blade pitch over the eight frames. Only
/// this small part of either machine needs a new picture as it spins.
pub(super) fn fan(frame: u8, intake: bool) -> Model {
    let axis = usize::from(intake);
    let size = if intake { 1. } else { 0.52 };
    let place = |x: f32, y: f32, z: f32| {
        if intake {
            [x * size, y, z * size]
        } else {
            [y, x * size, z * size]
        }
    };
    let mut m = Model::new();
    for i in 0..6 {
        let a = TAU * (i as f32 + f32::from(frame) / 8.) / 6.;
        let b = a + 0.26;
        m = m
            .capsule(
                place(3. * a.sin(), 1., 3. * a.cos()),
                place(16. * b.sin(), 1., 16. * b.cos()),
                2.8 * size,
                CHALK,
            )
            .capsule(
                place(14. * b.sin(), 2., 14. * b.cos()),
                place(18. * a.sin(), 2., 18. * a.cos()),
                2. * size,
                STRIPE,
            );
    }
    m.cylinder(place(0., 0., 0.), axis, 6. * size, 4., ARMOUR)
        .cylinder(place(0., 4., 0.), axis, 3. * size, 1.5, BRASSWORK)
        .outlined()
}
