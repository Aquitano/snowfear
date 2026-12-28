//! The time of day, counted in hours since the midnight before the run began.

use bevy::math::{FloatExt, Vec3};

/// 0 at night, 1 in full daylight. The winter sun is up for about eight hours.
pub fn daylight(hour: f32) -> f32 {
    let ease = |from: f32, to: f32, at: f32| {
        let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let hour = hour.rem_euclid(24.0);
    ease(7.0, 9.5, hour) * (1.0 - ease(15.0, 17.5, hour))
}

/// Visible for a stretch of the long winter night, after the last twilight
/// and before the first light. Blowing snow hides even the brightest curtain.
pub fn aurora(hour: f32, storm: f32) -> f32 {
    let midnight = (hour + 12.).rem_euclid(24.) - 12.;
    let clear = 1. - storm.clamp(0., 1.);
    let night = ((6.25 - midnight.abs()) / 2.25).clamp(0., 1.);
    night * night * (3. - 2. * night) * clear * clear
}

/// The light that comes from above at one moment.
#[derive(Clone, Copy, Default)]
pub struct Sky {
    /// Reaches everything under the open sky, from all sides.
    pub fill: Vec3,
    /// The sun or the moon. Casts shadows.
    pub beam: Vec3,
    /// Direction to the sun or moon: along the tile axes, and up.
    pub from: Vec3,
    /// How much of the beam a passing cloud holds back, 0 to 1. `clouded` turns it into `fill`.
    behind_cloud: f32,
}

const fn sky(fill: [f32; 3], beam: [f32; 3], from: [f32; 3]) -> Sky {
    Sky {
        fill: Vec3::from_array(fill),
        beam: Vec3::from_array(beam),
        from: Vec3::from_array(from),
        behind_cloud: 0.0,
    }
}

const fn hidden(fill: [f32; 3], beam: [f32; 3], from: [f32; 3]) -> Sky {
    Sky {
        behind_cloud: 1.0,
        ..sky(fill, beam, from)
    }
}

/// The share of the beam that still comes through a passing cloud, from all sides.
const THROUGH_CLOUD: f32 = 0.54;

const NIGHT: Sky = sky([0.028, 0.042, 0.085], [0.07, 0.105, 0.18], MOON);
const NO_BEAM: [f32; 3] = [0.0; 3];

/// Where the light comes from. The sun is low, comes up over the front of the train and goes down
/// behind its end.
const MOON: [f32; 3] = [-0.42, -0.91, 0.8];
const DAWN: [f32; 3] = [-0.2, -0.98, 0.34];
const MORNING: [f32; 3] = [-0.42, -0.91, 0.68];
const AFTERNOON: [f32; 3] = [-0.6, 0.8, 0.75];
const DUSK: [f32; 3] = [-0.18, 0.98, 0.3];

/// The sky at certain hours. In between the light changes evenly, but the sun and the moon stand
/// still while they shine. They only move on below the horizon or behind a cloud, which lets about as
/// much light through, but from all sides. If not, every shadow outside would jump by a pixel or two
/// all day.
const SKIES: [(f32, Sky); 18] = [
    (0.0, NIGHT),
    (6.0, NIGHT),
    (6.6, sky([0.06, 0.09, 0.14], NO_BEAM, DAWN)),
    (7.8, sky([0.13, 0.19, 0.22], [0.50, 0.41, 0.24], DAWN)),
    (8.3, sky([0.16, 0.22, 0.28], [0.50, 0.42, 0.27], DAWN)),
    (8.6, hidden([0.17, 0.24, 0.31], [0.50, 0.42, 0.28], MORNING)),
    (9.0, sky([0.19, 0.27, 0.36], [0.49, 0.43, 0.30], MORNING)),
    (10.4, sky([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], MORNING)),
    (12.2, sky([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], MORNING)),
    (
        12.6,
        hidden([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], AFTERNOON),
    ),
    (13.1, sky([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], AFTERNOON)),
    (14.8, sky([0.17, 0.20, 0.32], [0.70, 0.39, 0.22], AFTERNOON)),
    (15.2, hidden([0.15, 0.17, 0.29], [0.77, 0.37, 0.18], DUSK)),
    (15.8, sky([0.13, 0.12, 0.24], [0.88, 0.35, 0.13], DUSK)),
    (16.2, sky([0.12, 0.10, 0.22], [0.92, 0.34, 0.11], DUSK)),
    (17.4, sky([0.07, 0.07, 0.16], NO_BEAM, MOON)),
    (18.6, NIGHT),
    (24.0, NIGHT),
];

impl Sky {
    pub fn at(hour: f32) -> Self {
        let hour = hour.rem_euclid(24.0);
        let next = SKIES.partition_point(|(from, _)| *from <= hour);
        let [(from, before), (to, after)] = [next - 1, next].map(|index| SKIES[index]);
        before.mixed(after, f32::inverse_lerp(from, to, hour))
    }

    fn mixed(self, other: Self, share: f32) -> Self {
        Self {
            fill: self.fill.lerp(other.fill, share),
            beam: self.beam.lerp(other.beam, share),
            from: self.from,
            behind_cloud: self.behind_cloud.lerp(other.behind_cloud, share),
        }
    }

    /// Cloud and blown snow, 0 to 1, swallow the beam and most of the rest.
    pub fn clouded(self, storm: f32) -> Self {
        let grey = Vec3::splat(self.fill.element_sum() / 3.0);
        let held_back = self.beam * self.behind_cloud;
        let beam = self.beam - held_back;
        let clear = Self {
            fill: self.fill + held_back * THROUGH_CLOUD,
            beam,
            behind_cloud: 0.0,
            ..self
        };
        // Behind a storm it makes no difference whether another cloud is in front of the sun.
        let covered = Self {
            fill: self.fill.lerp(grey, 0.4) * 0.72 + held_back * 0.08,
            beam: beam * 0.08,
            ..clear
        };
        clear.mixed(covered, storm)
    }

    pub fn dimmed(self, share: f32) -> Self {
        Self {
            fill: self.fill * share,
            beam: self.beam * share,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn northern_lights_clear_before_dawn_and_disappear_in_storms() {
        for hour in -24..=72 {
            let at = hour as f32;
            assert_eq!(aurora(at, 1.), 0.);
            assert_eq!(aurora(at, 0.), aurora(at + 24., 0.));
            if daylight(at) > 0. {
                assert_eq!(aurora(at, 0.), 0.);
            }
        }
        assert_eq!(aurora(48., 0.), 1.);
        assert!(aurora(5., 0.) > aurora(5., 0.5));
    }

    #[test]
    fn the_sun_and_the_moon_stand_still_while_they_shine() {
        let mut before = Sky::at(0.0).clouded(0.0);
        for minute in 1..=24 * 60 {
            let now = Sky::at(minute as f32 / 60.0).clouded(0.0);
            let shines = before.beam.max_element().min(now.beam.max_element()) > 0.05;
            assert!(!shines || now.from == before.from, "at minute {minute}");
            before = now;
        }
    }

    #[test]
    fn a_storm_does_not_light_up_when_the_sun_moves_on() {
        let light = |hour: f32| {
            let sky = Sky::at(hour).clouded(1.0);
            (sky.fill + sky.beam).element_sum()
        };
        for [(before, _), (hour, sky), (after, _)] in SKIES.array_windows() {
            if sky.behind_cloud > 0.0 {
                assert!(light(*hour) < light(*before).max(light(*after)) * 1.02);
            }
        }
    }
}
