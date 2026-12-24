//! How the land gets harder the further along the line somebody is.

use bevy::{prelude::*, window::PrimaryWindow};

use crate::{
    art::Art,
    cold::by_night,
    ground::{Ground, within_reach},
    iso::Pos,
    learn::Recipe,
    player::Player,
    run::{Loot, Run},
    sound::{Cue, CueAt},
    stops::{AtStop, Stop},
    strangers::{Breed, LOSES_SIGHT, Stranger, new_stranger, spawn_stranger, spend},
    train::DOOR_Y,
    view::{Focus, is_out_of_the_picture},
};

/// The stops at which one learns. After them it gets colder and more crowded with each one.
const GENTLE_STOPS: u32 = 3;
const COLDER_EACH: f32 = 0.3;
const COLDEST: f32 = 3.0;
/// Nearer to the door than this, others have been there before, and further away than that nobody.
const PICKED_OVER_WITHIN: f32 = 9.0;
const UNTOUCHED_FROM: f32 = 14.0;
const MOST_TO_SPEND: u32 = 34;
/// Seconds outside at one stop until the noise brings more of them, and between those after that.
const HEARD_AFTER: f32 = 25.0;
const HEARD_EVERY: f32 = 15.0;
const MOST_AT_ONCE: usize = 16;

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

/// Where more of them can come from: near enough to hunt, with a way to the player, and not seen.
fn hidden_places(ground: &Ground, player: Vec2, focus: Vec2, window: UVec2) -> Vec<Vec2> {
    within_reach(player.floor().as_ivec2(), |cell| {
        ground.is_open(cell, false)
    })
    .into_iter()
    .map(|cell| cell.as_vec2() + 0.5)
    .filter(|tile| tile.distance(player) < LOSES_SIGHT)
    .filter(|tile| is_out_of_the_picture(*tile, focus, window))
    .collect()
}

/// Whoever stays out for long at a hard stop is heard, and more of them come out of the white.
pub fn more_come(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    ground: Res<Ground>,
    mut run: ResMut<Run>,
    mut left: Local<f32>,
    mut cues: MessageWriter<CueAt>,
    player: Single<(&Player, &Pos)>,
    others: Query<(), With<Stranger>>,
    focus: Res<Focus>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
) {
    let hard = hardship(run.trips);
    if !run.is_docked() || hard == 0 {
        *left = HEARD_AFTER;
        return;
    }
    let (player, pos) = *player;
    if player.aboard || others.iter().len() >= MOST_AT_ONCE {
        return;
    }
    *left -= time.delta_secs();
    if *left > 0.0 {
        return;
    }
    *left = HEARD_EVERY;
    let window = window.map_or(UVec2::new(1280, 720), |window| window.physical_size());
    let mut places = hidden_places(&ground, pos.tile, focus.0, window);
    let Some(from) = run.rng.choice(&places).copied() else {
        return;
    };
    places.sort_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    let kinds = [Breed::Crawler, Breed::Walker];
    let wave = spend(&mut run.rng, 2 + hard.min(5), &kinds);
    for (breed, tile) in wave.into_iter().zip(places) {
        let other = new_stranger(breed, false).hunt_at_once();
        let entity = spawn_stranger(&mut commands, &art, tile, 0.0, other);
        commands.entity(entity).insert(AtStop);
    }
    cues.write(CueAt {
        cue: Cue::Roars,
        tile: from,
    });
}

impl Run {
    /// A gun whose drawing has to turn up at this stop, so that nobody goes on with only one.
    pub fn drawing_due(&mut self) -> Option<Recipe> {
        let guns = [Recipe::Scattergun, Recipe::Longarm, Recipe::Organ];
        let is_known = |recipe: &Recipe| self.known.contains(recipe) || self.has_made(*recipe);
        let unknown: Vec<Recipe> = guns
            .into_iter()
            .filter(|recipe| !is_known(recipe))
            .collect();
        let has_none = unknown.len() == guns.len();
        let is_due = has_none || hardship(self.trips) > 0;
        // The organ gun eats more than anybody has so early.
        let open = if has_none { 2 } else { unknown.len() };
        is_due
            .then(|| self.rng.choice(&unknown[..open]).copied())
            .flatten()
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
            assert!((3..7).all(|trips| chill(stop, trips) < chill(stop, trips + 1)));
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
    fn a_second_gun_is_drawn_early() {
        for seed in 0..20 {
            let mut run = Run::new(seed, Legacy::default());
            let drawing = run.drawing_due().unwrap();
            assert!(matches!(drawing, Recipe::Scattergun | Recipe::Longarm));
            run.known.push(drawing);
            assert_eq!(run.drawing_due(), None);
            run.trips = GENTLE_STOPS;
            assert!(run.drawing_due().is_some_and(|next| next != drawing));
        }
    }
}
