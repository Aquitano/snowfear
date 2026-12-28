//! The big ones of the foundry and of the observatory, and what only lives in their lands, played by
//! somebody who sees the marks on the ground and walks out of them.

use super::*;
use crate::{
    bosses::{Omen, Slag},
    natives::stoker::Fuse,
    strangers::Stranger,
};

/// How fast they walk here, in tiles per second. Everybody is faster, even with a full bag.
const WALKS: f32 = 3.2;

impl Game {
    fn big_one(&mut self) -> Option<(Vec2, f32)> {
        let world = self.0.world_mut();
        let mut bosses = world.query::<(&Stranger, &Pos)>();
        let boss = bosses.iter(world).find(|(it, _)| it.is_boss());
        boss.map(|(it, at)| (at.tile, it.health_share()))
    }

    /// Whether a place is in none of the marks, with a little room around it.
    fn is_safe(marks: &[(Omen, Vec2)], fires: &[(Slag, Vec2)], at: Vec2) -> bool {
        let around = [Vec2::ZERO, Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y];
        around.map(|side| at + side * 0.15).iter().all(|at| {
            !marks.iter().any(|(it, from)| it.reach.holds(*from, *at))
                && !fires.iter().any(|(it, from)| it.holds(*from, *at))
        })
    }

    /// Fights on foot for so many seconds, and only walks: never dashes, never hides. Returns the seconds
    /// it took until the boss fell, and what got through.
    fn fight_on_foot(&mut self, seconds: f32) -> (Option<f32>, Vec<String>) {
        let mut hits = Vec::new();
        let mut was_spared = false;
        // Whoever changes their mind half-way gets nowhere.
        let mut refuge: Option<Vec2> = None;
        self.buttons().press(MouseButton::Left);
        for step in 0..(seconds / FRAME) as u32 {
            let Some((boss, _)) = self.big_one() else {
                self.buttons().release(MouseButton::Left);
                return (Some(step as f32 * FRAME), hits);
            };
            self.run().me.warmth = 90.0;
            self.run().me.rounds = 99;
            // The noise brings more of them.
            self.keep_only_the_boss();
            let at = self.place();
            let world = self.0.world_mut();
            let mut marks = world.query::<(&Omen, &Pos)>();
            let marks: Vec<_> = marks.iter(world).map(|(it, at)| (*it, at.tile)).collect();
            let mut fires = world.query::<(&Slag, &Pos)>();
            let fires: Vec<_> = fires.iter(world).map(|(it, at)| (*it, at.tile)).collect();
            let ground = world.resource::<Ground>();
            let safe = |at: Vec2| Self::is_safe(&marks, &fires, at);
            // Straight to the nearest place that is free, and else around the boss.
            let away = at - boss;
            let far = away.length();
            refuge = refuge.filter(|to| !safe(at) && safe(*to) && to.distance(at) > 0.05);
            let way = if safe(at) && !ground.is_clear(at, boss) {
                let goal = ground.waypoint(at, boss, false, None);
                goal.map_or(Vec2::ZERO, |goal| goal - at)
            } else if safe(at) {
                let outwards = (5.0 - far).clamp(-1.0, 1.0);
                away.normalize_or(Vec2::X) * outwards + away.normalize_or(Vec2::X).perp() * 0.6
            } else {
                let ways = (0..24).map(|way| Vec2::from_angle(way as f32 * 0.2618));
                let nearest = || {
                    ways.flat_map(|way| (1..=20).map(move |far| way * far as f32 * 0.25))
                        .filter(|way| safe(at + *way))
                        .filter(|way| ground.slide(at, *way, false).distance(at + *way) < 0.05)
                        .min_by(|a, b| a.length().total_cmp(&b.length()))
                        .map(|way| at + way)
                };
                refuge = refuge.or_else(nearest);
                refuge.map_or(Vec2::ZERO, |to| to - at)
            };
            let next = ground.slide(at, way.normalize_or_zero() * WALKS * FRAME, false);
            // Nobody walks into a fire to get around somebody.
            if next.is_finite() && (safe(next) || !safe(at)) {
                self.put(next, 0.0, false);
            }
            self.aim(boss);
            self.frame();
            let is_spared = self.player().spared > 0.0;
            if is_spared && !was_spared {
                let seconds = step as f32 * FRAME;
                let near: Vec<_> = marks.iter().filter(|(it, _)| it.left < 0.1).collect();
                let burning = fires.len();
                // Now and then the way out of a blow leads through a fire, and that costs little.
                if !near.is_empty() || fires.is_empty() {
                    hits.push(format!(
                        "{seconds:.1} s at {at}, boss {boss}, {near:?}, {burning} fires"
                    ));
                }
            }
            was_spared = is_spared;
        }
        self.buttons().release(MouseButton::Left);
        (None, hits)
    }

