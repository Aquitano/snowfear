//! Small fires along the service line. A rectangular red striker marks the
//! burner on each one. The cold and hot versions have the same silhouette
//! so that a melting window never changes how a building cuts away.

mod fittings;
mod motion;

use super::*;
use crate::stops::districts::Shelter::{self, *};

const BLACK: Material = plain(DARK_WOOD).grimy(0.7);
const ENAMEL: Material = textured(TEAL, Texture::Flaking(IRON)).snowed(0.45);
const BRICK: Material = textured(RED, Texture::Plates(8., 4.)).grimy(0.67);
const FROST: Material = textured(ICE, Texture::Eaten(RIME, 0.39));
const STRIKER: Material = textured(FLARE, Texture::Glowing);
const LEAVES: Material = textured(NEEDLES, Texture::Eaten(GREEN, 0.22));

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    for shelter in [
        Forge, Lathe, ColdRoom, Shunter, Kiln, Apiary, TeaHouse, Kitchen, Kiosk, Baths, Incubator,
    ] {
        for pose in 0..8 {
            models.push((Look::Working(shelter, pose), motion::part(shelter, pose)));
        }
        for hot in [false, true] {
            let illumination = fittings::glass(shelter, hot);
            let model = match shelter {
                Forge => forge(illumination),
                Lathe => lathe(illumination),
                ColdRoom => larder(illumination),
                Shunter => engine(illumination),
                Kiln => kiln(illumination),
                Apiary => hives(illumination),
                TeaHouse => teahouse(illumination),
                Kitchen => kitchen(illumination, hot),
                Kiosk => kiosk(illumination),
                Baths => baths(illumination),
                Incubator => propagator(illumination, hot),
            };
            let model = burner(fittings::finish(model, shelter, hot), shelter, hot);
            models.push((Look::Shelter(shelter, hot), model));
        }
    }
}

fn base() -> Model {
    Model::new().shadow([0., 0.], [27., 26.])
}

// A small broken ice crust when the fire is out. The corners and rails on
// the two visible faces repeat the flares one finds lying on the ground.
fn burner(mut m: Model, site: Shelter, hot: bool) -> Model {
    let light = if hot { HOT } else { STRIKER };
    m = m
        .cuboid([13., 13., 0.], [23., 23., 17.], IRONWORK)
        .cuboid([12., 12., 16.], [24., 24., 19.], EDGE)
        .cuboid([16., 16., 3.], [23.5, 23.5, 12.], BLACK);
    for a in [17., 20.] {
        m = m.cuboid([23., a, 4.], [24., a + 1.6, 11.], light).cuboid(
            [a, 23., 4.],
            [a + 1.6, 24., 11.],
            light,
        );
    }
    if !hot {
        for (x, y, z) in [
            (12., 23., 11.),
            (15., 23., 14.),
            (21., 21., 9.),
            (22., 14., 8.),
        ] {
            m = m.cuboid([x, y, z], [x + 2., y + 2., 19.], CRYSTAL);
        }
        m = m.cuboid([12., 12., 19.], [24., 24., 21.], plain(SNOW));
    } else {
        m = m.cylinder([18., 18., 19.], 2, 4., 1.5, LIGHT);
    }
    let [x, y, z] = site.stack();
    m.cylinder([x, y, z - 15.], 2, 2.7, 14., IRONWORK)
        .cylinder([x, y, z - 4.], 2, 3.8, 4., EDGE)
        .cylinder([x, y, z], 2, 2.8, 0.6, if hot { HOT } else { BLACK })
}

