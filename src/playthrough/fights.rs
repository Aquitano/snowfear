//! What it takes to read those who come close: when a blow counts, and how many strike at once.

use super::*;
use crate::{arms::Gun, iso::project, strangers::Stranger};

const ARENA: Vec2 = Vec2::new(27.5, 30.5);

/// In the open, late in a round, with nobody else around.
fn against(breed: Breed, count: usize) -> Game {
    let mut game = Game::at_a_hard_stop(Stop::Yard);
    game.clear_the_deck();
    game.put(ARENA, 0.0, false);
    for index in 0..count {
        let from = Vec2::from_angle(index as f32 * 0.7) * 3.5;
        let other = new_stranger(breed, false).hunt_at_once();
        game.send(other, ARENA + from, 0.0);
    }
    game.frame();
    game
}

/// Fights the nearest one for so long, and returns what that has cost.
fn fight(breed: Breed, seconds: f32, presses: impl Fn(bool) -> bool) -> f32 {
    let mut game = against(breed, 1);
    let mut harm = 0.0;
    for _ in 0..(seconds / FRAME) as u32 {
        let world = game.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        let Some((other, at)) = strangers.iter(world).find(|(it, _)| it.breed == breed) else {
            break;
        };
        let (is_open, at) = (other.is_open(), at.tile);
        game.aim(at);
        match presses(is_open) {
            true => game.buttons().press(MouseButton::Right),
            false => game.buttons().release(MouseButton::Right),
        }
        game.frame();
        let mut run = game.run();
        harm += std::mem::take(&mut run.me.tolls[Toll::Strangers as usize]);
        run.me.warmth = run.max_warmth();
    }
    harm
}

#[test]
fn whoever_waits_for_the_gap_fares_better_than_whoever_holds_the_button() {
    let held = fight(Breed::Brute, 12.0, |_| true);
    let timed = fight(Breed::Brute, 12.0, |is_open| is_open);
    assert!(
        held >= timed + 60.0,
        "{held} with the button down, {timed} in the gap"
    );
}

#[test]
fn a_crowd_takes_turns() {
    let mut game = against(Breed::Walker, 4);
    for aside in [-1.0, 1.0] {
        let other = new_stranger(Breed::Brute, false).hunt_at_once();
        game.send(other, ARENA + Vec2::new(-4.0, aside), 0.0);
    }
    let mut most = 0;
    for _ in 0..(10.0 / FRAME) as u32 {
        game.run().me.warmth = 90.0;
        game.frame();
        let world = game.0.world_mut();
        let mut strangers = world.query::<&Stranger>();
        let open = strangers.iter(world).filter(|it| it.is_open()).count();
        most = most.max(open);
    }
    assert_eq!(most, 2);
}

#[test]
fn a_dash_waits_until_the_blow_has_landed() {
    let mut game = against(Breed::Walker, 0);
    game.aim(ARENA + Vec2::X);
    game.buttons().press(MouseButton::Right);
    game.keys().press(KeyCode::Space);
    game.frame();
    assert!(!game.player().is_dashing());
    game.wait_until(0.2, |game| game.player().is_dashing());
}

/// One of them comes at somebody with a gun, until its arm is up.
fn at_gunpoint(gun: Gun, breed: Breed) -> Game {
    let mut game = against(breed, 1);
    game.run().take_gun(gun);
    game.wait_until(10.0, |game| {
        let at = foe(game, |_, at| at);
        game.aim(at);
        foe(game, |other, _| other.is_open())
    });
    game
}

fn foe<T>(game: &mut Game, tells: impl Fn(&Stranger, Vec2) -> T) -> T {
    let world = game.0.world_mut();
    let mut strangers = world.query::<(&Stranger, &Pos)>();
    let (other, at) = strangers.iter(world).next().unwrap();
    tells(other, at.tile)
}

