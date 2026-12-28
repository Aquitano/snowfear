//! Coachwork is visible from outside. The compartment's own lamp and
//! stencil stay above the sliding door even with no power in the car.

use super::*;
use crate::train::Compartment;

const GILT: Material = plain(BRASS).grimy(0.45);
const TUBING: Material = plain(LAGGING).snowed(0.6);
const DARK: Material = plain(COAL);
const ENAMEL: Material = textured(LINEN, Texture::Flaking(IRON)).grimy(0.4);
const MINT: Material = textured(
    [0x146651, 0x27bc9a, 0x59efc8, 0xb7ffe9, 0xedfff6],
    Texture::Glowing,
);
const HONEY: Material = textured(
    [0xce6b11, 0xf1951b, 0xffc333, 0xffdc6b, 0xfff1a4],
    Texture::Glowing,
);

pub(super) fn livery(number: u8) -> Material {
    let base = match number {
        1 => RED,
        2 => TEAL,
        3 => OCHRE,
        4 => RUST,
        _ => return STRIPE,
    };
    textured(base, Texture::Flaking(HULL))
        .grimy(0.5)
        .snowed(0.18)
}

/// Independent platform lights. Carry this colour across the jambs and onto the step.
pub(in crate::art) fn pilot(number: u8) -> Material {
    match number {
        1 => textured(LAMPLIGHT, Texture::Glowing),
        2 => MINT,
        3 => HONEY,
        4 => textured(EMBER, Texture::Glowing),
        _ => COLD_LAMP,
    }
}

pub(super) fn glass(number: u8) -> Material {
    match number {
        2 => textured(
            [0x509b94, 0x77c8b3, 0xb2efd6, 0xdcffea, 0xf4ffec],
            Texture::Glowing,
        ),
        4 => textured(
            [0xb43713, 0xe55c1d, 0xff9f58, 0xffd099, 0xffe6c6],
            Texture::Glowing,
        ),
        _ => textured(LAMPLIGHT, Texture::Glowing),
    }
}

/// The camera looks diagonally along the passage. Even the floorboards
/// inside belong to this outside cutaway. In first person the real
/// room and any of the player's furniture are visible through the door.
pub(super) fn vestibule(mut model: Model, number: u8, lit: bool) -> Model {
    let [start, end] = SILL;
    let floor = if lit {
        textured(WOOD, Texture::Planks(0, 6.))
    } else {
        textured(SOOT, Texture::Planks(0, 6.))
    };
    model = model
        .cuboid([4., start - 62., FLOOR], [6., end, 60.], DARK)
        .cuboid([4., start - 62., FLOOR - 1.], [64., end, FLOOR], floor)
        .cuboid([64., start, 10.], [70., end, FLOOR], LOUVRES)
        .cuboid(
            [46., start - 32., FLOOR],
            [47., end - 12., FLOOR + 0.5],
            GILT,
        )
        .cuboid(
            [14., start - 46., FLOOR],
            [37., end - 24., FLOOR + 0.5],
            textured(
                match number {
                    1 => RED,
                    2 => TEAL,
                    3 => DENIM,
                    _ => IRON,
                },
                Texture::Wound(3.),
            ),
        );
    for x in [15., 34.] {
        model = model.cuboid(
            [x, start - 46., FLOOR + 0.5],
            [x + 1.5, end - 24., FLOOR + 0.86],
            if lit { GILT } else { FRAME },
        );
    }
    for y in [start + 2., end - 4.] {
        model = model.cuboid([57., y, FLOOR], [68., y + 2., FLOOR + 0.55], pilot(number));
    }
    model
}

impl Compartment {
    /// One stencil for the platform lamps and the folded survey.
    pub fn insignia(self) -> ([u8; 7], u32) {
        let rows = match self {
            Self::Living => [
                0b0010000, 0b0011000, 0b0111010, 0b1111110, 0b1101111, 0b1000111, 0b0111110,
            ],
            Self::Infirmary => [
                0b0011100, 0b0011100, 0b1111111, 0b1111111, 0b1111111, 0b0011100, 0b0011100,
            ],
            Self::Armoury => [
                0b0001000, 0b0011100, 0b0110110, 0b1101011, 0b0011100, 0b0110110, 0b1100011,
            ],
            Self::Foundry => [
                0b0001111, 0b1111111, 0b0111111, 0b0011110, 0b0001100, 0b0011110, 0b0111111,
            ],
        };
        (rows, pilot(self.car() as u8 + 1).ramp[2])
    }
}