    fn beside_the_boss(stop: Stop) -> Self {
        let mut game = Self::later_on();
        // Compare the same approach, attack pattern and shot spread on every run.
        // The title normally deals from the clock, even in a headless game.
        game.run().rng.seed(7);
        game.arrive_late(stop);
        let boss = game.big_one().unwrap().0;
        game.keep_only_the_boss();
        game.run().tries.is_unhurt = true;
        let ground = game.0.world().resource::<Ground>();
        let beside = ground.slide(boss, Vec2::Y * 4.0, false);
        game.put(beside, 0.0, false);
        game
    }

    pub(super) fn keep_only_the_boss(&mut self) {
        let world = self.0.world_mut();
        let mut strangers = world.query::<(Entity, &Stranger)>();
        let others = strangers.iter(world).filter(|(_, it)| !it.is_boss());
        let others: Vec<Entity> = others.map(|(entity, _)| entity).collect();
        for other in others {
            world.despawn(other);
        }
    }
}

#[track_caller]
fn is_a_fair_fight(stop: Stop, most: usize) {
    let mut game = Game::beside_the_boss(stop);
    let (seconds, hits) = game.fight_on_foot(150.0);
    let left = game.big_one();
    println!("{stop:?}: {seconds:?} s, {hits:#?}, {left:?}");
    let seconds = seconds.expect("the boss can be beaten");
    assert!((35.0..100.0).contains(&seconds), "{seconds} s");
    assert!(hits.len() <= most, "left every mark on foot: {hits:#?}");
}

#[test]
fn whoever_walks_out_of_the_marks_beats_the_smelter_unhurt() {
    // It took 0 to 4 blows over twelve sets of dice, from somebody who never dashes.
    is_a_fair_fight(Stop::Foundry, 4);
}

#[test]
fn whoever_walks_out_of_the_marks_beats_the_stargazer_unhurt() {
    is_a_fair_fight(Stop::Observatory, 2);
}

#[test]
fn whoever_keeps_close_to_the_stargazer_gets_it_struck_by_its_own_star() {
    let mut game = Game::beside_the_boss(Stop::Observatory);
    let is_open = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut bosses = world.query::<&Stranger>();
        let boss = bosses.iter(world).find(|it| it.is_boss()).unwrap();
        boss.boss_resistance() > 1.0
    };
    // Before the first time that it has to rest.
    let mut seconds = 0.0;
    while !is_open(&mut game) {
        assert!(seconds < 40.0, "no star has met it");
        // The gust would open it as well.
        game.run().observatory_gust_timer = 11.0;
        let world = game.0.world_mut();
        let mut fights = world.query::<&mut crate::bosses::Bout>();
        fights.single_mut(world).unwrap().count = 1;
        let (boss, _) = game.big_one().unwrap();
        game.put(boss, 0.0, false);
        game.run().me.warmth = 90.0;
        game.frame();
        seconds += FRAME;
    }
}

#[test]
fn whoever_stands_still_is_hit_by_both() {
    for stop in [Stop::Foundry, Stop::Observatory] {
        let mut game = Game::beside_the_boss(stop);
        let at = game.place();
        let mut was_hit = false;
        for _ in 0..(12.0 / FRAME) as u32 {
            game.put(at, 0.0, false);
            game.run().me.warmth = 90.0;
            game.frame();
            was_hit |= game.player().spared > 0.0;
        }
        assert!(was_hit, "{stop:?}");
    }
}

