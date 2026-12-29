//! Waiting rooms across the line. Their backs face the snow and the names
//! face the train. A raised enamel letter has an edge and casts a shadow,
//! even in the view through the carriage windows.
use super::*;
use crate::art::raster::DIGITS;
use Stop::*;

const CAST: Material = plain(IRON).rusty(0.35);
const SOOT: Material = plain(COAL).grimy(0.65);
const PLANK: Material = textured(WOOD, Texture::Planks(0, 5.)).snowed(0.6);
const ICE_CAP: Material = textured(SNOW, Texture::Snow);
const WHITE: Material = textured(COLD_LIGHT, Texture::Glowing);

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for stop in Stop::ALL {
        models.push((Look::PlaceName(stop), board(stop)));
    }
    for land in Land::ALL {
        models.push((Look::WaitingRoom(land), platform(land)));
    }
}

/// The fuller names are in the timetable. The shortest version on the
/// platform should be readable while the train is still rolling.
fn letters(stop: Stop) -> &'static str {
    match stop {
        Halt => "HALT 14",
        Post => "WEATHER POST",
        ColdStore => "COLD STORE",
        Yard => "BREAKERS",
        Timber => "TIMBER CAMP",
        Signals => "SIGNAL BOX",
        Lake => "FROZEN LAKE",
        Express => "EXPRESS",
        Village => "PITCHWOOD",
        Glasshouse => "GLASSHOUSE",
        Camp => "CAMP 12",
        Pit => "PIT 4",
        Station => "REACTOR",
        Foundry => "FOUNDRY",
        Sawmill => "SAWMILL",
        Observatory => "OBSERVATORY",
        Breakwater => "BREAKWATER",
        Flooded => "FLOODED",
        Boulevard => "BOULEVARD",
        TowerBlock => "TOWER BLOCK",
        Parking => "PARKING DECK",
        Skyline => "SKYLINE",
        IceShelf => "ICE SHELF",
        Caravan => "CARAVAN",
        DrillCamp => "DRILL CAMP",
        Crevasse => "CREVASSE",
        Laboratory => "LABORATORY",
        Array => "ARRAY",
        Ward => "QUARANTINE",
        Vault => "VAULT",
    }
}

pub(super) fn letter(c: u8) -> u16 {
    match c {
        b'0'..=b'9' => DIGITS[(c - b'0') as usize],
        b' ' => 0,
        b'A' => 0b010_101_111_101_101,
        b'B' => 0b110_101_110_101_110,
        b'C' => 0b011_100_100_100_011,
        b'D' => 0b110_101_101_101_110,
        b'E' => 0b111_100_110_100_111,
        b'F' => 0b111_100_110_100_100,
        b'G' => 0b011_100_101_101_011,
        b'H' => 0b101_101_111_101_101,
        b'I' => 0b111_010_010_010_111,
        b'J' => 0b111_001_001_101_010,
        b'K' => 0b101_101_110_101_101,
        b'L' => 0b100_100_100_100_111,
        b'M' => 0b101_111_111_101_101,
        b'N' => 0b110_101_101_101_101,
        b'O' => 0b010_101_101_101_010,
        b'P' => 0b110_101_110_100_100,
        b'Q' => 0b010_101_101_111_011,
        b'R' => 0b110_101_110_101_101,
        b'S' => 0b011_100_010_001_110,
        b'T' => 0b111_010_010_010_010,
        b'U' => 0b101_101_101_101_111,
        b'V' => 0b101_101_101_101_010,
        b'W' => 0b101_101_111_111_101,
        b'X' => 0b101_101_010_101_101,
        b'Y' => 0b101_101_010_010_010,
        b'Z' => 0b111_001_010_100_111,
        _ => unreachable!("missing station letter {}", c as char),
    }
}

