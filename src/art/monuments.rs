//! The route and its six lands. Large silhouettes, one luminous colour per industry and
//! smaller buildings that repeat its details along the approach. These are solid
//! models so the same stairs, gears and railings show up at eye level.

mod air_mail;
mod cases;
mod city;
pub mod freight;
mod fronts;
pub(super) use fronts::typeface;
mod grove;
mod ice;
mod institute;
mod platforms;
mod salvage;
mod shelters;
mod sidings;
mod street;
mod trades;
pub use street::Street;
pub(super) use street::{cover, lantern};
mod wayside;
mod works;

use std::f32::consts::TAU;

use bevy::prelude::{Vec2, Vec3};

use super::{
    Land, Look, Stop,
    palette::*,
    raster::{Material, Model, Ramp, Texture, cut, plain, textured},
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
    fronts::include(models);
    freight::include(models);
    street::include(models);
    trades::include(models);
    wayside::include(models);
    shelters::include(models);
    sidings::include(models);
    platforms::include(models);
    salvage::include(models);
    for stride in 0..8 {
        for forward in [true, false] {
            models.push((Look::Skater(stride, forward), city::skater(stride, forward)));
        }
    }
    for stop in Stop::ALL {
        let building = match stop {
            Stop::Halt => kiln(),
            Stop::ColdStore => works::thawing_plant(),
            Stop::Yard => works::rolling_mill(),
            Stop::Pit => works::headframe(false),
            Stop::Signals => works::switchyard(),
            Stop::Village => sapworks(),
            Stop::Timber => grove::woodmill(),
            Stop::Glasshouse => grove::nursery(),
            Stop::Lake => grove::ferry(),
            Stop::Camp => zeppelin(),
            Stop::Post => air_mail::moorings(),
            Stop::Express => air_mail::plane(),
            Stop::Parking => terminus(),
            Stop::Boulevard => city::cinema(),
            Stop::TowerBlock => city::market(),
            Stop::IceShelf => skull(),
            Stop::Caravan => ice::ribs(),
            Stop::DrillCamp => ice::auger(false),
            Stop::Laboratory => orrery(),
            Stop::Array => institute::antenna(),
            Stop::Ward => institute::sleep_engine(),
            _ => continue,
        };
        models.push((Look::Monument(stop), building));
        models.push((Look::Salvage(stop), salvage::equipment(stop)));
        for open in [false, true] {
            models.push((Look::Strongbox(stop, open), cases::case(stop, open)));
        }
    }
    for land in Land::ALL {
        let small = match land {
            Land::Works => crane(),
            Land::Woods => timber_yard(),
            Land::Waste => vane(),
            Land::City => viaduct(),
            Land::Ice => crystals(),
            Land::Institute => lens(),
        };
        models.push((Look::Outpost(land), small));
        models.push((Look::Activator(land), controls(land)));
        models.push((Look::FieldTool(land), field_tool(land)));
    }
    // The cage and the bit move in the gap between the two trusses.
    models.push((Look::Rigging(Stop::Pit), works::headframe(true)));
    models.push((Look::Rigging(Stop::DrillCamp), ice::auger(true)));
    for wet in [false, true] {
        models.push((Look::MineCage(wet), works::cage(wet)));
    }
    // The repaired spoke is unique, so the mill needs a full turn.
    for frame in 0..32 {
        models.push((
            Look::Rotor(Stop::Timber, frame),
            works::flywheel(Stop::Timber, frame),
        ));
    }
    for frame in 0..8 {
        models.push((Look::Rotor(Stop::DrillCamp, frame), ice::screw(frame)));
        for stop in [Stop::ColdStore, Stop::Yard, Stop::Express, Stop::Parking] {
            let rotating = if stop == Stop::Express {
                air_mail::propeller(frame)
            } else {
                works::flywheel(stop, frame)
            };
            models.push((Look::Rotor(stop, frame), rotating));
        }
    }
    for (index, colour) in [AZURE, JADE, FLARE].into_iter().enumerate() {
        let r = [5.0, 7.0, 4.0][index];
        let planet = Model::new()
            .ellipsoid([0., 0., 0.], [r; 3], textured(colour, Texture::Glowing))
            .cylinder(
                [0., 0., -0.8],
                2,
                r + if index == 1 { 3. } else { 0.3 },
                1.6,
                COPPER,
            );
        models.push((Look::Planet(index as u8), planet));
    }
    for frame in 0..8 {
        models.push((Look::TramStop(frame), tram_stop(frame)));
    }
    models.extend([
        (Look::Handcar, handcar()),
        (Look::SeedWindow(false), grove::seed_window(false)),
        (Look::SeedWindow(true), grove::seed_window(true)),
        (Look::Airdrop, airdrop()),
    ]);
}

