//! Nobody glitches around on the spot: what once made them turn or step to and fro many times a second.

use std::collections::HashMap;

use super::*;
use crate::{
    flare::{FEARED, Shunned},
    player::direction_index,
};

impl Game {
    /// How often the one who turns most does so in this time. The player stays where they are.
    fn turns_within(&mut self, seconds: f32) -> usize {
        let mut looks: HashMap<Entity, (u8, usize)> = HashMap::new();
        for _ in 0..(seconds / FRAME) as usize {
            self.run().me.warmth = 90.0;
            self.frame();
            let world = self.0.world_mut();
            let mut strangers = world.query::<(Entity, &Stranger)>();
            for (who, other) in strangers.iter(world) {
                let way = direction_index(other.facing);
                let (before, turns) = looks.entry(who).or_insert((way, 0));
                *turns += usize::from(*before != way);
                *before = way;
            }
        }
        let most = looks.values().map(|it| it.1).max();
        most.expect("somebody is there")
    }
}

/// Stepping in and out of it, everybody turned around up to thirty times a second.
#[test]
fn whoever_comes_to_the_edge_of_a_light_stands_there() {
    let here = Vec2::new(27.5, 30.5);
    for breed in [Breed::Walker, Breed::Crawler, Breed::Brute] {
        let mut game = Game::at_a_hard_stop(Stop::Yard);
        game.clear_the_deck();
        game.put(here, 0.0, false);
        let world = game.0.world_mut();
        let light = world.spawn((Pos::at(here, 0.0), Shunned(FEARED))).id();
        let hunter = new_stranger(breed, false).hunt_at_once();
        game.send(hunter, here + Vec2::X * 6.0, 0.0);
        game.wait(2.0);
        let turns = game.turns_within(3.0);
        assert!(turns <= 1, "{breed:?} turned {turns} times");
        // Then it comes.
        game.0.world_mut().despawn(light);
        let is_there = |game: &mut Game| game.strangers_outside()[0].0.distance(here) < 1.6;
        game.wait_until(4.0, is_there);
    }
}

/// It had no way further back, and never did anything again.
#[test]
fn a_light_does_not_pin_anybody_in_a_corner() {
    let mut game = Game::at_a_hard_stop(Stop::Yard);
    game.clear_the_deck();
    let ground = game.0.world().resource::<Ground>();
    let is_open = |cell: IVec2| ground.is_open(cell, false);
    let (corner, here) = (6..34)
        .flat_map(|x| (0..38).map(move |y| IVec2::new(x, y)))
        .filter(|cell| is_open(*cell) && !is_open(*cell - IVec2::X) && !is_open(*cell - IVec2::Y))
        .map(|cell| cell.as_vec2() + 0.5)
        .map(|corner| (corner, corner + Vec2::ONE.normalize() * (FEARED - 0.1)))
        .find(|(corner, here)| is_open(here.floor().as_ivec2()) && ground.is_clear(*corner, *here))
        .expect("a corner with room for a light in front of it");
    game.put(here, 0.0, false);
    let light = (Pos::at(here, 0.0), Shunned(FEARED));
    game.0.world_mut().spawn(light);
    let shooter = new_stranger(Breed::Shooter, false).hunt_at_once();
    game.send(shooter, corner, 0.0);
    game.run().me.tolls = default();
    let is_shot = |game: &mut Game| game.run().me.tolls[Toll::Strangers as usize] > 0.0;
    game.wait_until(6.0, is_shot);
}

/// It wanted to leave whoever stood close, had no way to go, and turned in every step.
#[test]
fn a_drifter_in_a_corner_does_not_spin() {
    let mut game = Game::at_a_hard_stop(Stop::Post);
    game.clear_the_deck();
    game.put(Vec2::new(2.0, 6.7), FLOOR, true);
    let drifter = new_stranger(Breed::Drifter, true).hunt_at_once();
    game.send(drifter, Vec2::new(3.4, 7.5), FLOOR);
    let turns = game.turns_within(5.0);
    assert!(turns <= 12, "it turned {turns} times");
}