fn board(stop: Stop) -> Model {
    let name = letters(stop);
    // Short names use the full width of a letter. Keep long names
    // within the roof instead of cutting the outer strokes off.
    let columns = (name.len() * 4 - 1) as f32;
    let pitch = (96. / columns).min(3.);
    let half = columns * pitch * 0.5;
    let rim = half + 7.;
    let trim = textured(ink(stop.land()), Texture::Glowing);
    let mut m = Model::new()
        .cuboid([-3., -rim, 0.], [2., rim, 24.], EDGE)
        .cuboid([2., -rim + 1., 1.], [3., rim - 1., 23.], SOOT)
        .cuboid([-4., -rim - 2., 24.], [4., rim + 2., 26.], CAST)
        .cuboid([-4., -rim - 2., 26.], [4., rim + 2., 29.], ICE_CAP);
    for side in [-1., 1.] {
        let y = side * (rim - 3.);
        m = m.cuboid([3., y - 1., 3.], [4., y + 1., 21.], trim);
    }
    // Merge consecutive lit squares into one upright, including the edge
    // of an M or W. This also keeps the mesh inside the carriage light.
    for (i, c) in name.bytes().enumerate() {
        let bits = letter(c);
        for col in 0..3 {
            let y = half - pitch * (4 * i + col) as f32;
            let mut first = None;
            for row in 0..=5 {
                let set = row < 5 && bits & (1 << (row * 3 + 2 - col)) != 0;
                if set {
                    first.get_or_insert(row);
                } else if let Some(from) = first.take() {
                    let z = |r: usize| 4. + r as f32 * 3.;
                    m = m.cuboid([3., y - pitch, z(from)], [3.5, y, z(row)], LIGHT);
                }
            }
        }
    }
    m
}

