//! Quiet details for places with an open sky. The birds never take a
//! creature slot, mark a target or affect simulation time or the shared RNG.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, Look,
        fliers::{Bird, Wing},
    },
    iso::{Layer, Nudge, Pos},
    player::Player,
    run::Run,
    stops::{AtStop, Stop},
};

/// Feet on a particular roof tile, railing, bone or spar, in model pixels.
fn perches(stop: Stop) -> &'static [(Bird, [f32; 3], bool)] {
    use Bird::*;
    match stop {
        Stop::ColdStore => &[(Raven, [34., 19., 70.], true)],
        Stop::Village => &[
            (Redpoll, [-6., 39., 105.7], false),
            (Redpoll, [19., 41., 101.9], true),
            (Redpoll, [35., 34., 98.1], true),
        ],
        Stop::Glasshouse => &[(Redpoll, [21., 44., 47.], false)],
        Stop::Timber => &[(Raven, [-13., 36., 98.], false)],
        Stop::Lake => &[
            (Gull, [6., 21., 73.], true),
            (Gull, [-20., 21., 73.], false),
        ],
        Stop::Post => &[(Raven, [-10., 40., 45.], false)],
        Stop::Express => &[(Raven, [17., 45., 115.3], false)],
        Stop::Parking => &[(Raven, [30., 28., 150.], true)],
        Stop::Boulevard => &[
            (Raven, [39., 44., 60.], true),
            (Raven, [-24., 44., 60.], false),
        ],
        Stop::IceShelf => &[(Gull, [10., 4., 88.6], true)],
        Stop::Caravan => &[
            (Gull, [24., 36., 56.], true),
            (Gull, [-9., 35., 56.], false),
        ],
        _ => &[],
    }
}

#[derive(Component)]
pub struct Perch {
    bird: Bird,
    right: bool,
    delay: f32,
    origin: Vec3,
    flight: Option<f32>,
    wing: Wing,
}

pub(super) fn install(commands: &mut Commands, art: &Art, stop: Stop, centre: Pos) {
    for (index, &(bird, [x, y, z], right)) in perches(stop).iter().enumerate() {
        let perch = Pos::at(centre.tile + Vec2::new(x, y) / 16., z);
        commands.spawn((
            AtStop,
            Perch {
                bird,
                right,
                delay: 0.125 * index as f32,
                origin: Vec3::new(x / 16., y / 16., z),
                flight: None,
                wing: Wing::Perched,
            },
            perch,
            Layer::NearSide,
            Nudge(3.2),
            art.sprite(Look::Bird(bird, Wing::Perched, right)),
        ));
    }
}

impl Perch {
    /// Steep at first to clear the roof. A few quick strokes, then glide.
    fn aloft(&self, t: f32) -> (Wing, Vec3) {
        let speed = match self.bird {
            Bird::Redpoll => 6.5,
            Bird::Raven => 4.,
            Bird::Gull => 3.4,
        };
        let wing = if t > 1.4 && (t * 0.62).fract() < 0.55 {
            Wing::Glide
        } else {
            [Wing::Up, Wing::Glide, Wing::Down, Wing::Fold][(t * speed * 4.) as usize % 4]
        };
        let sideways = if self.right { 1. } else { -1. };
        let across = sideways * (0.45 * t + 3.3 * t.powi(2) / (0.5 + t));
        let away = (0.42 + self.delay * 4.) * t;
        let lift = (85. + 48. * self.delay) * (1. - (-t * 1.26).exp())
            + 13. * t
            + 1.5 * (std::f32::consts::TAU * speed * t).sin();
        (wing, Vec3::new(across + away, -across + away, lift))
    }
}

pub fn show(
    mut commands: Commands,
    run: Res<Run>,
    art: Res<Art>,
    time: Res<Time>,
    people: Query<(&Player, &Pos), Without<Perch>>,
    mut birds: Query<(Entity, &mut Perch, &mut Pos, &mut Sprite, &mut Anchor)>,
) {
    if birds.is_empty() {
        return;
    }
    let Some(stop) = super::district(&run) else {
        return;
    };
    let Some(square) = crate::stops::districts::square(stop) else {
        return;
    };
    let startled = run.expedition.active
        || (run.tries.overview.is_none()
            && people.iter().any(|(p, at)| {
                if p.aboard || p.tram.is_some() {
                    return false;
                }
                let reach = if p.recoil > 0. {
                    10.
                } else if p.is_dashing() {
                    6.
                } else {
                    3.8
                };
                at.tile.distance_squared(square) < reach * reach
            }));
    for (e, mut perching, mut at, mut sprite, mut anchor) in &mut birds {
        if startled && perching.flight.is_none() {
            perching.flight = Some(-perching.delay);
        }
        let wing = match perching.flight {
            Some(t) if t > 5. => {
                commands.entity(e).try_despawn();
                continue;
            }
            Some(t) => {
                perching.flight = Some(t + time.delta_secs().min(0.1));
                if t < 0. {
                    continue;
                }
                let (state, offset) = perching.aloft(t);
                let place = perching.origin + offset;
                at.tile = square + place.xy();
                at.height = place.z;
                state
            }
            None => {
                let t = (time.elapsed_secs() + perching.delay * 15. + perching.origin.x)
                    .rem_euclid(5.1);
                if (0.14..0.39).contains(&t) || (0.58..0.71).contains(&t) {
                    Wing::Peck
                } else {
                    Wing::Perched
                }
            }
        };
        if perching.wing != wing {
            perching.wing = wing;
            art.repaint(
                Look::Bird(perching.bird, wing, perching.right),
                Color::WHITE,
                &mut sprite,
                &mut anchor,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_perch_has_a_roof_and_a_clear_departure() {
        let mut species = HashSet::new();
        for stop in Stop::ALL {
            for &(bird, [x, y, z], right) in perches(stop) {
                species.insert(bird);
                assert!(crate::stops::districts::square(stop).is_some());
                assert!(x.abs() <= 50. && y.abs() <= 50. && z > 0.);
                let perch = Perch {
                    bird,
                    right,
                    delay: 0.,
                    origin: Vec3::new(x / 16., y / 16., z),
                    flight: None,
                    wing: Wing::Perched,
                };
                assert_eq!(perch.aloft(0.).1, Vec3::ZERO);
                let (_, after) = perch.aloft(1.);
                assert!(after.z > 65.);
                let (_, left) = perch.aloft(5.);
                assert!(left.xy().length() > 19.);
                assert_eq!(left.x > left.y, right);
            }
        }
        assert_eq!(species.len(), 3);
    }
}
