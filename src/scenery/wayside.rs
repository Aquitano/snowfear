//! The first stretch of a new land. Leave a quiet gap on the near side
//! and frame one moving subject in the windows of the train.

use super::*;
use crate::{
    lamps::{Soft, Spotlight},
    sky::daylight,
};

#[derive(Component)]
pub struct Moving {
    land: Land,
    phase: f32,
}

fn colour(land: Land) -> Vec3 {
    match land {
        Land::Works => Vec3::new(1., 0.27, 0.07),
        Land::Woods => Vec3::new(1., 0.65, 0.25),
        Land::Waste => Vec3::new(1., 0.57, 0.16),
        Land::City => Vec3::new(1., 0.18, 0.42),
        Land::Ice => Vec3::new(0.26, 0.75, 1.),
        Land::Institute => Vec3::new(0.58, 0.31, 1.),
    }
}

pub(super) fn fill(land: Land, things: &mut Things) -> f32 {
    use Land::*;
    let (x, y, z) = match land {
        Works => (-6., 15., 49.),
        Woods => (-7.5, 17., 90.),
        Waste => (-6., 14., 21.),
        City => (-5.75, 16., 33.),
        Ice => (-6., 18., 46.),
        Institute => (-5.5, 16., 58.),
    };
    let tint = colour(land);
    things.0.push(Thing {
        glow: Some(
            Glow::new(
                tint.lerp(Vec3::ONE, 0.12),
                144.,
                if land == Woods { 1.8 } else { 0.95 },
            )
            .lifted(z)
            .flickers(0.055)
            .halo(25., 0.34, z),
        ),
        ..Thing::new(Look::Wayside(land), x, y)
    });
    let moving = |dx: f32, dy: f32, h: f32| Thing {
        at: Pos::new(x + dx / 16., y + dy / 16., h),
        // The rotor, cab and sign belong on the front of the same sprite.
        nudge: if land == Woods {
            0.
        } else {
            0.25 - (dx + dy) / 16.
        },
        glow: (land != Woods).then(|| Glow::new(tint, 152., 1.4).halo(23., 0.34, 0.)),
        ..Thing::new(Look::Alongside(land, 0), x, y)
    };
    match land {
        Works => {
            things.0.push(moving(33., 0., 14.));
            things.row(Look::Trade(land), -5.25, [8., 22., 24.75]);
            things.row(Look::Rubble, -9.6, [5., 13., 20.]);
            things.0.extend(container(1, -6., 3.5));
            things.put(Look::BrokenPost, -4.5, 27.);
        }
        Woods => {
            for (dx, dy) in [(42., -69.), (63., -21.), (48., 38.)] {
                things.0.push(moving(dx, dy, 0.));
            }
            for (i, (a, b)) in [
                (-6., 3.),
                (-8., 4.),
                (-10., 7.),
                (-7.75, 9.),
                (-11., 13.),
                (-12., 15.),
                (-11., 20.),
                (-10., 22.),
                (-12., 24.),
                (-6., 26.),
                (-7., 29.),
                (-10., 31.),
            ]
            .into_iter()
            .enumerate()
            {
                things.put(Look::Tree([7, 0, 11, 6, 2, 10, 5, 8, 2, 4, 0, 9][i]), a, b);
            }
            things.put(Look::Trade(land), -6.75, 12.5);
        }
        Waste => {
            things.0.push(moving(25., 0., 105.));
            things.put(Look::Trade(land), -5., 17.);
            things.put(Look::BrokenPost, -4.75, 21.);
            things.row(Look::Drift { large: true }, -7.2, [4., 10., 20., 24.]);
            things.row(Look::Barriers, -10., [7., 14., 22.]);
        }
        City => {
            things.0.push(moving(11., 0., 88.));
            things.put(Look::Vehicle, -5.7, 8.);
            things.put(Look::Bus, -6.5, 25.);
            things.row(Look::JunctionBox(land), -4.25, [5., 22.]);
            things.row(Look::StreetLamp, -4.7, [5.75, 26.5]);
        }
        Ice => {
            things.0.push(moving(0., -10., 100.));
            things.row(Look::Frozen(Frozen::Ridge(0)), -11., [8., 18., 28.]);
            things.put(Look::Frozen(Frozen::Spire(1)), -8., 5.);
            things.put(Look::Frozen(Frozen::Shelf(1)), -4.6, 27.5);
        }
        Institute => {
            things.0.push(moving(0., 0., 39.));
            for y in [6., 9., 23., 26.] {
                things.0.push(warning_fence(-4.3, y));
            }
            things.row(Look::Trade(land), -7.5, [6.5, 25.5]);
            things.row(Look::JunctionBox(land), -9., [11., 14., 18., 21.]);
        }
    }
    y * 2.
}