#[test]
fn a_stoker_bursts_where_it_falls_and_takes_the_others_with_it() {
    let mut game = Game::at_a_hard_stop(Stop::Halt);
    game.clear_the_deck();
    game.run().tries.is_unhurt = true;
    let from = Vec2::new(8.5, 5.5);
    game.put(from + Vec2::X * 1.2, 0.0, false);
    let mut stoker = new_stranger(Breed::Stoker, false).stare(9.0);
    stoker.set_health(0.0);
    game.send(stoker, from, 0.0);
    game.send(
        new_stranger(Breed::Walker, false).stare(9.0),
        from + Vec2::Y * 1.5,
        0.0,
    );
    game.wait(0.6);
    assert_eq!(game.player().spared, 0.0, "it warns first");
    game.wait_until(0.7, |game| game.player().spared > 0.0);
    game.wait(0.1);
    let world = game.0.world_mut();
    let mut others = world.query::<&Stranger>();
    let walker = others.iter(world).find(|it| it.breed == Breed::Walker);
    assert!(walker.is_none_or(|it| it.health() <= 0.0), "{walker:?}");

    // Whoever goes away in time is not burnt.
    let mut stoker = new_stranger(Breed::Stoker, false).stare(9.0);
    stoker.set_health(0.0);
    game.wait(1.0);
    game.clear_the_deck();
    game.send(stoker, from, 0.0);
    game.put(from + Vec2::X * 2.6, 0.0, false);
    game.wait(1.5);
    assert_eq!(game.player().spared, 0.0);
}

#[test]
fn a_stoker_bursts_once_whether_it_is_shot_or_burns_out() {
    for (health, burns) in [(0.0, 0.0), (0.1, 1.0)] {
        let mut game = Game::at_a_hard_stop(Stop::Halt);
        game.clear_the_deck();
        let mut stoker = new_stranger(Breed::Stoker, false).stare(9.0);
        stoker.set_health(health);
        stoker.burns = burns;
        game.send(stoker, Vec2::new(8.5, 5.5), 0.0);
        game.wait(0.5);
        let world = game.0.world_mut();
        let mut fuses = world.query::<&Fuse>();
        assert_eq!(fuses.iter(world).count(), 1, "burns for {burns}");
    }
}

#[test]
fn a_drifter_fires_once_and_lets_the_wind_take_it() {
    let mut game = Game::at_a_hard_stop(Stop::Post);
    game.clear_the_deck();
    game.run().tries.is_unhurt = true;
    let from = Vec2::new(12.5, 8.5);
    let at = Vec2::new(8.5, 8.5);
    game.put(at, 0.0, false);
    game.send(
        new_stranger(Breed::Drifter, false).hunt_at_once(),
        from,
        0.0,
    );
    let mut first = None;
    game.wait_until(5.0, |game| {
        game.put(at, 0.0, false);
        first = game.strangers_outside().first().map(|it| it.0);
        game.player().spared > 0.0
    });
    let fired_from = first.unwrap();
    game.wait(1.0);
    let now = game.strangers_outside()[0].0;
    assert!(now.distance(fired_from) > 1.5, "{fired_from} {now}");
}

#[test]
fn the_branch_tour_visits_every_boss_and_waits_for_the_first_move() {
    use Stop::*;
    let mut game = Game::begin(KeyCode::Digit5);
    game.get_to(Halt, 6.);
    for stop in [
        Foundry,
        Sawmill,
        Observatory,
        Breakwater,
        Flooded,
        Skyline,
        Crevasse,
        Vault,
        Foundry,
    ] {
        game.tap(KeyCode::KeyB);
        game.get_to(stop, 6.);
        game.wait(0.25);
        assert!(crate::tryout::watching_boss(&game.run()), "{stop:?}");
        let at = game.place();
        let boss = game.big_one().expect("a standing boss").0;
        assert!(
            at.distance(boss) > 2.5 && at.distance(boss) < 6.,
            "{stop:?} {at} {boss}"
        );
        let floor = game.0.world().resource::<Ground>();
        assert!(floor.is_open(at.floor().as_ivec2(), false));
        assert!(floor.is_clear(at, boss), "{stop:?}");
        assert!(!game.player().aboard);
        game.wait(0.6);
        assert_eq!(game.big_one().unwrap().0, boss);
        game.tap(KeyCode::KeyN);
        assert!(crate::tryout::watching_boss(&game.run()));
        game.tap(KeyCode::KeyW);
        assert!(!crate::tryout::watching_boss(&game.run()));
    }
    game.tap(KeyCode::Digit6);
    game.get_to(Village, 6.);
    game.tap(KeyCode::KeyB);
    game.get_to(Sawmill, 6.);
    assert!(game.run().tries.is_used);
}

#[test]
fn the_boss_button_at_the_title_is_a_solo_preview() {
    let mut game = Game::begin(KeyCode::KeyB);
    game.get_to(Stop::Foundry, 6.);
    game.wait(0.25);
    assert!(crate::tryout::watching_boss(&game.run()));
    assert!(game.run().tries.is_used);
    assert!(!game.player().aboard);
    game.buttons().press(MouseButton::Left);
    game.wait(0.25);
    assert!(!crate::tryout::watching_boss(&game.run()));
}
