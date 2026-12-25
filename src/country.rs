//! How the land gets harder the further along the line somebody is.

use bevy::prelude::*;

use crate::{
    cold::by_night,
    learn::Recipe,
    run::{Loot, Run},
    stops::Stop,
    strangers::{Breed, spend},
    train::DOOR_Y,
};

/// The stops at which one learns. After them it gets colder and more crowded with each one.
const GENTLE_STOPS: u32 = 3;
const COLDER_EACH: f32 = 0.3;
const COLDEST: f32 = 2.0;
/// Nearer to the door than this, others have been there before, and further away than that nobody.
const PICKED_OVER_WITHIN: f32 = 9.0;
const UNTOUCHED_FROM: f32 = 14.0;
const MOST_TO_SPEND: u32 = 34;

/// 0 at the gentle stops, then 1, 2 and so on, with this many stops already behind.
pub fn hardship(trips: u32) -> u32 {
    (trips + 1).saturating_sub(GENTLE_STOPS)
}

/// How many times as fast as on a mild day the open takes warmth there, without the night.
pub fn chill(stop: Stop, trips: u32) -> f32 {
    match hardship(trips) {
        0 => 1.0,
        hard => (1.0 + COLDER_EACH * hard as f32 + stop.wind()).min(COLDEST),
    }
}

/// The same as one would read it off a thermometer.
pub fn degrees(stop: Stop, trips: u32, hour: f32) -> i32 {
    -(6.0 + 16.0 * chill(stop, trips) * by_night(hour)).round() as i32
}

/// Who waits at a stop. From the first hard one on they come in kinds that want different answers.
pub fn crowd(rng: &mut fastrand::Rng, trips: u32) -> Vec<Breed> {
    use Breed::{Brute, Crawler, Shooter, Walker};
    let hard = hardship(trips);
    if hard == 0 {
        return match trips {
            0 => vec![Crawler],
            _ => spend(rng, 2 + trips + trips / 2, &[Crawler, Walker]),
        };
    }
    let budget = (7 + 5 * hard).min(MOST_TO_SPEND);
    let mixtures: &[&[Breed]] = &[
        &[Walker, Crawler],
        &[Walker, Shooter],
        &[Crawler, Crawler, Shooter],
        &[Brute, Crawler],
        &[Brute, Walker, Shooter],
    ];
    let open = if hard == 1 { 3 } else { mixtures.len() };
    let mixture = mixtures[rng.usize(..open)];
    spend(rng, budget, mixture)
}

/// What is left of a heap where others have been before, and what has gathered where nobody goes.
pub fn sift(yields: &mut Vec<Loot>, tile: Vec2, trips: u32) {
    let away = tile.distance(Vec2::new(4.7, DOOR_Y));
    let hard = hardship(trips) as usize;
    if hard == 0 || yields.is_empty() {
        return;
    }
    if away < PICKED_OVER_WITHIN {
        yields.truncate(yields.len().div_ceil(3));
    } else if away > UNTOUCHED_FROM {
        yields.extend(vec![yields[0]; hard.min(3)]);
    }
}

/// There is a quarter more of everything for the third player, and another one for the fourth. What is
/// less than a piece is `owed`, and lies in the next heap.
pub fn share_out(yields: &mut Vec<Loot>, players: usize, owed: &mut usize) {
    const PARTS: usize = 4;
    let Some(first) = yields.first().copied() else {
        return;
    };
    *owed += yields.len() * players.saturating_sub(2);
    yields.extend(vec![first; *owed / PARTS]);
    *owed %= PARTS;
}

impl Run {
    /// The gun whose drawing has to turn up at this stop. The others come with the cars of the train.
    pub fn drawing_due(&self) -> Option<Recipe> {
        let gun = Recipe::Longarm;
        let is_known = self.known.contains(&gun) || self.has_made(gun);
        (hardship(self.trips) > 0 && !is_known).then_some(gun)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legacy::Legacy;

    #[test]
    fn the_land_gets_harder_after_the_gentle_stops() {
        for stop in Stop::ALL {
            assert_eq!(chill(stop, 0), 1.0);
            assert_eq!(chill(stop, 2), 1.0);
            assert!((2..5).all(|trips| chill(stop, trips) < chill(stop, trips + 1)));
            assert_eq!(chill(stop, 20), COLDEST, "and never more than that");
        }
        let mut rng = fastrand::Rng::with_seed(4);
        let mut count = |trips| {
            (0..40)
                .map(|_| {
                    crowd(&mut rng, trips)
                        .iter()
                        .map(|it| it.price())
                        .sum::<u32>()
                })
                .sum::<u32>()
        };
        assert!(count(3) > 2 * count(1));
        assert!(count(6) > count(3));
    }

    #[test]
    fn the_good_things_lie_far_from_the_door() {
        let heap = |x: f32, trips| {
            let mut yields = vec![Loot::Coal; 3];
            sift(&mut yields, Vec2::new(x, DOOR_Y), trips);
            yields.len()
        };
        assert_eq!((heap(6.0, 2), heap(20.0, 2)), (3, 3));
        assert_eq!((heap(6.0, 4), heap(20.0, 4)), (1, 5));
    }

    #[test]
    fn the_first_hard_stop_has_the_drawing_of_a_gun() {
        let mut run = Run::new(1, Legacy::default());
        assert_eq!(run.drawing_due(), None);
        run.trips = GENTLE_STOPS;
        assert_eq!(run.drawing_due(), Some(Recipe::Longarm));
        run.know(Recipe::Longarm);
        assert_eq!(run.drawing_due(), None);
    }
}
