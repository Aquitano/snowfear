//! How the land gets harder the further along the line somebody is.

use crate::dice::Dice;
use bevy::prelude::*;

use crate::{
    cold::by_night,
    learn::Recipe,
    run::{Loot, Run},
    stops::{Land, Stop},
    strangers::{Breed, spend},
    train::DOOR_Y,
};

/// The stops at which one learns. After them it gets colder and more crowded with each one.
const GENTLE_STOPS: u32 = 3;
const COLDER_EACH: f32 = 0.36;
const COLDEST: f32 = 2.5;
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
        hard => ((1.0 + COLDER_EACH * hard as f32 + stop.wind()) * stop.land().cold_factor())
            .min(COLDEST),
    }
}

/// What falls from the sky on the way there and as long as the train stands there, as `Motion::storm`.
/// It is a picture and has to stay one, so it never gets to the strength from which a storm costs
/// warmth.
pub fn weather(rng: &mut fastrand::Rng, stop: Stop, trips: u32) -> f32 {
    const LIGHT_SNOW: f32 = 0.25;
    const HEAVY_SNOW: f32 = 0.45;
    let is_hard = hardship(trips) > 0;
    match rng.f32() {
        // The first morning is clear.
        _ if trips == 0 => 0.0,
        ..0.15 if is_hard && stop.land() == Land::Waste => HEAVY_SNOW,
        ..0.1 if is_hard => HEAVY_SNOW,
        ..0.4 => LIGHT_SNOW,
        // What one loses there has to be seen.
        _ if is_hard && (stop.wind() >= 0.2 || stop.land() == Land::Waste) => LIGHT_SNOW,
        _ => 0.0,
    }
}

/// The same as one would read it off a thermometer.
pub fn degrees(stop: Stop, trips: u32, hour: f32) -> i32 {
    -(6.0 + 16.0 * chill(stop, trips) * by_night(hour)).round() as i32
}

/// Who waits at a stop. From the first hard one on they come in kinds that want different answers.
pub fn crowd(rng: &mut fastrand::Rng, stop: Stop, trips: u32) -> Vec<Breed> {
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
    let mixture = mixtures[rng.index(open)];
    // A third of it goes to those who only live there, one at least.
    let native = Breed::native_to(stop.land());
    let mut crowd = spend(rng, (budget / 3).max(native.price()), &[native]);
    crowd.extend(spend(rng, budget - budget / 3, mixture));
    crowd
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

impl Run {
    /// The gun whose drawing has to turn up at this stop. The others come with the cars of the train.
    pub fn drawing_due(&self) -> Option<Recipe> {
        let gun = Recipe::Longarm;
        let is_known = self.known.contains(&gun) || self.people().all(|it| it.has_made(gun));
        let is_due = hardship(self.trips) > 0 && !is_known;
        (is_due && self.guns_due().is_empty()).then_some(gun)
    }

    /// The gun of the land the round began in, one for each of them who does not have it yet. From the
    /// first hard stop on it lies where the drawing would.
    pub fn guns_due(&self) -> Vec<Recipe> {
        let gun = self.favourite().filter(|_| hardship(self.trips) > 0);
        let without = |gun: &Recipe| self.people().filter(|it| !it.has_made(*gun)).count();
        gun.map_or(Vec::new(), |gun| vec![gun; without(&gun)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, stops::Land, wardrobe::Skin};

    #[test]
    fn the_land_gets_harder_after_the_gentle_stops() {
        for stop in Stop::ROUTE {
            assert_eq!(chill(stop, 0), 1.0);
            assert_eq!(chill(stop, 2), 1.0);
            assert!((2..5).all(|trips| chill(stop, trips) < chill(stop, trips + 1)));
            assert_eq!(chill(stop, 20), COLDEST, "and never more than that");
        }
        let mut rng = fastrand::Rng::with_seed(4);
        let mut count = |trips| {
            (0..40)
                .map(|_| {
                    crowd(&mut rng, Stop::Yard, trips)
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
    fn the_biomes_change_the_cold_at_the_same_hardship() {
        let trips = GENTLE_STOPS;
        assert!(chill(Stop::Timber, trips) < chill(Stop::Yard, trips));
        assert!(chill(Stop::Yard, trips) < chill(Stop::Post, trips));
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

    #[test]
    fn the_gun_of_the_land_turns_up_for_whoever_has_none() {
        let mut run = Run::new(1, Legacy::default());
        run.seat([Some(Skin::Miner), Some(Skin::Hiker), None, None]);
        run.trips = GENTLE_STOPS;
        assert!(run.guns_due().is_empty(), "nobody has chosen a land");
        run.begin_in(Land::Woods);
        assert_eq!(run.guns_due(), [Recipe::Scattergun; 2]);
        assert_eq!(run.drawing_due(), None, "one after the other");
        assert_eq!(run.best_prize(), Recipe::Scattergun);
        run.finish_recipe(Recipe::Scattergun);
        assert_eq!(run.guns_due(), [Recipe::Scattergun]);
        run.on_turn_of(1, |run| run.finish_recipe(Recipe::Scattergun));
        assert!(run.guns_due().is_empty());
        assert_eq!(run.drawing_due(), Some(Recipe::Longarm));
    }
}
