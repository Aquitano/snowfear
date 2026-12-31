//! The ice desert: what comes up out of the snow, and how one gets away from it.

use super::*;
use crate::{bosses::Omen, stops::MAP_CORNER};

impl Game {
    /// Where the cold and the creatures do harm.
    fn at_a_new_ice_stop(stop: Stop) -> Self {
        let mut game = Game::at_a_hard_stop(stop);
        game.run().tries.is_unhurt = false;
        // What lives there goes under first.
        game.wait(0.2);
        game
    }

    /// Walks towards this side of the map for one frame, with the keys that come closest.
    fn step_towards(&mut self, way: Vec2) {
        let sides = [
            (KeyCode::KeyW, Vec2::Y),
            (KeyCode::KeyS, Vec2::NEG_Y),
            (KeyCode::KeyA, Vec2::NEG_X),
            (KeyCode::KeyD, Vec2::X),
        ];
        for (key, side) in sides {
            let goes = screen_to_tile_direction(side).dot(way.normalize_or_zero());
            match goes > 0.38 {
                true => self.keys().press(key),
                false => self.keys().release(key),
            }
        }
        self.frame();
    }

    /// The one of this kind: where it is, and whether it can be hit.
    fn the(&mut self, breed: Breed) -> Option<(Vec2, bool)> {
        let world = self.0.world_mut();
        let mut all = world.query::<(&Stranger, &Pos)>();
        let mut all = all.iter(world).filter(|(it, _)| it.breed == breed);
        all.next().map(|(it, at)| (at.tile, it.can_be_hurt()))
    }

    /// The way out of the marked ground, for whoever stands on it or right beside it.
    fn way_out(&mut self) -> Option<Vec2> {
        let here = self.place();
        let world = self.0.world_mut();
        let mut omens = world.query::<(&Omen, &Pos)>();
        let omens: Vec<_> = omens.iter(world).map(|(it, at)| (*it, at.tile)).collect();
        let ground = world.resource::<Ground>();
        let is_marked = |at: Vec2| {
            (0..8).any(|side| {
                let beside = Vec2::from_angle(side as f32 * 0.785) * 0.3;
                omens
                    .iter()
                    .any(|(it, from)| it.reach.holds(*from, at + beside))
            })
        };
        if !is_marked(here) {
            return None;
        }
        // Straight on, wherever that is the shortest.
        (1..12).find_map(|step| {
            (0..16).find_map(|side| {
                let way = Vec2::from_angle(side as f32 * std::f32::consts::FRAC_PI_8);
                // Nothing may be in the way, neither a rock nor a hole.
                let there = (0..step).fold(here, |at, _| ground.slide(at, way * 0.3, false));
                let is_free = there.distance(here) > step as f32 * 0.3 - 0.05;
                (is_free && !is_marked(there)).then_some(way)
            })
        })
    }

    /// Fights the maw with this gun and only walks when the ground is marked. Returns how long that took
    /// and how often it was bitten.
    fn fight_the_maw(&mut self, gun: Gun, comes_to: f32) -> (f32, u32) {
        let mut run = self.run();
        run.me.guns.clear();
        run.finish_recipe(gun.recipe());
        let slot = run
            .me
            .slots
            .iter()
            .position(|it| *it == Some(Item::Gun(gun)));
        run.me.hand = slot.unwrap();
        run.me.rounds = 400;
        let from = (MAP_CORNER + IVec2::new(14, 14)).as_vec2() + 0.5;
        self.put(from, 0.0, false);
        let (mut frames, mut bites) = (0, 0);
        while let Some((maw, is_out)) = self.the(Breed::Maw) {
            assert!(frames < 60 * 240, "it does not end");
            frames += 1;
            // What it calls only gets whoever stands still, which they do here.
            self.keep_only_the_boss();
            let mut run = self.run();
            run.me.warmth = 100.0;
            run.fire.fuel = 100.0;
            let here = self.place();
            self.aim(maw);
            match is_out {
                true => self.buttons().press(MouseButton::Left),
                false => self.buttons().release(MouseButton::Left),
            }
            let way = match self.way_out() {
                Some(way) => way,
                None if is_out && here.distance(maw) > comes_to => maw - here,
                _ => Vec2::ZERO,
            };
            self.step_towards(way);
            bites += u32::from(self.run().me.warmth < 90.0);
        }
        (frames as f32 * FRAME, bites)
    }
}

