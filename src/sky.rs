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

/// What a clock shows, as "14:20".
pub fn clock(hour: f32) -> String {
    let minutes = (hour.rem_euclid(24.0) * 6.0) as u32 * 10;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

/// The part of the day in one word.
pub fn part_of_day(hour: f32) -> &'static str {
    match (daylight(hour), hour.rem_euclid(24.0) < 12.0) {
        (0.7.., _) => "day",
        (0.05.., true) => "dawn",
        (0.05.., false) => "dusk",
        _ => "night",
    }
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
}

const fn sky(fill: [f32; 3], beam: [f32; 3], from: [f32; 3]) -> Sky {
    Sky {
        fill: Vec3::from_array(fill),
        beam: Vec3::from_array(beam),
        from: Vec3::from_array(from),
    }
}

const NIGHT: Sky = sky(
    [0.028, 0.042, 0.085],
    [0.07, 0.105, 0.18],
    [-0.42, -0.91, 0.8],
);
const NO_BEAM: [f32; 3] = [0.0; 3];

/// The sky at certain hours. In between it changes evenly. The sun stays low, comes up over the
/// front of the train and goes down behind its end. It never stands level with the slopes of the
/// roofs for long, where every rounded pixel would throw a shadow.
const SKIES: [(f32, Sky); 12] = [
    (0.0, NIGHT),
    (6.0, NIGHT),
    (6.6, sky([0.06, 0.09, 0.14], NO_BEAM, [-0.2, -0.98, 0.2])),
    (
        7.8,
        sky([0.13, 0.19, 0.22], [0.50, 0.41, 0.24], [-0.2, -0.98, 0.34]),
    ),
    (
        9.2,
        sky([0.19, 0.27, 0.36], [0.49, 0.43, 0.30], [-0.42, -0.91, 0.68]),
    ),
    (
        10.4,
        sky([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], [-0.9, -0.44, 0.65]),
    ),
    (
        13.5,
        sky([0.23, 0.32, 0.44], [0.48, 0.45, 0.34], [-0.6, 0.8, 0.75]),
    ),
    (
        16.2,
        sky([0.12, 0.10, 0.22], [0.92, 0.34, 0.11], [-0.18, 0.98, 0.3]),
    ),
    (17.4, sky([0.07, 0.07, 0.16], NO_BEAM, [-0.18, 0.98, 0.16])),
    (17.5, sky([0.07, 0.07, 0.16], NO_BEAM, [-0.42, -0.91, 0.8])),
    (18.6, NIGHT),
    (24.0, NIGHT),
];

impl Sky {
    pub fn at(hour: f32) -> Self {
        // Shadows move on every few minutes instead of creeping all the time.
        let from = Self::between((hour * 20.0).round() / 20.0).from;
        Self {
            from,
            ..Self::between(hour)
        }
    }

    fn between(hour: f32) -> Self {
        let hour = hour.rem_euclid(24.0);
        let next = SKIES.partition_point(|(from, _)| *from <= hour);
        let [(from, before), (to, after)] = [next - 1, next].map(|index| SKIES[index]);
        before.mixed(after, f32::inverse_lerp(from, to, hour))
    }

    fn mixed(self, other: Self, share: f32) -> Self {
        Self {
            fill: self.fill.lerp(other.fill, share),
            beam: self.beam.lerp(other.beam, share),
            from: self.from.lerp(other.from, share),
        }
    }

    /// Cloud and blown snow, 0 to 1, swallow the beam and most of the rest.
    pub fn clouded(self, storm: f32) -> Self {
        let grey = Vec3::splat(self.fill.element_sum() / 3.0);
        let covered = Self {
            fill: self.fill.lerp(grey, 0.4) * 0.72,
            beam: self.beam * 0.08,
            ..self
        };
        self.mixed(covered, storm)
    }

    pub fn dimmed(self, share: f32) -> Self {
        Self {
            fill: self.fill * share,
            beam: self.beam * share,
            ..self
        }
    }
}
