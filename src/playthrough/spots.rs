//! What only single stops have, played at that stop.

use super::*;
use crate::flare::Shunned;

impl Game {
    fn at_a_new_stop(stop: Stop) -> Self {
        let mut game = Game::at_a_hard_stop(stop);
        game.run().tries.is_unhurt = true;
        game
    }

    /// Stands beside something outside and holds the left button on it.
    fn use_outside(&mut self, action: Action, seconds: f32) -> Vec2 {
        let at = self.fixture(action);
        let world = self.0.world_mut();
        let ground = world.resource::<Ground>();
        let from = at.floor().as_ivec2();
        let beside = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y]
            .into_iter()
            .find(|side| ground.is_open(from + side, false))
            .unwrap();
        self.put(at + beside.as_vec2(), 0.0, false);
        self.work(at, seconds);
        at
    }
}

#[test]
fn nobody_stays_in_the_floodlight_until_it_goes_out() {
    let mut game = Game::at_a_new_stop(Stop::Signals);
    game.use_outside(Action::Mains, 1.1);
    let lights = |game: &mut Game| -> Vec<(Vec2, f32)> {
        let world = game.0.world_mut();
        let mut lights = world.query::<(&Pos, &Shunned)>();
        lights.iter(world).map(|(at, it)| (at.tile, it.0)).collect()
    };
    let lit = lights(&mut game);
    assert_eq!(lit.len(), 4);
    game.wait(8.0);
    for (at, _) in game.strangers_outside() {
        let is_inside = |(light, reach): &(Vec2, f32)| light.distance(at) < reach - 1.0;
        assert!(!lit.iter().any(is_inside), "{at} is in the light");
    }
    game.wait_until(60.0, |game| lights(game).is_empty());
    // They come at once, and whoever is hit lets go of the switch.
    game.clear_the_deck();
    game.use_outside(Action::Mains, 1.1);
    assert_eq!(lights(&mut game).len(), 4, "it can be thrown again");
}
