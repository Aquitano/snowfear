//! Street furniture repeats the materials and trades of the surrounding
//! buildings. Keep the bases the size of the old lamp and column footprints.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Street {
    Floodlight,
    Brazier,
    Resin,
    Runway,
    Deco,
    Marquee,
    Survey,
    Ultraviolet,
    Ticket,
    Subway,
    Pharmacy,
    Steam,
    Relay,
    Winch,
}

impl Street {
    pub fn lamp(stop: Stop, alternate: bool) -> Self {
        match stop {
            Stop::Boulevard => Self::Marquee,
            Stop::TowerBlock | Stop::Parking => Self::Deco,
            Stop::Camp if alternate => Self::Floodlight,
            Stop::Express | Stop::Camp | Stop::Post => Self::Runway,
            Stop::Village | Stop::Lake | Stop::Glasshouse | Stop::Timber => Self::Resin,
            Stop::DrillCamp if alternate => Self::Floodlight,
            Stop::IceShelf | Stop::Caravan | Stop::DrillCamp => Self::Survey,
            Stop::Laboratory | Stop::Ward | Stop::Array => Self::Ultraviolet,
            Stop::Halt | Stop::Pit if alternate => Self::Brazier,
            _ => Self::Floodlight,
        }
    }

    pub fn column(stop: Stop) -> Self {
        match stop {
            Stop::Boulevard => Self::Ticket,
            Stop::TowerBlock => Self::Pharmacy,
            Stop::Parking => Self::Subway,
            Stop::Laboratory | Stop::Ward | Stop::Array => Self::Relay,
            Stop::Village | Stop::Timber | Stop::Glasshouse | Stop::Lake => Self::Winch,
            _ => Self::Steam,
        }
    }

    /// The height is that of the light source, not the top of the model.
    pub fn fitting(self) -> (Vec3, f32, f32) {
        use Street::*;
        let amber = Vec3::new(1., 0.55, 0.22);
        let rose = Vec3::new(1., 0.18, 0.21);
        match self {
            Floodlight => (Vec3::new(1., 0.79, 0.54), 65., 111.),
            Brazier => (Vec3::new(1., 0.29, 0.07), 23., 66.),
            Resin => (amber, 38., 84.),
            Runway => (amber, 25., 63.),
            Deco => (Vec3::new(1., 0.69, 0.54), 52., 93.),
            Marquee => (rose, 46., 74.),
            Survey => (amber, 31., 73.),
            Ultraviolet => (Vec3::new(0.56, 0.68, 1.), 55., 92.),
            Ticket => (amber, 31., 63.),
            Subway => (rose, 41., 72.),
            Pharmacy => (Vec3::new(0.31, 1., 0.72), 36., 68.),
            Steam => (Vec3::new(1., 0.29, 0.08), 33., 52.),
            Relay => (Vec3::new(0.52, 0.31, 1.), 39., 61.),
            Winch => (amber, 29., 48.),
        }
    }
}

pub(super) fn include(models: &mut Vec<(Look, Model)>) {
    use Street::*;
    for part in [
        Floodlight,
        Brazier,
        Resin,
        Runway,
        Deco,
        Marquee,
        Survey,
        Ultraviolet,
        Ticket,
        Subway,
        Pharmacy,
        Steam,
        Relay,
        Winch,
    ] {
        let model = match part {
            Ticket | Subway | Pharmacy => sign(part),
            Steam | Relay | Winch => column(part),
            _ => lamp(part),
        };
        models.push((Look::Street(part), model));
    }
}