#[test]
fn only_a_fresh_shot_in_the_gap_throws_somebody_down() {
    for is_fresh in [true, false] {
        let mut game = at_gunpoint(Gun::Nailer, Breed::Walker);
        let at = foe(&mut game, |_, at| at);
        if !is_fresh {
            // The first nail goes elsewhere, and the button stays down.
            game.aim(ARENA * 2.0 - at);
        }
        game.buttons().press(MouseButton::Left);
        game.wait(0.1);
        game.aim(at);
        game.wait(0.16);
        assert_eq!(foe(&mut game, |other, _| other.is_thrown()), is_fresh);
    }
}

#[test]
fn a_step_aside_is_enough_against_a_lunge() {
    for steps_aside in [true, false] {
        let mut game = at_gunpoint(Gun::Longarm, Breed::Walker);
        let (me, at) = (game.place(), foe(&mut game, |_, at| at));
        let way = if steps_aside {
            (at - me).perp()
        } else {
            me - at
        };
        let across = project(way, 0.0);
        let sideways = if across.x > 0.0 {
            KeyCode::KeyD
        } else {
            KeyCode::KeyA
        };
        let upwards = if across.y > 0.0 {
            KeyCode::KeyW
        } else {
            KeyCode::KeyS
        };
        game.keys().press(sideways);
        game.keys().press(upwards);
        // Backwards they shoot, which slows them down.
        if !steps_aside {
            game.aim(me + (me - at) * 3.0);
            game.buttons().press(MouseButton::Left);
        }
        game.wait(0.5);
        let is_hurt = game.run().me.tolls[Toll::Strangers as usize] > 0.0;
        assert_eq!(is_hurt, !steps_aside);
    }
}

#[test]
fn a_gun_far_away_does_not_keep_somebody_from_the_door() {
    let mut game = against(Breed::Walker, 0);
    game.run().take_gun(Gun::Nailer);
    let mut other = new_stranger(Breed::Walker, false);
    other.come_in();
    game.send(other, OUTSIDE_THE_DOOR + Vec2::X * 2.0, 0.0);
    game.wait_until(8.0, |game| foe(game, |other, _| other.aboard));
}

#[test]
fn upgrades_give_rounds_back_in_the_right_moment() {
    let after_a_shot = |gun: Gun, level: u8| {
        let mut game = at_gunpoint(gun, Breed::Brute);
        game.run().me.forged = [level; 9];
        game.run().me.held_mut(gun).unwrap().loaded = 1;
        game.run().me.rounds = 0;
        game.press(MouseButton::Left, 0.05);
        game.wait(0.2);
        assert!(foe(&mut game, |other, _| other.is_thrown()
            || other.health() <= 0.0));
        game.run().me.held_mut(gun).unwrap().loaded
    };
    assert_eq!(after_a_shot(Gun::Nailer, 1), 0);
    assert_eq!(after_a_shot(Gun::Nailer, 2), 3);
    assert_eq!(after_a_shot(Gun::Scattergun, 0), 0);
    assert_eq!(after_a_shot(Gun::Scattergun, 1), 1);
}

#[test]
fn an_upgraded_bar_throws_down_those_beside_as_well() {
    for (level, thrown) in [(0, 1), (1, 2)] {
        let mut game = against(Breed::Brute, 1);
        game.run().me.forged[0] = level;
        game.wait_until(10.0, |game| {
            let at = foe(game, |_, at| at);
            game.aim(at);
            foe(game, |other, _| other.is_open())
        });
        let at = foe(&mut game, |_, at| at);
        let away = (at - game.place()).normalize();
        game.put(at - away, 0.0, false);
        let beside = at + away * 1.2;
        game.send(
            new_stranger(Breed::Brute, false).hunt_at_once(),
            beside,
            0.0,
        );
        game.press(MouseButton::Right, 0.05);
        game.wait(0.15);
        let world = game.0.world_mut();
        let mut strangers = world.query::<&Stranger>();
        let down = strangers.iter(world).filter(|it| it.is_thrown()).count();
        assert_eq!(down, thrown, "level {level}");
    }
}