/// Read from the outside so the horizontal axis runs back to front.
fn badge(mut model: Model, number: u8) -> Model {
    let (rows, _) = Compartment::of(usize::from(number) - 1).insignia();
    let shade = livery(number);
    let lamp = pilot(number);
    model = model
        .cuboid([54., 98., 63.], [68.5, 126., 89.], FRAME)
        .cuboid([68.5, 99., 64.], [69.5, 125., 88.], shade)
        .cuboid([69.5, 101., 66.], [70., 123., 86.], DARK)
        .cuboid([53., 97., 88.], [71., 127., 90.], ROOF_GEAR);
    for (r, row) in rows.into_iter().enumerate() {
        let z = 84.7 - r as f32 * 2.5;
        let mut i = 0;
        while i < 7 {
            let filled = |i: usize| row & (64 >> i) != 0;
            if !filled(i) {
                i += 1;
                continue;
            }
            let end = 121.1 - i as f32 * 2.6;
            while i < 7 && filled(i) {
                i += 1;
            }
            model = model.cuboid(
                [70., 121.1 - i as f32 * 2.6, z - 2.5],
                [70.65, end, z],
                lamp,
            );
        }
    }
    model
}

pub(super) fn roof(mut m: Model, number: u8, lit: bool) -> Model {
    let paint = livery(number);
    let panes = if lit {
        glass(number)
    } else {
        plain(GLASS).snowed(0.25)
    };
    if number <= 4 {
        // Segmented cornice follows the break of the roof above the windows.
        for (start, end) in [(0., 96.), (128., CAR)] {
            m = m.cuboid([61., start, 63.], [69.5, end, 70.], paint).cuboid(
                [63., start, 69.],
                [69.6, end, 70.],
                ENAMEL,
            );
        }
        m = badge(m, number);
    }
    match number {
        1 => saloon(m, paint, panes),
        2 => hospital(m, paint, panes),
        3 => armoury(m, paint, panes),
        4 => forge(m, paint, panes, lit),
        // The extra carriages in the opening use the old freight roof.
        _ => m
            .cuboid([14., 14., ROOF], [44., 48., ROOF + 8.], ROOF_GEAR)
            .cuboid([44., 18., ROOF + 1.], [44.6, 44., ROOF + 6.], LOUVRES)
            .cylinder([28., 70., ROOF], 2, 8., 5., ROOF_GEAR)
            .cylinder([28., 92., ROOF], 2, 8., 5., ROOF_GEAR)
            .cuboid([16., 110., ROOF], [40., 134., ROOF + 5.], ROOF_GEAR),
    }
}

/// Observation cupola. Baggage is roped onto the rack behind it.
fn saloon(mut m: Model, paint: Material, panes: Material) -> Model {
    m = m
        .cuboid([12., 15., ROOF], [44., 72., 88.], paint)
        .cuboid([13., 17., 88.], [43., 70., 103.], FRAME)
        .cuboid([9., 12., 102.], [47., 74., 105.], GILT)
        .cuboid([8., 11., 105.], [48., 75., 109.], ROOF_GEAR)
        .cuboid([17., 21., 109.], [39., 65., 111.], paint);
    for y in [20., 37., 54.] {
        m = m
            .cuboid([43., y, 90.], [44., y + 13., 100.], panes)
            .cuboid([44., y + 6., 90.], [44.5, y + 7., 100.], GILT)
            .cuboid([43., y, 98.], [44.5, y + 13., 99.], GILT);
    }
    for x in [16., 30.] {
        m = m.cuboid([x, 70., 90.], [x + 10., 71., 100.], panes);
    }
    // A brass luggage rail, tarpaulin and two old wooden cases.
    m = m
        .cuboid([11., 84., ROOF], [44., 133., 83.], FRAME)
        .cuboid(
            [14., 87., 83.],
            [41., 102., 94.],
            textured(WOOD, Texture::Planks(2, 3.)).snowed(0.7),
        )
        .cuboid(
            [17., 103., 83.],
            [34., 114., 96.],
            plain(LEATHER).snowed(0.7),
        )
        .capsule(
            [20., 123., 88.],
            [37., 123., 88.],
            6.,
            textured(GREEN, Texture::Creased).snowed(0.5),
        );
    for x in [12., 43.] {
        m = m.cylinder([x, 84., 92.5], 1, 1.35, 48., GILT);
        for y in [85., 107., 132.] {
            m = m.cylinder([x, y, 83.], 2, 1.24, 10., GILT);
        }
    }
    for x in [21., 32.] {
        m = m
            .cuboid([x, 86., 84.], [x + 2., 103., 94.6], FRAME)
            .capsule([x, 116., 88.], [x + 2., 116., 88.], 1.2, GILT)
            .cylinder([x, 123., 88.], 0, 6.6, 2., GILT);
    }
    m
}