#[test]
fn the_maw_falls_to_whoever_leaves_the_marked_ground() {
    for (gun, comes_to) in [(Gun::Nailer, 6.0), (Gun::Scattergun, 2.0)] {
        let mut game = Game::at_a_new_ice_stop(Stop::Crevasse);
        // The title deals from the clock. Over 24 deals it took 27 to 100 s and 0 to 4 bites.
        game.run().rng.seed(7);
        game.upgrade_weapons();
        let (seconds, bites) = game.fight_the_maw(gun, comes_to);
        println!("{gun:?}: {seconds} s, {bites} bites");
        assert!(bites <= 4, "{gun:?}: {bites} bites");
        assert!((25.0..120.0).contains(&seconds), "{gun:?}: {seconds} s");
    }
}

#[test]
fn the_maw_bites_whoever_stays_and_lies_longer_with_a_flare_in_its_teeth() {
    let mut game = Game::at_a_new_ice_stop(Stop::Crevasse);
    let at = (MAP_CORNER + IVec2::new(14, 14)).as_vec2() + 0.5;
    game.put(at, 0.0, false);
    let lies_for = |game: &mut Game| {
        let mut frames = 0;
        while game.the(Breed::Maw).unwrap().1 {
            game.run().me.warmth = 100.0;
            game.frame();
            frames += 1;
        }
        frames as f32 * FRAME
    };
    let before = game.run().me.warmth;
    game.wait_until(8.0, |game| game.the(Breed::Maw).unwrap().1);
    game.frame();
    assert!(game.run().me.warmth < before - 20.0, "nobody has moved");
    let usual = lies_for(&mut game);
    game.run().me.flares = 1;
    game.aim(at + Vec2::X * 4.0);
    game.tap(KeyCode::KeyF);
    // The first bite pushes the player and terrain can shorten a throw.
    // Compare the next breach with the flare where it actually landed.
    game.wait_until(8.0, |game| game.the(Breed::Maw).unwrap().1);
    let (maw, _) = game.the(Breed::Maw).unwrap();
    let world = game.0.world_mut();
    let (flare, there) = world
        .query_filtered::<(Entity, &Pos), With<crate::flare::BurningFlare>>()
        .single(world)
        .unwrap();
    assert!(maw.distance(there.tile) < 0.1, "it went for the flare");
    let choked = lies_for(&mut game);
    assert!(
        game.0.world().get_entity(flare).is_err(),
        "it ate the flare"
    );
    assert!(choked > usual + 1.5, "{choked} and {usual}");
}

#[test]
fn the_burrower_only_gets_whoever_stands_still_and_lies_open_after_that() {
    // The crossing needs clear snow. A lying fire in this lane makes it
    // surface early and attack as a walker. One on the previous trip
    // keeps the next stop clear without changing its cold or its enemies.
    let mut game = Game::later_on();
    game.run().lured_on = Some(7);
    game.arrive_late(Stop::IceShelf);
    game.run().tries.is_unhurt = false;
    game.wait(0.2);
    game.clear_the_deck();
    let from = (MAP_CORNER + IVec2::new(9, 10)).as_vec2() + 0.5;
    game.put(from, 0.0, false);
    let burrower = new_stranger(Breed::Burrower, false);
    game.send(burrower, from + Vec2::new(2.0, -6.0), 0.0);
    game.wait(0.2);
    let walks = |game: &mut Game, seconds: f32, is_moving: bool| {
        let mut lost = 0.0;
        for frame in 0..(seconds / FRAME) as u32 {
            game.run().me.warmth = 100.0;
            // Back and forth over the open snow.
            let way = if frame / 90 % 2 == 0 {
                Vec2::Y
            } else {
                Vec2::NEG_Y
            };
            game.step_towards(if is_moving { way } else { Vec2::ZERO });
            lost = (100.0 - game.run().me.warmth).max(lost);
        }
        lost
    };
    assert!(
        !game.the(Breed::Burrower).unwrap().1,
        "it is under the snow"
    );
    assert!(walks(&mut game, 9.0, true) < 5.0, "it is too slow");
    assert!(
        walks(&mut game, 6.0, false) > 10.0,
        "it comes up right there"
    );
    // On a floor it cannot get at them from below, so it comes out and walks.
    let hut = (MAP_CORNER + IVec2::new(16, 16)).as_vec2() + 0.5;
    let world = game.0.world_mut();
    let mut burrowers = world.query::<(&Stranger, &mut Pos)>();
    let (_, mut at) = burrowers.single_mut(world).unwrap();
    at.tile = hut + Vec2::new(0.0, -5.0);
    game.put(hut, 0.0, false);
    game.wait_until(8.0, |game| {
        let world = game.0.world_mut();
        let mut burrowers = world.query::<&Stranger>();
        let other = burrowers.single(world).unwrap();
        !other.is_under() && !other.is_performing()
    });
}