/// A smith's open-sided forge, unfinished horseshoes, quenching trough and a
/// squat brick flue that can be seen above the roof of the coal shed.
fn forge(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-22., -18., 0.], [1., 17., 23.], BRICK)
        .cuboid([-17., -15., 21.], [-1., 15., 41.], BRICK)
        .cuboid([-14., -10., 40.], [-3., 10., 56.], BRICK)
        .cuboid([0., -13., 12.], [2., 14., 22.], fire)
        .cuboid([-1., -18., 22.], [5., 17., 27.], IRONWORK)
        .cuboid([-21., 17., 7.], [-5., 19., 18.], fire)
        .cuboid([4., -19., 0.], [19., -5., 11.], OAK)
        .cuboid([2., -17., 11.], [22., -8., 16.], EDGE)
        .cuboid([6., -1., 1.], [19., 9., 8.], IRONWORK)
        .cuboid([7., 0., 8.], [18., 8., 9.], ENAMEL)
        .capsule([4., -8., 17.], [18., -3., 12.], 1.3, OAK)
        .cuboid([1., -11., 16.], [7., -6., 21.], IRONWORK);
    for x in [-18., -11.] {
        m = m
            .capsule([x, 19., 31.], [x, 19., 26.], 1.1, COPPER)
            .capsule([x, 19., 26.], [x + 4., 19., 26.], 1.1, COPPER)
            .capsule([x + 4., 19., 26.], [x + 4., 19., 30.], 1.1, COPPER);
    }
    m
}

fn lathe(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-21., -15., 0.], [22., 6., 14.], ENAMEL)
        .cuboid([-22., -16., 14.], [23., 7., 18.], EDGE)
        .cuboid([-21., -14., 18.], [-9., 4., 38.], SLATE)
        .cuboid([10., -14., 18.], [20., 4., 33.], FRAME)
        .cylinder([-10., -4., 28.], 0, 8., 6., IRONWORK)
        .cylinder([-5., -4., 28.], 0, 3.6, 16., fire)
        .cylinder([18., -4., 28.], 0, 6., 5., PAINT)
        .cuboid([-16., 6., 3.], [14., 7., 11.], fire)
        .cuboid([-20., -13., 38.], [-10., -2., 42.], EDGE)
        .capsule([-7., 3., 15.], [-9., 15., 30.], 1.3, IRONWORK)
        .ellipsoid([-9., 15., 30.], [2.6; 3], PAINT);
    for k in 0..5 {
        let x = k as f32 * 6. - 14.;
        m = m.cuboid([x, 7., 4.], [x + 2., 8., 11.], IRONWORK);
    }
    m
}

// Hooks, white coats, and hanging sacks in a refrigerated freight container.
fn larder(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-22., -21., 0.], [21., 12., 33.], SANDSTONE)
        .cuboid([-18., 10., 7.], [17., 13., 30.], fire)
        .cuboid([-23., -22., 33.], [23., 15., 38.], ENAMEL)
        .cuboid([-17., -18., 38.], [-2., -1., 43.], IRONWORK)
        .cuboid([21., -15., 11.], [22., 6., 21.], fire)
        .cuboid([-22., 12., 0.], [-19., 21., 31.], EDGE);
    for i in 0..4 {
        let x = -14. + 8. * i as f32;
        m = m
            .capsule([x, 14., 29.], [x, 14., 23.], 0.9, IRONWORK)
            .ellipsoid(
                [x, 14., 17.],
                [3.3, 3.1, 7.],
                if i == 3 { PAINT } else { BONE },
            )
            .cuboid(
                [22., -14. + i as f32 * 5., 8.],
                [23., -12. + i as f32 * 5., 23.],
                ENAMEL,
            );
    }
    m
}

// One little shunting engine with no track left to travel.
fn engine(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-24., -16., 9.], [23., 15., 14.], PAINT)
        .cuboid([-21., -15., 14.], [-3., 15., 43.], SLATE)
        .cuboid([-18., -16., 28.], [-6., 16., 40.], fire)
        .cuboid([-3., -12., 28.], [-2., 11., 40.], fire)
        .cuboid([-24., -18., 43.], [0., 18., 47.], EDGE)
        .cylinder([-3., 0., 24.], 0, 10., 22., ENAMEL)
        .cylinder([18., 0., 24.], 0, 11., 4., IRONWORK)
        .cylinder([21., 0., 24.], 0, 5., 3., fire)
        .cuboid([17., -13., 4.], [24., 13., 12.], FRAME)
        .cylinder([0., 0., 31.], 2, 5., 6., COPPER)
        .capsule([-20., 15., 7.], [15., 15., 7.], 1., COPPER);
    for y in [-13., 10.] {
        for x in [-15., -1., 12.] {
            m = m
                .cylinder([x, y, 7.], 1, 7., 4., BLACK)
                .cylinder([x, y - 0.8, 7.], 1, 4.7, 5.6, PAINT)
                .cylinder([x, y - 1.6, 7.], 1, 1.8, 7.2, COPPER);
        }
    }
    m
}