/// A long clerestory over the sickbed and two oxygen cylinders.
fn hospital(mut m: Model, paint: Material, panes: Material) -> Model {
    m = m
        .cuboid([11., 48., ROOF], [45., 129., 88.], paint)
        .cuboid([12., 47., 88.], [44., 130., 91.], ENAMEL)
        .cuboid([12., 49., 91.], [44., 128., 92.], FRAME);
    for y in [52., 71., 90., 109.] {
        m = m
            .cuboid([15., y, 92.], [41., y + 16., 94.], panes)
            .cuboid([27., y, 94.], [29., y + 16., 94.8], TUBING)
            .cuboid([44., y, 82.], [45.5, y + 16., 86.], panes);
    }
    for x in [19., 37.] {
        m = m
            .cuboid([x - 6., 10., ROOF], [x + 6., 39., 86.], FRAME)
            .capsule([x, 14., 90.], [x, 34., 90.], 6.9, paint)
            .cylinder([x, 38., 90.], 1, 2.4, 6., GILT);
        for y in [14., 29.] {
            m = m.cylinder([x, y, 90.], 1, 7.3, 3.8, ENAMEL);
        }
    }
    m
}

/// Heavy shutters and the armoured rangefinder at the front of the car.
fn armoury(mut m: Model, paint: Material, panes: Material) -> Model {
    m = m
        .cylinder([28., 31., ROOF], 2, 19., 6., FRAME)
        .cylinder([28., 31., 86.], 2, 17., 3., paint)
        .cylinder([28., 31., 89.], 2, 16., 8., ARMOUR)
        .cylinder([28., 31., 97.], 2, 12., 3., ROOF_GEAR)
        .cuboid([15., 22., 100.], [41., 38., 104.], FRAME)
        .cuboid([15., 21., 104.], [41., 39., 106.], ARMOUR);
    for x in [17., 39.] {
        m = m
            .cylinder([x, 12., 103.], 1, 4.7, 23., ARMOUR)
            .cylinder([x, 9., 103.], 1, 5.1, 5., paint)
            .cylinder([x, 34., 103.], 1, 4.2, 2., panes);
    }
    for y in [55., 82., 109.] {
        m = m
            .cuboid([12., y, ROOF], [44., y + 22., 92.], LOUVRES)
            .cuboid([10., y - 1., 92.], [46., y + 23., 96.], ARMOUR)
            .cuboid([44., y + 7., 83.], [44.5, y + 15., 88.], panes);
        for j in [3., 16.] {
            m = m.cuboid([12., y + j, ROOF], [45., y + j + 3., 97.], paint);
        }
    }
    m
}

/// A pair of square flues and a copper heat exchanger.
fn forge(mut m: Model, paint: Material, panes: Material, lit: bool) -> Model {
    m = m.cuboid([10., 19., ROOF], [46., 78., 89.], LOUVRES);
    for (y, h) in [(33., 118.), (62., 110.)] {
        m = m
            .cuboid([14., y - 12., 89.], [42., y + 12., 94.], paint)
            .cuboid([19., y - 9., 94.], [37., y + 9., h], ARMOUR)
            .cuboid([18., y - 10., h - 8.], [38., y + 10., h - 3.], paint)
            .cuboid(
                [21., y - 7., h],
                [35., y + 7., h + 0.6],
                if lit {
                    textured(EMBER, Texture::Glowing)
                } else {
                    DARK
                },
            );
        for j in [-5., 0., 5.] {
            m = m.cuboid([37., y + j - 1., 95.], [37.5, y + j + 1., h - 10.], panes);
        }
    }
    for x in [15., 41.] {
        m = m.cylinder([x, 81., 85.], 1, 4.3, 54., FRAME);
    }
    for j in 0..7 {
        let y = 87. + j as f32 * 7.;
        m = m.cylinder([14., y, 89.], 0, 3.2, 28., GILT);
    }
    m
}