fn circle(n: usize, of: usize) -> [f32; 2] {
    let (s, c) = (TAU * n as f32 / of as f32).sin_cos();
    [c, s]
}

/// A coat and a pack have to clear the jambs. The player stands just over
/// 40 units tall, so leave 50 between the sill and the lintel.
fn service_door(mut m: Model, x: f32, y: f32, finish: Material) -> Model {
    let pane = textured(HULL, Texture::Pane(4));
    m = m
        .cuboid([x - 17., y - 4., 0.], [x + 17., y + 2., 57.], IRONWORK)
        .cuboid([x - 14., y + 2., 3.], [x + 14., y + 3., 53.], finish)
        .cuboid([x - 16., y + 3., 0.], [x + 16., y + 6., 3.], EDGE)
        .cuboid([x - 11., y + 3., 29.], [x + 11., y + 4., 49.], pane)
        .cuboid([x - 1., y + 4., 29.], [x + 1., y + 5., 49.], EDGE)
        .cuboid([x - 11., y + 4., 38.], [x + 11., y + 5., 40.], EDGE)
        .cuboid([x + 8., y + 3., 21.], [x + 11., y + 5., 27.], COPPER)
        .capsule([x + 4., y + 6., 24.], [x + 10., y + 6., 24.], 1.3, COPPER);
    for z in [8., 45.] {
        m = m.cuboid([x - 16., y + 3., z], [x - 10., y + 4., z + 3.], IRONWORK);
    }
    m.cuboid([x - 18., y - 3., 56.], [x + 18., y + 8., 59.], SLATE)
        .cuboid([x - 18., y - 3., 59.], [x + 18., y + 8., 61.], plain(SNOW))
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

/// The running board above the tap and the controls below it. In the view
/// from above the gallery would completely hide the pour.
pub(super) fn red_kiln() -> Model {
    let mut m = kiln()
        .cylinder([0., 0., 78.], 2, 36., 2.4, IRONWORK)
        .cylinder([0., 0., 80.4], 2, 36.2, 0.94, FRAME)
        .cylinder([37., 37., 4.5], 2, 10.6, 1.6, COPPER)
        .cylinder([37., 37., 11.6], 2, 10.8, 1.6, EDGE);
    for i in 0..16 {
        let [x, y] = circle(i, 16);
        let [u, v] = circle(i + 1, 16);
        let at = |r: f32, z| [x * r, y * r, z];
        m = m
            .capsule(at(34., 94.), [u * 34., v * 34., 94.], 0.87, FRAME)
            .capsule(at(34., 87.), [u * 34., v * 34., 87.], 0.55, IRONWORK)
            .cylinder(at(34., 80.), 2, 0.87, 14., IRONWORK);
        if i % 2 == 0 {
            m = m.capsule(at(25., 64.), at(35., 79.), 1.25, IRONWORK);
        }
        for (z, r) in [(14., 37.), (39., 35.), (56., 31.)] {
            m = m.ellipsoid(at(r, z), [1.32; 3], COPPER);
        }
    }

    // Both steam risers have the same brass gland, red handwheel and locking pin.
    for axis in 0..2 {
        let at = |along, out, z| {
            if axis == 0 {
                [out, along, z]
            } else {
                [along, out, z]
            }
        };
        let on_wheel = |i| {
            let [x, y] = circle(i, 12);
            at(x * 7., 49., 34. + y * 7.)
        };
        m = m
            .cylinder(at(0., 43., 34.), axis, 3.2, 4., FRAME)
            .cylinder(at(0., 46., 34.), axis, 2.1, 4.56, COPPER)
            .cylinder(at(0., 50., 34.), axis, 1.1, 1.14, EDGE);
        for i in 0..12 {
            m = m.capsule(on_wheel(i), on_wheel(i + 1), 0.92, PAINT);
            if i % 4 == 0 {
                m = m.capsule(at(0., 49., 34.), on_wheel(i), 0.67, COPPER);
            }
        }
        for z in [19., 54., 66.] {
            m = m.cylinder(at(0., 41., z), 2, 5.2, 1.1, COPPER);
        }
        // The two halves of the iron lip and the bails of the ladle.
        m = m
            .cuboid(at(24., 36., 21.), at(37., 38., 23.8), IRONWORK)
            .cuboid(at(24., 36., 33.6), at(37., 38., 35.6), COPPER)
            .cylinder(at(37., 46., 9.), axis, 2., 3., EDGE);
    }
    // A fan of refractory bricks over a bank of hot draught slots.
    m = m.carved(
        [10., 10., 43.],
        [32., 32., 65.],
        &[
            cut([1., 1., 0.], [22.45, 22.45, 0.]),
            cut([1., -1., 2.], [21., 21., 66.]),
            cut([-1., 1., 2.], [21., 21., 66.]),
        ],
        IRONWORK,
    );
    for i in 0..9 {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / 9.;
        let at = |r: f32| {
            let (s, c) = a.sin_cos();
            [22.55 + c * r, 22.55 - c * r, 50. + s * r * 1.4]
        };
        m = m.capsule(at(6.7), at(9.24), 1.65, FRAME);
    }
    for i in -2..=2 {
        let a = i as f32 * 2.1;
        m = m
            .cylinder([22.9 + a, 22.9 - a, 45.], 2, 0.91, 11. - a.abs(), HOT)
            .cylinder([23. + a, 23. - a, 43.], 2, 1.35, 2.2, IRONWORK);
    }
    // The lip is protected by two iron cheeks. Molten metal shows in
    // the narrow gap between them and along the seams at the top.
    for axis in 0..2 {
        let at = |a, b, z| if axis == 0 { [a, b, z] } else { [b, a, z] };
        m = m
            .cuboid(at(24., 37., 23.9), at(34., 38., 33.4), FRAME)
            .cuboid(at(34., 37., 23.), at(35.3, 38.6, 34.), IRONWORK);
        for z in [25.5, 32.] {
            for x in [26., 32.] {
                m = m.cylinder(at(x, 37.85, z), 1 - axis, 0.8, 0.71, COPPER);
            }
        }
    }
    m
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

/// A winter camp is built into a single broken giant. Every root follows a
/// different path under the low catwalk. A pipe feeds the green cistern.
fn sapworks() -> Model {
    let bark = textured(DARK_WOOD, Texture::Planks(2, 6.))
        .grimy(0.65)
        .snowed(0.36);
    let rime = plain(SNOW).snowed(0.8);
    let leaves = textured(NEEDLES, Texture::Flaking(TEAL)).snowed(0.57);
    let sap = textured(JADE, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [59., 53.])
        .turned(
            [-6., -4., 0.],
            &[
                [39., 33., 0.],
                [28., 25., 32.],
                [23., 21., 75.],
                [20., 16., 117.],
                [14., 13., 149.],
            ],
            bark,
        )
        .ellipsoid([-6., -4., 148.], [15., 13., 6.], rime);
    for i in 0..11 {
        let [x, y] = circle(i, 11);
        let d = [42., 52., 39., 54., 42., 45., 51., 45., 38., 51., 55.][i];
        let knot = [x * 28. - 6., y * 27. - 4., 19.];
        let end = [x * d - 5., y * d, 4.];
        m = m
            .capsule(
                [x * 17. - 6., y * 16. - 4., 90. + (i % 4) as f32 * 15.],
                knot,
                5.5,
                bark,
            )
            .capsule(knot, end, 7.3, bark)
            .capsule([knot[0], knot[1], 26.], [end[0], end[1], 10.], 2.7, rime)
            .ellipsoid(end, [10., 10., 5.], rime);
    }
    // The highest bough is wind-shorn. The others have low, uneven skirts
    // of needled branchlets, with snow catching on the outer ends.
    let mut winter = fastrand::Rng::with_seed(8245);
    for (x, y, z, tip) in [
        (-52., 9., 123., 148.),
        (-29., -31., 135., 168.),
        (5., -42., 111., 123.),
        (30., -19., 126., 161.),
        (4., -4., 149., 178.),
        (-6., 36., 110., 137.),
    ] {
        let mid = [x, y, z];
        let end = [x * 1.32, y * 1.32, tip];
        m = m
            .capsule([-6., -4., z - 29.], mid, 6.8, bark)
            .capsule(mid, end, 4., bark)
            .capsule(
                [x + 2., y + 4., z - 1.],
                [x * 1.24, y * 1.24, z + 11.],
                2.6,
                bark,
            )
            .capsule([x, y, z + 6.], [end[0], end[1], tip + 4.], 2.7, rime);
        let centre = Vec3::from_array(end);
        let point = centre + Vec3::new(1.5, 2., 12.);
        m = m.capsule(centre, point, 1.65, bark);
        for layer in 0..3 {
            let from = centre.lerp(point, layer as f32 * 0.43);
            let reach = 25. - layer as f32 * 5.;
            for arm in 0..7 {
                let angle = (arm as f32 + 0.4 * layer as f32 + winter.f32() * 0.3) * TAU / 7.;
                let length = reach * (0.7 + 0.6 * winter.f32());
                let way = Vec2::from_angle(angle);
                let to = from + (way * length).extend(-length * (0.35 + 0.25 * winter.f32()));
                let lift = Vec3::Z * 1.6;
                m = m.capsule(from, to, 2.8, leaves);
                for s in [-1., 1.] {
                    let twig = from.lerp(to, 0.76) + (way.perp() * s * 4.7).extend(-3.);
                    m = m.capsule(from.lerp(to, 0.43), twig, 1.95, leaves);
                }
                if winter.f32() < 0.77 {
                    m = m.capsule(from.lerp(to, 0.2) + lift, to + lift, 2.24, rime);
                }
            }
        }
        for (u, length) in [(1., 9.), (5., 6.), (-3., 14.)] {
            m = m.turned(
                [x + u, y + 2., z - length],
                &[[0.25, 0.25, 0.], [1.6, 1.6, length]],
                plain(ICE),
            );
        }
    }
    // A lop-sided cabin on a projecting gallery. The two broad windows cast
    // warm light through all four panes even when the pump is off.
    m = m
        .cuboid([-32., -15., 63.], [42., 45., 69.], OAK)
        .cuboid([-19., -10., 69.], [34., 38., 99.], bark)
        .cuboid([33., -4., 74.], [35., 31., 93.], LIGHT)
        .cuboid([-14., 37., 74.], [28., 39., 93.], LIGHT);
    for z in [76., 85., 94.] {
        m = m.cuboid([-18., 37., z], [35., 40., z + 1.6], OAK).cuboid(
            [33., -8., z],
            [36., 40., z + 1.6],
            OAK,
        );
    }
    for k in 0..5 {
        let v = -13. + k as f32 * 10.;
        m = m.cuboid([v, 37., 70.], [v + 2., 40., 98.], PAINT).cuboid(
            [33., v + 8., 70.],
            [36., v + 10., 98.],
            PAINT,
        );
    }
    for k in 0..7 {
        let x = -26. + k as f32 * 10.;
        let z = 103. - k as f32 * 1.9;
        m = m
            .cuboid([x, -16., z], [x + 10., 45., z + 4.], PAINT)
            .cuboid([x, -16., z + 4.], [x + 10., 45., z + 6.5], rime)
            .cuboid([x, 43., 64.], [x + 1.7, 45., 80.], COPPER);
    }
    m = m
        .cuboid([-27., 43., 79.], [43., 45., 81.], EDGE)
        .cylinder([26., 0., 98.], 2, 4.2, 29., IRONWORK)
        .cylinder([26., 0., 125.], 2, 5.5, 3., EDGE);
    for (x, y) in [(36., 33.), (38., -3.), (-18., 40.)] {
        m = m.cylinder([x, y, 4.], 2, 3.7, 61., bark).capsule(
            [x, y, 36.],
            [0., 0., 64.],
            2.7,
            COPPER,
        );
    }
    // Ladder with a missing bottom rung and a hose reaching back to the roots.
    for y in [13., 24.] {
        m = m.capsule([46., y, 4.], [42., y, 73.], 1.25, FRAME);
    }
    for i in 0..8 {
        let x = 45. - i as f32 * 0.4;
        let z = 12. + i as f32 * 7.;
        m = m.capsule([x, 13., z], [x, 24., z], 1.14, EDGE);
    }
    for (x, y) in [(4., 32.), (31., 6.)] {
        m = m
            .cylinder([x, y, 2.], 2, 12., 9., IRONWORK)
            .cylinder([x, y, 11.], 2, 10., 30., sap)
            .cylinder([x, y, 40.], 2, 12., 6., COPPER)
            .capsule([x, y, 46.], [x, y, 55.], 3., COPPER)
            .capsule([x, y, 55.], [-5., -4., 55.], 3., COPPER);
        for n in 0..6 {
            let [u, v] = circle(n, 6);
            m = m.cylinder([x + u * 10., y + v * 10., 10.], 2, 1.3, 30., IRONWORK);
        }
    }
    m
}

fn timber_yard() -> Model {
    let bark = textured(DARK_WOOD, Texture::Creased).snowed(0.46);
    let mut m =
        Model::new()
            .shadow([0., 0.], [31., 26.])
            .cuboid([-20., -17., 0.], [21., 17., 5.], OAK);
    for i in 0..4 {
        for j in i..4 {
            let y = j as f32 * 10. - i as f32 * 5. - 15.;
            let z = i as f32 * 8.7 + 10.;
            let end = 20. + ((i + j * 3) % 4) as f32;
            m = m
                .cylinder([-23., y, z], 0, 5.2, end + 23., bark)
                .cylinder([end, y, z], 0, 4.3, 0.6, plain(WOOD))
                .cylinder([end + 0.6, y, z], 0, 2.2, 0.2, plain(BRASS));
        }
    }
    for x in [-14., 13.] {
        m = m
            .capsule([x, -21., 4.], [x, 0., 43.], 1.2, IRONWORK)
            .capsule([x, 20., 4.], [x, 0., 43.], 1.2, IRONWORK);
    }
    m.cuboid([-23., -21., 1.], [-18., -16., 54.], OAK)
        .cuboid([-25., -23., 46.], [-16., -14., 55.], LIGHT)
        .cuboid([-26., -24., 55.], [-15., -13., 58.], SLATE)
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

/// The elevated junction. Split piers, enamel light boxes, a two-storey
/// ticket hall and a winged diamond, readable from both approaches.
fn terminus() -> Model {
    let facade = textured(STONE, Texture::Panels(12., 17.)).grimy(0.7);
    let glass = textured(HULL, Texture::Pane(6));
    let mut m = Model::new()
        .shadow([0., 0.], [56., 55.])
        .cuboid([-41., -41., 0.], [41., 41., 5.], SANDSTONE)
        .cuboid([-39., -38., 5.], [34., 36., 64.], facade)
        .cuboid([-37., -35., 64.], [35., 35., 130.], IRONWORK)
        .cuboid([-34., -34., 130.], [34., 34., 144.], SLATE);
    // The cable drops from the sheave into two ducts below the track.
    m = service_door(m, -13., 37., PAINT)
        .cylinder([29., 0., 33.], 0, 6., 17., IRONWORK)
        .cuboid([32., -27., 3.], [35., 27., 60.], plain(SOOT));
    for y in [-21., 21.] {
        m = m
            .cylinder([40., y, 0.], 2, 1.7, 33., plain(COAL))
            .cylinder([40., y, 0.], 2, 4., 8., IRONWORK)
            .cylinder([40., y, 7.], 2, 4.6, 2., FRAME);
    }
    // A shuttered fuse box to the right of the door.
    m = m.cuboid([9., 35., 10.], [30., 39., 50.], SLATE);
    for z in [17., 22., 27., 32., 37.] {
        m = m.cuboid([12., 39., z], [27., 41., z + 2.], EDGE);
    }
    for (r, z) in [
        (42., 61.),
        (39., 124.),
        (38., 144.),
        (29., 153.),
        (19., 162.),
    ] {
        m = m.cuboid([-r, -r, z], [r, r, z + 5.], EDGE).cuboid(
            [-r + 2., -r + 2., z + 5.],
            [r - 2., r - 2., z + 9.],
            SLATE,
        );
    }
    for (x, y, z) in [(-10., -9., 203.), (9., -11., 193.)] {
        m = m
            .cylinder([x, y, 171.], 2, 1.3, z - 171., IRONWORK)
            .cylinder([x, y, z], 2, 1.8, 4., HOT);
    }
    // One signal room above the machinery hall. The operator can see
    // both the platform and the line from the corner windows.
    for axis in [0, 1] {
        let at = |depth, u, z| {
            if axis == 0 {
                [depth, u, z]
            } else {
                [u, depth, z]
            }
        };
        for u in [-30., -9., 12.] {
            m = m
                .cuboid(at(35., u, 81.), at(36., u + 18., 108.), glass)
                .cuboid(at(36., u, 97.), at(37., u + 18., 99.), COPPER)
                .cuboid(at(36., u, 100.), at(37., u + 18., 106.), LIGHT)
                .cuboid(at(36., u - 1., 78.), at(39., u + 19., 81.), EDGE);
        }
        for u in [-34., 32.] {
            m = m.cuboid(at(35., u, 68.), at(38., u + 3., 124.), SANDSTONE);
        }
        // The diamond is the railway's old enamel insignia.
        for sign in [-1., 1.] {
            m = m
                .capsule(at(36., 0., 128.), at(36., 10. * sign, 136.), 1.6, COPPER)
                .capsule(at(36., 0., 144.), at(36., 10. * sign, 136.), 1.6, COPPER);
            for z in [134., 138.] {
                m = m.capsule(at(36., 14. * sign, z), at(36., 28. * sign, z), 1.2, COPPER);
            }
        }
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

/// Shared by the brass rails and the travelling planets, in model pixels.
pub fn orbit(track: usize, angle: f32) -> [f32; 3] {
    let (r, tilt, turn) = [
        (61., 1.39_f32, 2.24_f32),
        (54., 0.26, -0.6),
        (43., -0.98, 0.47),
    ][track];
    let (st, ct) = tilt.sin_cos();
    let (sa, ca) = turn.sin_cos();
    let (v, u) = angle.sin_cos();
    [
        (ca * u - sa * v * ct) * r,
        (sa * u + ca * v * ct) * r,
        100. + v * st * r,
    ]
}

fn orrery() -> Model {
    let sun = textured(VIOLET, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [56., 52.])
        .cylinder([0., 0., 0.], 2, 44., 8., SANDSTONE)
        .cylinder([0., 0., 8.], 2, 37., 4., IRONWORK)
        .cylinder([0., 0., 12.], 2, 35., 3., sun)
        .cylinder([0., 0., 15.], 2, 33., 7., SLATE)
        .cuboid([-9., -9., 22.], [9., 9., 48.], IRONWORK)
        .cuboid([-10., -10., 33.], [10., 10., 39.], sun)
        .cylinder([0., 0., 48.], 2, 18., 3., IRONWORK)
        .cylinder([0., 0., 51.], 2, 14., 2., sun)
        .cylinder([0., 0., 51.], 2, 2., 123., COPPER)
        .ellipsoid([0., 0., 100.], [22., 22., 22.], sun)
        .ellipsoid([0., 0., 172.], [5., 5., 5.], LIGHT);
    for s in [-1., 1.] {
        for v in [-1., 1.] {
            m = m
                .cylinder([s * 17., v * 17., 21.], 2, 3.8, 19., COPPER)
                .capsule(
                    [s * 17., v * 17., 40.],
                    [s * 10., v * 10., 49.],
                    3.75,
                    SLATE,
                );
        }
    }
    // Inclined meridian, equator and ecliptic. Orbs are located exactly on
    // their tracks, even when the observatory is seen from below.
    for ring in 0..3 {
        let at = |i| orbit(ring, TAU * i as f32 / 32.);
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
        m = m.ellipsoid(at(5 + 11 * ring), [2.8; 3], LIGHT);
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

fn tram_stop(frame: u8) -> Model {
    let [x, z] = circle(frame as usize, 8);
    Model::new()
        .shadow([0., 0.], [10., 9.])
        .cuboid([-7., -7., 0.], [7., 7., 6.], SANDSTONE)
        .cylinder([0., 0., 6.], 2, 2., 39., IRONWORK)
        .cuboid([-6., -5., 14.], [6., 5., 24.], PAINT)
        .cuboid([-7., -6., 21.], [7., 6., 24.], LIGHT)
        .cylinder([0., -3., 44.], 1, 10., 6., PAINT)
        .cylinder([0., -3.5, 44.], 1, 8., 7., LIGHT)
        .cylinder([0., 0., 44.], 1, 7., 6., IRONWORK)
        .capsule([0., 6., 44.], [x * 6., 6., 44. + z * 6.], 1.6, COPPER)
        .cylinder([x * 6., 6., 44. + z * 6.], 1, 1.8, 2., LIGHT)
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
            .cylinder([0., 0., 20.], 2, 5., 8., IRONWORK)
            .cylinder([0., 0., 28.], 2, 2.4, 9., COPPER)
            .capsule([-9., 0., 38.], [9., 0., 38.], 2.2, PAINT)
            .capsule([0., 4., 24.], [0., 10., 24.], 2., FRAME)
            .capsule([0., 10., 24.], [0., 10., 20.], 1.5, light),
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

/// Pocket machinery found in the expedition cases. The accent stripe and
/// working light use the same pigment as the district that built the tool.
fn field_tool(land: Land) -> Model {
    let light = textured(ink(land), Texture::Glowing);
    let base = Model::new()
        .shadow([0., 0.], [8., 7.])
        .cuboid([-6., -5., 0.], [6., 5., 3.], IRONWORK)
        .cuboid([-5., -4., 3.], [5., 4., 5.], light);
    match land {
        Land::Woods => {
            let mut stove = base
                .cuboid([-6., -5., 5.], [6., 5., 12.], SLATE)
                .cuboid([-5., 4., 6.], [5., 6., 11.], HOT)
                .cuboid([4., -4., 6.], [6., 4., 11.], HOT)
                .cuboid([-6., -5., 12.], [6., 5., 14.], COPPER)
                .cylinder([-3., -2., 14.], 2, 1.8, 7., IRONWORK)
                .cylinder([-3., -2., 20.], 2, 2.4, 1., light);
            for x in [-3., 0., 3.] {
                stove = stove.cuboid([x, 5., 5.], [x + 1., 7., 12.], COPPER).cuboid(
                    [5., x, 5.],
                    [7., x + 1., 12.],
                    COPPER,
                );
            }
            stove
        }
        Land::Institute => base
            .cuboid([-3., -3., 5.], [3., 3., 17.], SLATE)
            .cuboid([-2., -2., 17.], [2., 2., 24.], light)
            .cuboid([-4., -4., 24.], [4., 4., 26.], EDGE)
            .capsule([-7., 0., 8.], [-7., 0., 22.], 1.2, COPPER)
            .capsule([7., 0., 8.], [7., 0., 22.], 1.2, COPPER),
        Land::Ice => {
            let mut trap = base.cylinder([0., 0., 4.], 2, 5., 5., CRYSTAL);
            for i in 0..6 {
                let v = Vec2::from_angle(i as f32 * TAU / 6.);
                trap = trap.capsule((v * 4.).extend(4.), (v * 8.).extend(13.), 1.6, light);
            }
            trap
        }
        Land::Waste => Model::new()
            .cylinder([0., 0., 1.], 2, 2., 12., IRONWORK)
            .cylinder([0., 0., 6.], 2, 3., 4., light)
            .capsule([0., 0., 3.], [6., 0., 7.], 1.5, EDGE)
            .capsule([0., 0., 3.], [-6., 0., 7.], 1.5, EDGE),
        Land::City => Model::new()
            .cuboid([-3., -3., 0.], [3., 3., 10.], COPPER)
            .cuboid([-4., -4., 2.], [4., 4., 8.], light)
            .cuboid([-2., -2., 10.], [2., 2., 12.], EDGE),
        Land::Works => base
            .cuboid([-4., -4., 5.], [4., 4., 10.], FRAME)
            .cylinder([-7., 0., 11.], 0, 3., 14., COPPER)
            .cylinder([6., 0., 11.], 0, 4., 2., light),
    }
}