// The portable charcoal kiln runs on its own offcuts.
fn kiln(fire: Material) -> Model {
    let mut m = base()
        .cylinder([-4., -4., 0.], 2, 19., 6., BRICK)
        .cylinder([-4., -4., 6.], 2, 17., 26., IRONWORK)
        .cuboid([-12., 9., 8.], [4., 14., 21.], fire)
        .cuboid([10., -9., 10.], [14., 4., 19.], fire)
        .cylinder([-4., -4., 32.], 2, 18., 4., EDGE)
        .cylinder([-4., -4., 36.], 2, 10., 5., IRONWORK)
        .cuboid([-11., 15., 0.], [8., 22., 3.], OAK);
    for z in [7., 22., 29.] {
        m = m.cylinder([-4., -4., z], 2, 17.8, 1.8, COPPER);
    }
    for i in 0..5 {
        let q = -20. + i as f32 * 6.;
        m = m.cylinder([q, 18., 6.], 1, 3.8, 6., BLACK).cylinder(
            [q, 24., 6.],
            1,
            3.,
            0.6,
            plain(WOOD),
        );
    }
    m
}

// Three boxes kept just above freezing. Wax overflows the edges.
fn hives(fire: Material) -> Model {
    let mut m = base();
    for (x, y, n) in [(-11., -11., 4), (10., -10., 2), (-10., 11., 3)] {
        m = m.cuboid([x - 9., y - 9., 0.], [x + 9., y + 9., 6.], BLACK);
        for i in 0..n {
            let z = 6. + i as f32 * 8.;
            m = m
                .cuboid(
                    [x - 8., y - 8., z],
                    [x + 8., y + 8., z + 8.],
                    if i % 2 == 0 { FRAME } else { OAK },
                )
                .cuboid([x - 5., y + 8., z + 2.], [x + 4., y + 9., z + 4.], fire)
                .cuboid([x + 8., y - 4., z + 1.], [x + 9., y + 5., z + 3.], fire)
                .cuboid([x - 9., y + 8., z], [x + 8., y + 11., z + 1.], ENAMEL);
        }
        let z = 6. + n as f32 * 8.;
        m = m
            .cuboid([x - 10., y - 10., z], [x + 10., y + 10., z + 4.], SLATE)
            .cuboid(
                [x - 10., y - 10., z + 4.],
                [x + 10., y + 10., z + 6.],
                plain(SNOW),
            );
    }
    m.cuboid([1., 1., 0.], [12., 12., 8.], OAK)
        .cuboid([3., 3., 8.], [7., 7., 14.], COPPER)
        .cylinder([8., 9., 8.], 2, 3., 6., fire)
}

// A sliding serving hatch. Whoever left last washed the cups but left
// the kettle where it stood.
fn teahouse(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-20., -22., 0.], [18., 10., 35.], OAK)
        .cuboid([-16., 8., 14.], [15., 11., 30.], fire)
        .cuboid([18., -18., 13.], [19., 5., 29.], fire)
        .cuboid([-19., 10., 12.], [17., 20., 16.], BLACK)
        .cuboid([-24., -24., 32.], [23., 17., 36.], EDGE)
        .cuboid([-2., 10., 14.], [1., 12., 30.], BLACK)
        .cylinder([-12., 15., 16.], 2, 4.2, 6., COPPER)
        .capsule([-10., 14., 18.], [-6., 14., 22.], 1., COPPER)
        .capsule([-15., 15., 23.], [-9., 15., 23.], 0.8, BLACK);
    for i in 0..7 {
        let y = -23. + i as f32 * 6.;
        let z = 51. - (3. - i as f32).abs() * 5.;
        m = m
            .cuboid([-22., y, 35.], [21., y + 6., z], OAK)
            .cuboid([-24., y, z], [23., y + 6., z + 2.], PAINT)
            .cuboid([-24., y, z + 2.], [23., y + 6., z + 4.], plain(SNOW));
    }
    for x in [5., 11.] {
        m = m.cylinder([x, 15., 16.], 2, 2., 4., BONE);
    }
    for y in [-14., -8., -2.] {
        m = m.cuboid([18., y, 13.], [20., y + 1.5, 29.], BLACK);
    }
    m
}