fn lamp(part: Street) -> Model {
    use Street::*;
    let red = textured(FLARE, Texture::Glowing);
    let blue = textured(COLD_LIGHT, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [6., 6.])
        .cuboid([-4., -4., 0.], [4., 4., 4.], IRONWORK)
        .cuboid([-3., -3., 4.], [3., 3., 9.], EDGE);
    match part {
        Floodlight => {
            m = m
                .cuboid([-2., -2., 9.], [2., 2., 64.], IRONWORK)
                .cuboid([-15., -4., 59.], [15., 3., 71.], SLATE)
                .cuboid([-16., -5., 71.], [16., 5., 73.], EDGE)
                .cuboid([-3., -3., 13.], [3., 3., 20.], FRAME);
            for x in [-10., 0., 10.] {
                m = m.cuboid([x - 3.5, 2., 61.], [x + 3.5, 4., 69.], LIGHT);
            }
            for side in [-1., 1.] {
                m = m.capsule([0., 0., 45.], [side * 12., 0., 59.], 1., IRONWORK);
            }
        }
        Brazier => {
            m = m
                .cuboid([-4., -4., 8.], [4., 4., 15.], FRAME)
                .cuboid([-5., -5., 15.], [5., 5., 17.], IRONWORK)
                .cuboid([-4., -4., 17.], [4., 4., 27.], HOT)
                .cuboid([-6., -6., 27.], [6., 6., 29.], IRONWORK);
            for z in [19., 23.] {
                m = m.cuboid([-5., -5., z], [5., 5., z + 1.1], COPPER);
            }
        }
        Resin => {
            m = m
                .cuboid([-3., -3., 7.], [3., 3., 33.], OAK)
                .cuboid([-3.5, -3.5, 24.], [3.5, 3.5, 27.], COPPER)
                .cuboid([-5., -5., 31.], [5., 5., 33.], IRONWORK)
                .cuboid([-4., -4., 33.], [4., 4., 43.], LIGHT)
                .cuboid([-6., -6., 43.], [6., 6., 46.], OAK)
                .cuboid([-6., -6., 46.], [6., 6., 48.], plain(SNOW));
            for x in [-4., 4.] {
                for y in [-4., 4.] {
                    m = m.cuboid([x - 0.7, y - 0.7, 33.], [x + 0.7, y + 0.7, 43.], COPPER);
                }
            }
        }
        Runway => {
            m = m
                .cylinder([0., 0., 8.], 2, 2., 14., PAINT)
                .cylinder([0., 0., 13.], 2, 2.2, 4., plain(PAPER))
                .cuboid([-7., -4., 20.], [7., 4., 23.], IRONWORK)
                .cuboid([-6., -3., 23.], [6., 3., 28.], LIGHT)
                .cuboid([-7., -4., 28.], [7., 4., 30.], EDGE);
        }
        Deco | Marquee => {
            let z = if part == Deco { 52. } else { 46. };
            let glass = if part == Deco { LIGHT } else { red };
            m = m
                .cuboid([-2., -2., 7.], [2., 2., z + 12.], SLATE)
                .cuboid([-4., -4., z - 10.], [4., 4., z + 10.], glass)
                .cuboid([-5., -5., z + 10.], [5., 5., z + 12.], COPPER)
                .cuboid([-3., -3., z + 12.], [3., 3., z + 17.], EDGE);
            for r in [-4., 4.] {
                m = m
                    .cuboid([r - 0.65, 3., z - 13.], [r + 0.65, 5., z + 10.], COPPER)
                    .cuboid([3., r - 0.65, z - 13.], [5., r + 0.65, z + 10.], COPPER);
            }
            for h in [z - 11., z - 7., z + 6.] {
                m = m.cuboid([-5., -5., h], [5., 5., h + 1.4], IRONWORK);
            }
        }
        Survey => {
            m = m
                .cylinder([0., 0., 6.], 2, 1.5, 51., PAINT)
                .cuboid([-4., -4., 27.], [4., 4., 36.], LIGHT)
                .cuboid([-5., -5., 36.], [5., 5., 38.], IRONWORK);
            for i in 0..5 {
                let x = i as f32 * -4.;
                m = m.cuboid(
                    [x - 4., -1., 42. + i as f32 * 1.4],
                    [x, 1., 56. - i as f32],
                    if i == 1 { plain(PAPER) } else { PAINT },
                );
            }
        }
        Ultraviolet => {
            m = m
                .cuboid([-2., -3., 9.], [2., 3., 48.], SLATE)
                .cuboid([-9., -3., 46.], [9., 3., 50.], IRONWORK)
                .cuboid([-2., -3., 15.], [2.4, 3.5, 18.], blue);
            for x in [-7., 7.] {
                m = m
                    .cuboid([x - 2., -2., 50.], [x + 2., 2., 62.], blue)
                    .cuboid([x - 2.5, -3., 62.], [x + 2.5, 3., 65.], EDGE);
            }
        }
        _ => unreachable!(),
    }
    m
}

