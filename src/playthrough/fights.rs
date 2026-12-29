//! What it takes to read those who come close: when a blow counts, and how many strike at once.

use super::*;
use crate::strangers::Stranger;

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