// A field kitchen on two wooden runners. Stove, pan and battered ladle.
fn kitchen(fire: Material, hot: bool) -> Model {
    let mut m = base()
        .cuboid([-19., -16., 5.], [17., 12., 17.], ENAMEL)
        .cuboid([-14., 11., 8.], [9., 13., 15.], fire)
        .cuboid([16., -11., 8.], [18., 8., 14.], fire)
        .cylinder([-3., -4., 17.], 2, 12., 11., IRONWORK)
        .cylinder([-3., -4., 28.], 2, 13., 2., EDGE)
        .cylinder([-3., -4., 30.], 2, 11., 1., fire)
        .cuboid([-21., -18., 15.], [-12., -8., 26.], PAINT);
    if !hot {
        m = m
            .capsule([-7., 3., 30.], [8., 11., 39.], 1., OAK)
            .ellipsoid([-7., 3., 30.], [4., 4., 2.], COPPER);
    }
    for y in [-12., 9.] {
        m = m.cuboid([-22., y, 0.], [20., y + 4., 5.], OAK).capsule(
            [20., y + 2., 2.],
            [24., y + 2., 7.],
            2.,
            OAK,
        );
    }
    for x in [-12., -7., -2., 3., 8.] {
        m = m.cuboid([x, 13., 6.], [x + 2., 14., 16.], IRONWORK);
    }
    m
}

// Newsstand under an awning with a rack of the last evening edition.
fn kiosk(fire: Material) -> Model {
    let mut m = base()
        .cuboid([-19., -20., 0.], [15., 10., 36.], PAINT)
        .cuboid([-16., -16., 15.], [16., 11., 31.], fire)
        .cuboid([-22., -23., 35.], [19., 14., 40.], SLATE)
        .cuboid([-21., 10., 13.], [16., 18., 16.], COPPER)
        .cuboid([13., -16., 9.], [21., 11., 12.], OAK)
        .cuboid([-20., -16., 40.], [13., -6., 48.], EDGE)
        .cuboid([-18., -7., 42.], [11., -5., 46.], fire);
    for i in 0..7 {
        let q = -21. + i as f32 * 6.;
        let canvas = if i % 2 == 0 { PAINT } else { BONE };
        m = m.cuboid([q, 11., 30.], [q + 6., 21., 35.], canvas).cuboid(
            [q, 19., 27.],
            [q + 6., 21., 31.],
            canvas,
        );
    }
    for i in 0..4 {
        let x = -18. + i as f32 * 8.;
        m = m
            .cuboid([x, 11., 16.], [x + 7., 17., 19.], plain(PAPER))
            .cuboid([x, 17., 16.], [x + 7., 18., 17.], BLACK)
            .cuboid([17., x + 3., 12.], [20., x + 8., 21.], BONE)
            .cuboid(
                [20., x + 3., 18.],
                [21., x + 8., 20.],
                if i == 1 { PAINT } else { BLACK },
            );
    }
    m
}

// A hot spring that comes up through the ice. Step, folded towel, handrail.
fn baths(water: Material) -> Model {
    let mut m = base()
        .cylinder([-3., -2., 0.], 2, 20., 16., OAK)
        .cylinder([-3., -2., 16.], 2, 21., 3., BLACK)
        .cylinder([-3., -2., 19.], 2, 18.5, 0.7, water)
        .cuboid([-23., -21., 0.], [-10., -9., 26.], BRICK)
        .cuboid([15., -14., 0.], [23., 7., 6.], OAK)
        .cuboid([14., -14., 6.], [19., 7., 11.], BLACK)
        .cuboid([-17., 9., 19.], [-9., 17., 22.], BONE)
        .cuboid([-17., 11., 22.], [-9., 13., 23.], PAINT)
        .capsule([14., -13., 26.], [14., 5., 26.], 1.2, COPPER);
    for y in [-13., 5.] {
        m = m.cylinder([14., y, 8.], 2, 1.3, 18., COPPER);
    }
    for z in [3., 13.] {
        m = m.cylinder([-3., -2., z], 2, 20.8, 1.4, IRONWORK);
    }
    m
}