/// A light moving with a sprite also moves in the first-person view. There
/// is no clock or random number shared with combat or map generation.
pub(super) fn equip(entity: &mut EntityCommands, look: Look, pos: Pos) {
    if let Look::Alongside(land, _) = look {
        entity.insert((
            Moving {
                land,
                phase: pos.tile.y.rem_euclid(1.),
            },
            Soft,
        ));
        if land == Land::Ice {
            entity.insert(Spotlight {
                axis: Vec3::new(90., 0., -100.),
                radius: 35.,
            });
        }
    }
}

pub fn show(
    run: Res<Run>,
    time: Res<Time>,
    motion: Res<Motion>,
    art: Res<Art>,
    mut items: Query<(
        &mut Moving,
        &mut Pos,
        &mut Sprite,
        &mut Anchor,
        Option<&mut Glow>,
        Option<&mut Spotlight>,
    )>,
) {
    use Land::*;
    for (mut part, mut pos, mut sprite, mut anchor, lamp, spot) in &mut items {
        let land = part.land;
        let dt = time.delta_secs();
        let hz = match land {
            Works => 16.,
            Woods => 12.,
            Waste => 8.,
            City => 11.,
            Ice => 0.,
            Institute => 18.,
        };
        let advancing = land != Woods || motion.speed > 0.;
        if advancing {
            part.phase += dt;
        }
        let t = part.phase;
        let frame = ((t * hz) % 8.) as u8;
        art.repaint(
            Look::Alongside(land, frame),
            Color::WHITE,
            &mut sprite,
            &mut anchor,
        );
        // Keep pace for a short stretch. Reduce the gain when the train
        // slows so a stationary train cannot leave an animal stuck forever.
        if land == Woods {
            let from = pos.tile.y;
            let share = ((34. - (from - 6.).abs()) / 14.).clamp(0., 1.);
            pos.tile.y -= motion.moved * 0.52 * share;
            continue;
        }
        let Some(mut lamp) = lamp else { continue };
        let night = 1. - daylight(run.hour);
        lamp.power = (1. + night * 0.42)
            * match land {
                Works => 1.6 + 0.38 * (12. * t).sin(),
                Waste => 0.74 + 0.62 * (t * 3.).sin().max(0.),
                City => 1.42 + 0.19 * (8.7 * t).sin(),
                Ice => {
                    pos.height = 97. + 9. * (t * 1.6).sin();
                    if let Some(mut beam) = spot {
                        beam.axis = Vec3::new(69., 88. * (t * 1.17).sin(), -pos.height);
                    }
                    2.
                }
                Institute => {
                    pos.height = 39. + 12. * (4. * (t * 1.9).sin().abs()).round();
                    1.5 + 0.6 * (t * 19.).cos()
                }
                Woods => unreachable!(),
            };
        if let Some(ref mut halo) = lamp.halo {
            halo.power = if land == Institute { 0.72 } else { 0.32 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_land_opens_with_its_own_sight_clear_of_the_line() {
        for land in Land::ALL {
            let mut things = Things::default();
            let length = fill(land, &mut things);
            assert!(
                things
                    .0
                    .iter()
                    .any(|thing| thing.look == Look::Wayside(land))
            );
            assert!(
                things
                    .0
                    .iter()
                    .any(|thing| thing.look == Look::Alongside(land, 0))
            );
            for item in things.0 {
                assert!(
                    item.at.tile.x < -2. && (0.0..length).contains(&item.at.tile.y),
                    "{land:?} {:?}",
                    item.look
                );
            }
        }
    }
}
