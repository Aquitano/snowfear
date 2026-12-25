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
fn every_car_opens_onto_a_connected_platform_at_every_stop() {
    for stop in Stop::ALL {
        let mut game = Game::at_a_new_stop(stop);
        game.clear_the_deck();
        for car in 0..CARS {
            let y = car_start(car) + 7.5;
            let inside = Vec2::new(TRAIN_WIDTH - 0.5, y);
            game.put(inside, FLOOR, true);
            game.tap(KeyCode::Space);
            let outside = game.place();
            assert!(
                !game.player().aboard && outside.y == y,
                "{stop:?} car {car}"
            );
            let ground = game.0.world().resource::<Ground>();
            assert!(ground.is_open(outside.floor().as_ivec2(), false));
            assert!(ground.is_clear(inside, outside));
            assert!(game.can_walk(outside, OUTSIDE_THE_DOOR));
            game.tap(KeyCode::Space);
            let back = game.place();
            assert!(game.player().aboard && back.y == y, "{stop:?} car {car}");
            let ground = game.0.world().resource::<Ground>();
            assert!(ground.is_open(back.floor().as_ivec2(), true));
        }
        let ground = game.0.world().resource::<Ground>();
        assert!(!ground.is_open(IVec2::new(6, 37), false), "{stop:?}");
    }
}

#[test]
fn the_laboratory_only_opens_to_someone_who_steps_inside() {
    use crate::{
        iso::Layer,
        station::{Lamp, Roof},
    };

    let mut game = Game::at_a_new_stop(Stop::Station);
    for (tile, inside) in [
        (Vec2::new(14.5, 1.5), false),
        (Vec2::new(19.5, 13.5), true),
        (Vec2::new(15.5, 14.5), false),
    ] {
        game.put(tile, 0.0, false);
        game.wait(0.4);
        let world = game.0.world_mut();
        let mut roof = world.query_filtered::<(&Visibility, &Sprite), With<Roof>>();
        assert!(roof.iter(world).any(|_| true));
        for (&visible, sprite) in roof.iter(world) {
            assert_eq!(visible == Visibility::Hidden, inside);
            assert_eq!(sprite.color.alpha(), 1.0);
        }
        let mut room = world.query_filtered::<&Visibility, Or<(With<Lamp>, With<Sleeps>)>>();
        assert!(room.iter(world).any(|_| true));
        for &visible in room.iter(world) {
            assert_eq!(visible == Visibility::Hidden, !inside);
        }
        let layer = world
            .query_filtered::<&Layer, With<Player>>()
            .single(world)
            .unwrap();
        assert_eq!(*layer == Layer::Silhouette, !inside);
    }
}

#[test]
fn the_last_blow_clears_the_way_through_heaps_and_trucks() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    for kind in [
        RichKind::Coal,
        RichKind::Wood,
        RichKind::Scrap,
        RichKind::Wreck,
    ] {
        let world = game.0.world_mut();
        let mut rich = world.query::<(Entity, &Rich, &Pos)>();
        let ground = world.resource::<Ground>();
        let (entity, _, at) = rich
            .iter(world)
            .find(|(_, it, at)| {
                it.kind == kind && ground.is_open(at.tile.floor().as_ivec2() + IVec2::X, false)
            })
            .unwrap();
        let at = at.tile;
        let cell = at.floor().as_ivec2();
        game.put(at + Vec2::X, 0.0, false);
        game.work(at, 0.1);
        assert!(!game.0.world().resource::<Ground>().is_open(cell, false));
        game.work(at, 3.0);
        let ground = game.0.world().resource::<Ground>();
        assert!(ground.is_open(cell, false), "{kind:?}");
        if kind == RichKind::Wreck {
            assert!(game.0.world().get::<Sprite>(entity).is_none());
            // From one end of the truck to the other, both a shot and a person get through.
            let end = Vec2::Y * 2.0;
            assert!(ground.is_clear(at - end, at + end));
            game.put(at - end, 0.0, false);
            game.walk_towards(Vec2::Y);
            game.wait_until(2.0, |game| game.place().y > at.y + 1.5);
        }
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

fn on_the_ice(load: usize) -> (Game, Vec2) {
    let mut game = Game::at_a_new_stop(Stop::Lake);
    game.clear_the_deck();
    game.run().me.bag = vec![Loot::Coal; load];
    let ice = game.0.world().resource::<Ground>().ice.clone();
    // In the middle of the lake.
    let cell = IVec2::new(16, 7);
    assert!((-1..=1).all(|x| (-1..=1).all(|y| ice.contains(&(cell + IVec2::new(x, y))))));
    let at = cell.as_vec2() + 0.5;
    game.put(at, 0.0, false);
    (game, at)
}

#[test]
fn ice_carries_a_light_bag_and_breaks_under_a_full_one_that_stays() {
    let (mut game, at) = on_the_ice(5);
    game.wait(6.0);
    assert_eq!((game.place(), game.run().me.bag.len()), (at, 5));

    let (mut game, at) = on_the_ice(10);
    game.wait(3.0);
    let is_open = |game: &Game, at: Vec2| {
        let ground = game.0.world().resource::<Ground>();
        ground.is_open(at.floor().as_ivec2(), false)
    };
    assert!(!is_open(&game, at), "a hole");
    let out = game.place();
    assert!(is_open(&game, out) && out.distance(at) < 3.0, "{out}");
    assert!(game.run().me.bag.len() < 10);
    game.run().me.bag.clear();
    game.wait(20.0);
    assert!(is_open(&game, at), "it has frozen over");
}

#[test]
fn a_full_bag_gets_over_the_ice_once_if_it_does_not_stop() {
    let (mut game, at) = on_the_ice(10);
    game.hold(KeyCode::KeyS, 1.2);
    let over = game.place().distance(at);
    assert!(over > 2.0, "{over}");
    assert_eq!(game.run().me.bag.len(), 10);
}

fn asleep(game: &mut Game) -> usize {
    let world = game.0.world_mut();
    let mut strangers = world.query::<&Stranger>();
    strangers.iter(world).filter(|it| it.is_asleep()).count()
}

#[test]
fn passengers_sleep_until_somebody_makes_noise() {
    let mut game = Game::at_a_new_stop(Stop::Express);
    let all = asleep(&mut game);
    assert!(all >= 4, "only {all}");
    // Right through both cars, from the open end.
    for row in (0..15).rev() {
        game.put(Vec2::new(15.0, 1.5 + row as f32), 0.0, false);
        game.wait(0.4);
    }
    assert_eq!(asleep(&mut game), all);
    for _ in 0..4 {
        game.put(Vec2::new(15.0, 6.5), 0.0, false);
        game.tap(KeyCode::Space);
        game.wait(1.0);
    }
    assert!(asleep(&mut game) < all);
}

#[test]
fn the_bell_draws_everybody_away() {
    let mut game = Game::at_a_new_stop(Stop::Village);
    let bell = game.use_outside(Action::Bell, 1.0);
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    game.wait(11.0);
    let others = game.strangers_outside();
    let near = others.iter().filter(|(at, _)| at.distance(bell) < 4.5);
    assert!(
        others.len() > 5 && near.count() * 4 >= others.len() * 3,
        "{others:?}"
    );
    assert!(others.iter().all(|(_, is_open)| *is_open), "{others:?}");
}