// Three cuttings under grow lamps. A new pair of leaves unfolds as the
// lights come on.
fn propagator(fire: Material, hot: bool) -> Model {
    let mut m = base()
        .cuboid([-21., -18., 0.], [20., 10., 14.], SANDSTONE)
        .cuboid([-22., -19., 14.], [21., 11., 17.], SLATE)
        .cuboid([-15., 10., 5.], [15., 11., 10.], fire)
        .cuboid([-20., -18., 17.], [20., -12., 44.], ENAMEL)
        .cuboid([-22., -18., 42.], [21., 11., 48.], EDGE)
        .cuboid([-16., -9., 40.], [16., 6., 42.], fire);
    for x in [-13., 0., 13.] {
        m = m
            .cylinder([x, -1., 17.], 2, 6., 6., ENAMEL)
            .cylinder([x, -1., 23.], 2, 4.5, 1.6, COPPER)
            .cylinder([x, -1., 24.], 2, 1., 10., LEAVES)
            .ellipsoid([x + 2., 1., 29.], [3., 1.4, 2.4], LEAVES);
        if hot {
            m = m
                .ellipsoid([x - 2., 0., 32.], [3., 1.8, 2.4], plain(GREEN))
                .capsule([x, -1., 31.], [x, 3., 33.], 1., LEAVES)
                .ellipsoid([x, 3., 33.], [2.5; 3], textured(JADE, Texture::Glowing));
        } else {
            m = m.cylinder([x, -1., 24.], 2, 5.4, 14., FROST);
        }
    }
    m
}

impl Shelter {
    /// Match the lamp to the glass on the working model.
    pub fn glow(self) -> Vec3 {
        let rgb = fittings::glass(self, true).ramp[3];
        let channel = |shift: u32| ((rgb >> shift) & 0xff) as f32 / 255.;
        Vec3::new(channel(16), channel(8), channel(0)).powf(1.8)
    }

    /// Top of the flue, shared by the model and its smoke.
    pub fn stack(self) -> [f32; 3] {
        match self {
            Forge => [-9., -4., 69.],
            Lathe => [-16., -8., 75.],
            ColdRoom => [-10., -9., 55.],
            Shunter => [12., 0., 46.],
            Kiln => [-4., -4., 53.],
            Apiary => [-11., -11., 54.],
            TeaHouse => [-11., -11., 57.],
            Kitchen => [-16., -13., 66.],
            Kiosk => [-12., -11., 59.],
            Baths => [-16., -15., 57.],
            Incubator => [-15., -11., 61.],
        }
    }
}

#[test]
fn starting_a_workshop_brings_a_different_machine_to_life() {
    use std::collections::{HashMap, HashSet};
    let mut models = Vec::new();
    include(&mut models);
    let mut poses = HashMap::<_, HashSet<_>>::new();
    let mut buildings = HashSet::new();
    for (look, model) in models {
        let (image, _) = model.draw();
        let pixels = image.data.unwrap();
        match look {
            Look::Working(kind, _) => {
                assert!(
                    pixels.as_chunks::<4>().0.iter().any(|p| p[3] != 0),
                    "{look:?}"
                );
                poses.entry(kind).or_default().insert(pixels);
            }
            Look::Shelter(_, _) => assert!(buildings.insert(pixels), "{look:?}"),
            _ => unreachable!(),
        }
    }
    assert_eq!(buildings.len(), 22);
    assert_eq!(poses.len(), 11);
    for (kind, frames) in poses {
        assert!(
            frames.len() >= 6,
            "{kind:?} has {} different poses",
            frames.len()
        );
    }
}
