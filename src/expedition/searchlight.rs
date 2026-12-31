//! The light on the snow is part of the encounter. Advance the fittings on
//! the shared clock, so a crew with different frame rates sees the same sweep.

use bevy::{
    math::ops::{cos, sin},
    prelude::*,
    sprite::Anchor,
};

use crate::{
    art::{Art, Look},
    ground::Ground,
    iso::{Layer, Pos},
    run::Run,
    steps::{PER_SECOND, SECONDS},
    stops::{AtStop, Stop, districts},
    strangers::Stranger,
};

#[derive(Default, Debug)]
pub struct Sweep {
    ticks: u32,
}

/// Model pixels relative to the foot of the building.
#[derive(Clone, Copy, Debug)]
pub(super) struct Beam {
    pub source: Vec3,
    pub target: Vec2,
    pub radius: f32,
}

impl Sweep {
    pub fn advance(&mut self, dt: f32) {
        if dt > 0. {
            self.ticks = self.ticks.wrapping_add(1);
        }
    }

    pub fn seconds(&self) -> f32 {
        self.ticks as f32 * SECONDS
    }

    pub fn pulse(&self) -> bool {
        self.ticks.is_multiple_of(PER_SECOND / 4)
    }
}

pub(super) fn aimed_at(stop: Stop, t: f32) -> Option<Beam> {
    let (source, target, radius) = match stop {
        Stop::Post => {
            let d = Vec2::new(cos(t * 0.41), sin(t * 0.41));
            ((d * 18.).extend(135.), d * 143., 43.)
        }
        // Keep the projection on the open film strip, between the two rows of streetlights.
        Stop::Boulevard => (
            Vec3::new(0., 52., 56.),
            Vec2::new(65. * sin(t * 0.76), 96.),
            26.,
        ),
        Stop::Array => (
            Vec3::new(15., 36., 133.),
            Vec2::new(cos(t * 0.55) * 94., 135. + sin(t * 0.48) * 14.),
            26.,
        ),
        Stop::Signals => (
            Vec3::new(48., 9., 127.),
            Vec2::new(55., 45. + sin(t * 0.47) * 87.),
            31.,
        ),
        _ => return None,
    };
    Some(Beam {
        source,
        target,
        radius,
    })
}

impl Beam {
    fn pool(self, origin: Vec2) -> Vec2 {
        origin + self.target / 16.
    }

    /// The bright part of the pool. Check low obstacles from the pool to
    /// the feet, not from the blocked centre of the structure.
    pub fn reaches(self, ground: &Ground, origin: Vec2, at: Vec2) -> bool {
        let pool = self.pool(origin);
        let radius = self.radius * 0.86 / 16.;
        at.distance_squared(pool) <= radius * radius && ground.is_clear(pool, at)
    }

    pub fn catches(
        self,
        stop: Stop,
        ground: &Ground,
        origin: Vec2,
        at: Vec2,
        enemy: &mut Stranger,
    ) {
        if enemy.aboard || !enemy.can_be_hurt() || enemy.is_boss() || enemy.is_asleep() {
            return;
        }
        match stop {
            Stop::Boulevard if enemy.can_be_called() => {
                let light = self.pool(origin);
                if light.distance_squared(at) < 64. && ground.is_clear(light, at) {
                    enemy.call_to(light, 0.62);
                }
            }
            Stop::Signals if enemy.is_steady() && self.reaches(ground, origin, at) => {
                enemy.stagger(0.82);
            }
            Stop::Array if self.reaches(ground, origin, at) => enemy.chill(4.0),
            _ => {}
        }
    }
}

#[derive(Component)]
pub struct Projection;

pub(super) fn start_film(commands: &mut Commands, art: &Art, origin: Vec2, beam: Beam) {
    commands.spawn((
        AtStop,
        Projection,
        Pos::at(beam.pool(origin), 0.5),
        Layer::NearSide,
        art.sprite(Look::Skater(0, true)),
    ));
}

pub fn project(
    run: Res<Run>,
    art: Res<Art>,
    mut image: Query<(&mut Pos, &mut Sprite, &mut Anchor), With<Projection>>,
) {
    let Some(Stop::Boulevard) = super::district(&run) else {
        return;
    };
    let t = run.expedition.sweep.seconds();
    for (mut at, mut sprite, mut anchor) in &mut image {
        let centre = districts::square(Stop::Boulevard).unwrap();
        let beam = aimed_at(Stop::Boulevard, t).unwrap();
        at.tile = beam.pool(centre);
        let forward = cos(t * 0.76) > 0.;
        let stride = ((t * 9.) as u32 % 8) as u8;
        let flicker = 0.89 + 0.05 * (t * 12.).sin() + 0.04 * (t * 19.).sin();
        art.repaint(
            Look::Skater(stride, forward),
            Color::srgba(1., 0.96, 0.84, flicker),
            &mut sprite,
            &mut anchor,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strangers::{Breed, new_stranger};

    #[test]
    fn the_sweep_uses_steps_and_stops_with_the_game() {
        let mut clock = Sweep::default();
        for _ in 0..PER_SECOND / 4 {
            clock.advance(SECONDS);
        }
        let before = clock.seconds();
        assert_eq!(before, 0.25);
        assert!(clock.pulse());
        clock.advance(0.);
        assert_eq!(before, clock.seconds());
        clock.advance(SECONDS);
        assert!(!clock.pulse());
    }

    #[test]
    fn the_green_signal_only_stuns_people_in_the_open() {
        let origin = Vec2::new(30., 12.);
        let beam = aimed_at(Stop::Signals, 0.).unwrap();
        let tile = beam.pool(origin) + Vec2::X * 0.85;
        let mut ground = Ground::default();
        let mut walker = new_stranger(Breed::Walker, false).hunt_at_once();
        let far = origin + Vec2::X * 10.;
        beam.catches(Stop::Signals, &ground, origin, far, &mut walker);
        assert!(walker.is_steady());
        ground.cover.insert(beam.pool(origin).floor().as_ivec2());
        beam.catches(Stop::Signals, &ground, origin, tile, &mut walker);
        assert!(walker.is_steady());
        ground.cover.clear();
        beam.catches(Stop::Signals, &ground, origin, tile, &mut walker);
        assert!(!walker.is_steady());
    }

    #[test]
    fn the_picture_calls_audience_members_on_the_right_side_of_the_screen() {
        let origin = Vec2::new(29., 11.);
        let beam = aimed_at(Stop::Boulevard, 4.).unwrap();
        let mut ground = Ground::default();
        let mut walker = new_stranger(Breed::Walker, false).hunt_at_once();
        let tile = beam.pool(origin) + Vec2::Y * 4.;
        ground
            .cover
            .insert((tile - Vec2::Y * 2.).floor().as_ivec2());
        beam.catches(Stop::Boulevard, &ground, origin, tile, &mut walker);
        assert!(walker.take_call().is_none());
        ground.cover.clear();
        beam.catches(Stop::Boulevard, &ground, origin, tile, &mut walker);
        assert_eq!(walker.take_call(), Some(beam.pool(origin)));
    }
}