fn sign(part: Street) -> Model {
    let gold = textured(LEMON, Texture::Glowing);
    let rose = textured(FLARE, Texture::Glowing);
    let cross = textured(JADE, Texture::Glowing);
    let mut m = Model::new()
        .shadow([0., 0.], [8., 8.])
        .cuboid([-7., -7., 0.], [7., 7., 6.], SANDSTONE)
        .cuboid([-5., -5., 6.], [5., 5., 17.], SLATE)
        .cuboid([-6., -6., 14.], [6., 6., 17.], COPPER);
    match part {
        Street::Ticket => {
            // A perforated cinema ticket on a ruby enamel frame.
            m = m
                .cuboid([-6., -6., 17.], [6., 6., 47.], PAINT)
                .cuboid([-7., -7., 47.], [7., 7., 51.], EDGE)
                .cuboid([-5., -5., 51.], [5., 5., 53.], PAINT)
                .cuboid([-5., 5., 22.], [5., 7., 42.], LIGHT)
                .cuboid([5., -5., 22.], [7., 5., 42.], LIGHT)
                .cuboid([-6., -6., 17.], [6., 6., 19.], gold);
            for z in [23., 28., 39.] {
                m = m.cuboid([-4., 7., z], [4., 8., z + 1.4], PAINT).cuboid(
                    [7., -4., z],
                    [8., 4., z + 1.4],
                    PAINT,
                );
            }
            for w in [-5., 5.] {
                m = m.cylinder([w, 6., 28.], 1, 2., 2.4, PAINT).cylinder(
                    [6., w, 28.],
                    0,
                    2.,
                    2.4,
                    PAINT,
                );
            }
            for r in [-1., 1.] {
                m = m
                    .capsule([0., 7., 33. + r * 2.7], [r * 3., 7., 33.], 0.9, IRONWORK)
                    .capsule([0., 7., 33. - r * 2.7], [r * 3., 7., 33.], 0.9, IRONWORK);
            }
        }
        Street::Subway => {
            m = m
                .cuboid([-3., -3., 16.], [3., 3., 39.], IRONWORK)
                .cuboid([-9., -5., 29.], [9., 5., 53.], SLATE)
                .cuboid([-10., -6., 53.], [10., 6., 55.], EDGE)
                .cuboid([-9., -6., 32.], [9., 6., 34.], LIGHT)
                .cuboid([-9., -6., 49.], [9., 6., 51.], rose)
                .cuboid([8., -3., 38.], [10., 3., 46.], rose);
            for h in [42., 47.] {
                for r in [-1., 1.] {
                    m = m.capsule([0., 6., h], [r * 5., 6., h - 4.], 1.15, rose);
                }
            }
        }
        Street::Pharmacy => {
            m = m
                .cuboid([-3., -3., 16.], [3., 3., 36.], SLATE)
                .cuboid([-11., -4., 26.], [11., 4., 48.], IRONWORK)
                .cuboid([-12., -5., 48.], [12., 5., 50.], EDGE)
                .cuboid([-3., 3., 29.], [3., 5., 45.], cross)
                .cuboid([-8., 3., 34.], [8., 5., 40.], cross)
                .cuboid([10., -3., 26.], [12., 3., 48.], cross)
                .cuboid([-6., -6., 18.], [6., 6., 20.], cross);
        }
        _ => unreachable!(),
    }
    m
}

fn column(part: Street) -> Model {
    let mut m =
        Model::new()
            .shadow([0., 0.], [8., 8.])
            .cuboid([-7., -7., 0.], [7., 7., 8.], SANDSTONE);
    match part {
        Street::Steam => {
            for (x, y, h) in [(-3., -3., 48.), (3., -2., 34.), (0., 3., 40.)] {
                m = m
                    .cylinder([x, y, 7.], 2, 2.8, h, IRONWORK)
                    .cylinder([x, y, 7. + h], 2, 3.2, 2., EDGE)
                    .cylinder([x, y, 9. + h], 2, 2., 0.6, plain(COAL));
            }
            for z in [12., 29.] {
                m = m.cuboid([-6., -6., z], [6., 6., z + 4.], FRAME);
            }
            m = m.cuboid([-6., 4., 33.], [6., 6., 36.], HOT);
        }
        Street::Relay => {
            let beam = textured(VIOLET, Texture::Glowing);
            m = m
                .cuboid([-5., -5., 8.], [5., 5., 29.], SLATE)
                .cuboid([-6., -6., 19.], [6., 6., 22.], beam)
                .cylinder([0., 0., 29.], 2, 2., 21., beam)
                .cuboid([-6., -6., 50.], [6., 6., 54.], EDGE)
                .cuboid([-1., -1., 54.], [1., 1., 68.], COPPER);
            for z in [27., 34., 41., 48.] {
                m = m.cylinder([0., 0., z], 2, 6.5, 2., IRONWORK);
            }
        }
        Street::Winch => {
            for x in [-5., 5.] {
                m = m.cuboid([x - 2., -4., 6.], [x + 2., 4., 34.], OAK);
            }
            m = m
                .cuboid([-7., -5., 30.], [7., 5., 35.], EDGE)
                .cylinder([-8., 0., 23.], 0, 5., 16., COPPER)
                .cylinder([8., 0., 23.], 0, 3., 1.8, PAINT)
                .cuboid([-3., 4., 26.], [3., 6., 30.], LIGHT);
        }
        _ => unreachable!(),
    }
    m
}