/// A common clearance for the train. Beyond that each land built what
/// it could out of what was on hand.
fn platform(land: Land) -> Model {
    let tint = textured(ink(land), Texture::Glowing);
    let frame = match land {
        Land::Woods => OAK,
        Land::City => COPPER,
        Land::Waste => FRAME,
        Land::Ice => BONE,
        Land::Institute => SANDSTONE,
        Land::Works => IRONWORK,
    };
    let roof = match land {
        Land::Ice | Land::Woods => PLANK,
        Land::City | Land::Waste => PAINT,
        _ => SLATE,
    };
    let mut m = Model::new()
        .shadow([2., 0.], [38., 76.])
        .cuboid([-24., -61., 0.], [32., 61., 6.], SANDSTONE)
        .cuboid([-24., -61., 6.], [33., 61., 9.], PLANK)
        .cuboid([30., -61., 8.], [33., 61., 10.], FRAME)
        .cuboid([-22., -52., 9.], [-17., 52., 39.], frame)
        .cuboid([-17., -47., 18.], [-16., 47., 34.], plain(GLASS))
        .cuboid([-24., -56., 43.], [20., 56., 49.], roof)
        .cuboid([-24., -56., 49.], [20., 56., 53.], ICE_CAP)
        .cuboid([19., -56., 44.], [21., 56., 48.], frame);
    for side in [-1., 1.] {
        let q = side * 48.;
        for x in [-18., 16.] {
            m = m
                .cuboid([x - 2., q - 2., 9.], [x + 2., q + 2., 45.], frame)
                .cuboid([x - 3., q - 3., 9.], [x + 3., q + 3., 15.], EDGE)
                .capsule([x, q, 31.], [x, q - side * 12., 44.], 1.3, frame);
        }
        m = m
            .cuboid([-2., q - 7., 41.], [14., q + 7., 43.], CAST)
            .cuboid([0., q - 6., 40.], [13., q + 6., 41.], LIGHT)
            .cuboid([18., q - 1., 21.], [19., q + 1., 37.], tint);
    }
    // A seat and a folded coat. Most of the light falls in front.
    m = m
        .cuboid([-14., -16., 14.], [-3., 16., 17.], OAK)
        .cuboid([-13., -15., 17.], [-6., -3., 20.], plain(DENIM))
        .cuboid([-13., -16., 20.], [-9., -4., 22.], plain(DENIM));
    for q in [-14., 12.] {
        m = m.cuboid([-13., q, 9.], [-5., q + 2., 15.], CAST);
    }
    for i in 0..5 {
        let y = -44. + 22. * i as f32;
        m = m.cuboid([-17., y, 10.], [-15., y + 2., 43.], frame);
    }
    match land {
        Land::Works => {
            // A broad steam main runs along the roof and turns down
            // beside a row of hot cast-iron radiators.
            m = m
                .cylinder([-13., -55., 58.], 1, 6., 110., CAST)
                .cylinder([-13., -56., 10.], 2, 5., 51., PAINT)
                .cuboid([-12., 19., 11.], [-4., 43., 23.], HOT);
            for y in [-49., -23., 3., 29., 49.] {
                m = m.cylinder([-13., y, 58.], 1, 7.3, 3., FRAME);
            }
            for i in 0..6 {
                let y = 19. + i as f32 * 4.;
                m = m.cuboid([-13., y, 10.], [-3., y + 1.6, 25.], IRONWORK);
            }
            for i in 0..10 {
                let q = -54. + i as f32 * 12.;
                m = m.cuboid([30., q, 9.8], [34., q + 6., 10.5], SOOT);
            }
        }
        Land::Woods => {
            // The sawn ends show in the gaps between the posts.
            for i in 0..6 {
                let z = 12. + 5. * i as f32;
                m = m.cylinder([-18., -50., z], 1, 2.9, 100., OAK);
            }
            for (y, n) in [(30., 4), (-31., 3)] {
                for i in 0..n {
                    for j in 0..n - i {
                        let y = y + 6. * (j as f32 - (n - i - 1) as f32 * 0.5);
                        let z = 12. + 5.4 * i as f32;
                        m = m
                            .cylinder([-12., y, z], 0, 3.2, 18., plain(DARK_WOOD))
                            .cylinder([6., y, z], 0, 2.4, 1., PLANK);
                    }
                }
            }
            for i in 0..4 {
                let z = 52. + 4. * i as f32;
                m = m.cuboid(
                    [-22. + i as f32 * 5., -55., z],
                    [18. - i as f32 * 4., 55., z + 4.],
                    ICE_CAP,
                );
            }
        }
        Land::Waste => {
            // Windsock over a row of incoming postal sacks.
            m = m.cylinder([-9., 43., 49.], 2, 1.3, 50., FRAME);
            for i in 0..5 {
                let z = 96. - i as f32 * 2.;
                let y = 43. - i as f32 * 7.;
                let mat = if i % 2 == 0 { PAINT } else { BONE };
                m = m.capsule([-9., y, z], [-9., y - 7., z - 2.], 6. - i as f32 * 0.9, mat);
            }
            for (x, y) in [(-8., 31.), (4., 37.), (6., 24.), (-8., -27.), (-6., -41.)] {
                m = m
                    .ellipsoid([x, y, 18.], [7., 7., 10.], plain(PAPER))
                    .cylinder([x, y, 27.], 2, 2., 3., PAINT);
            }
        }
        Land::City => {
            // Enamel wings, amber neon above and timetables behind glass.
            for i in 0..3 {
                let x = 20. + i as f32 * 1.5;
                let z = 43. + i as f32 * 4.;
                m = m.cuboid(
                    [x, -57., z],
                    [x + 2., 57., z + 2.],
                    if i == 1 { WHITE } else { tint },
                );
            }
            for q in [-31., 31.] {
                m = m
                    .cuboid([-16., q - 9., 13.], [-11., q + 9., 39.], COPPER)
                    .cuboid([-11., q - 8., 16.], [-10., q + 8., 36.], LIGHT);
                for i in 0..5 {
                    let z = 17. + 4. * i as f32;
                    m = m.cuboid([-10., q - 6., z], [-9., q + 3., z + 1.], CAST);
                }
            }
            for (w, z) in [(44., 55.), (31., 60.), (18., 65.)] {
                m = m.cuboid([-21., -w, z - 3.], [-10., w, z + 3.], COPPER);
            }
        }
        Land::Ice => {
            // Skis in pairs with a line of frozen run-off above them.
            for q in [-33., -27., 26., 33.] {
                m = m
                    .capsule([8., q, 11.], [-9., q, 40.], 2., PAINT)
                    .capsule([8., q, 11.], [13., q, 12.], 1.7, BONE)
                    .cuboid([1., q - 2., 18.], [6., q + 2., 21.], CAST);
            }
            for i in 0..17 {
                let y = -51. + i as f32 * 6.;
                let drop = (i * 17 % 11) as f32;
                m = m
                    .cuboid([19., y, 39. - drop], [22., y + 2., 49.], CRYSTAL)
                    .capsule([20., y, 41. - drop], [20., y, 33. - drop], 0.7, CRYSTAL);
            }
        }
        Land::Institute => {
            // Cable trunks enter from either end. Lamps flicker through
            // the slats of each cabinet as the platform passes the window.
            for q in [-31., 31.] {
                m = m
                    .cuboid([-16., q - 10., 9.], [2., q + 10., 38.], SANDSTONE)
                    .cuboid([1., q - 8., 19.], [3., q + 8., 34.], tint)
                    .capsule([-7., q, 38.], [-7., q, 55.], 3., CAST);
                for i in 0..4 {
                    let z = 20. + i as f32 * 4.;
                    m = m.cuboid([2., q - 9., z], [4., q + 9., z + 2.], CAST);
                }
            }
            for y in [-40., -35., -30., 30., 35., 40.] {
                m = m.cuboid([-21., y, 53.], [-2., y + 2., 62.], EDGE);
            }
        }
    }
    m
}