/// Behind a corner nobody sees it, so it came out, was seen, and went back.
#[test]
fn a_stalker_sticks_to_what_it_has_made_up_its_mind_to_do() {
    let mut most = 0;
    for (stop, here, from) in [
        (Stop::Crevasse, Vec2::new(5.5, -1.5), Vec2::new(12.4, -1.4)),
        (Stop::Camp, Vec2::new(7.5, 17.5), Vec2::new(10.5, 13.5)),
    ] {
        let mut game = Game::at_a_hard_stop(stop);
        game.put(here, 0.0, false);
        for eighth in 0..8 {
            game.clear_the_deck();
            let world = game.0.world_mut();
            let mut players = world.query::<&mut Player>();
            let way = Vec2::from_angle(eighth as f32 * std::f32::consts::FRAC_PI_4);
            players.single_mut(world).unwrap().facing = way;
            let stalker = new_stranger(Breed::Stalker, false).hunt_at_once();
            game.send(stalker, from, 0.0);
            let turns = game.turns_within(4.0);
            most = most.max(turns);
        }
    }
    assert!(most <= 12, "it turned {most} times");
}

/// Whoever waits for a turn went out of sight behind a corner, and had to come back.
#[test]
fn a_crowd_at_a_corner_does_not_flicker() {
    let mut game = Game::at_a_hard_stop(Stop::DrillCamp);
    game.clear_the_deck();
    game.put(Vec2::new(8.5, 11.5), 0.0, false);
    for index in 0..5 {
        let crawler = new_stranger(Breed::Crawler, false).hunt_at_once();
        game.send(crawler, Vec2::new(8.4 + index as f32 * 0.4, 7.5), 0.0);
    }
    let turns = game.turns_within(5.0);
    assert!(turns <= 20, "one turned {turns} times");
}

/// It saw somebody over a thing that stopped its leap, and leapt against that until they moved.
#[test]
fn who_cannot_leap_over_something_goes_around_it() {
    for breed in [Breed::Crawler, Breed::Stalker] {
        let mut game = Game::at_a_hard_stop(Stop::Timber);
        game.clear_the_deck();
        let here = Vec2::new(9.5, 12.5);
        game.put(here, 0.0, false);
        game.send(
            new_stranger(breed, false).hunt_at_once(),
            Vec2::new(7.8, 12.5),
            0.0,
        );
        game.wait_until(3.0, |game| {
            game.run().me.warmth = 90.0;
            game.strangers_outside()[0].0.distance(here) < 1.2
        });
    }
}

/// A guard that flies to and fro went behind a corner, where it had to come back.
#[test]
fn a_skimmer_at_a_corner_does_not_spin() {
    let mut game = Game::at_a_hard_stop(Stop::Laboratory);
    game.clear_the_deck();
    game.put(Vec2::new(50.5, 10.5), 0.0, false);
    game.wait(1.0);
    let turns = game.turns_within(10.0);
    assert!(turns <= 12, "it turned {turns} times");
}

/// Each time a turn to strike was free all of them stepped up, and then back again.
#[test]
fn whoever_waits_for_a_turn_does_not_step_up_and_back() {
    let mut game = Game::later_on();
    game.clear_the_deck();
    let here = Vec2::new(1.5, 5.9);
    let furniture = |thing: &Belonging| thing.kind == Kind::Stove;
    game.run().belongings.retain(furniture);
    game.wait(0.1);
    for index in 0..6 {
        let at = Vec2::new(1.0 + (index % 3) as f32, 1.0 + (index / 3) as f32);
        let walker = new_stranger(Breed::Walker, true).hunt_at_once();
        game.send(walker, at, FLOOR);
    }
    let mut back = 0.0;
    let mut were = HashMap::<Entity, f32>::new();
    for _ in 0..(10.0 / FRAME) as usize {
        game.run().me.warmth = 90.0;
        game.put(here, FLOOR, true);
        game.frame();
        let world = game.0.world_mut();
        let mut strangers = world.query::<(Entity, &Stranger, &Pos)>();
        for (who, other, at) in strangers.iter(world) {
            let far = at.tile.distance(here);
            let was = were.insert(who, far).unwrap_or(far);
            if other.is_on_its_way() && far > 1.6 {
                back += (far - was).max(0.0);
            }
        }
    }
    assert!(back < 2.5, "they went {back} tiles back");
}
