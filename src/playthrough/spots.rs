//! What only single stops have, played at that stop.

use super::*;
use crate::{
    flare::Shunned,
    spots::SoundHunter,
    stops::{BossKind, MAP_CORNER},
    train::FOUND,
};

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
fn the_posts_and_the_bow_are_solid_and_the_way_onto_the_ship_stays_open() {
    for (stop, cell) in [
        (Stop::Halt, IVec2::new(2, 8)),
        (Stop::Post, IVec2::new(22, 6)),
    ] {
        let game = Game::at_a_new_stop(stop);
        let ground = game.0.world().resource::<Ground>();
        for y in -1..=1 {
            assert!(!ground.is_open(MAP_CORNER + cell + IVec2::Y * y, false));
        }
    }
    let game = Game::at_a_new_stop(Stop::Lake);
    let ground = game.0.world().resource::<Ground>();
    let bow = MAP_CORNER + IVec2::new(4, 5);
    assert!(!ground.is_open(bow - IVec2::X, false));
    assert!(!ground.is_open(bow + IVec2::X, false));
    assert!(ground.is_open(bow + IVec2::new(2, 1), false));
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
        if kind == RichKind::Wreck {
            // The whole width stops a dash, even at the far end of the truck.
            let end = at + Vec2::Y * 1.7;
            let beside = end + Vec2::X * 1.8;
            assert!(!ground.is_clear(beside, end - Vec2::X * 1.8));
            game.put(beside, 0.0, false);
            game.walk_towards(Vec2::NEG_X);
            game.tap(KeyCode::Space);
            game.wait(0.4);
            game.hold_only(&[]);
            assert!(game.place().x >= at.x + 1.25);
            // It can be dismantled from the end, out of arm's reach of its middle.
            game.put(at - Vec2::Y * 2.8, 0.0, false);
        } else {
            game.put(at + Vec2::X, 0.0, false);
        }
        game.work(at, 0.1);
        assert!(!game.0.world().resource::<Ground>().is_open(cell, false));
        game.work(at, 3.0);
        let ground = game.0.world().resource::<Ground>();
        assert!(ground.is_open(cell, false), "{kind:?}");
        if kind == RichKind::Wreck {
            assert!(game.0.world().get::<Sprite>(entity).is_none());
            // From one end of the truck to the other, both a shot and a person get through.
            let end = Vec2::Y * 2.5;
            for x in [-0.5, 0.5] {
                for y in [-1.5, -0.5, 0.5, 1.5] {
                    let tile = (at + Vec2::new(x, y)).floor().as_ivec2();
                    assert!(ground.is_open(tile, false) && !ground.cover.contains(&tile));
                }
            }
            assert!(ground.is_clear(at - end, at + end));
            game.put(at - end, 0.0, false);
            game.walk_towards(Vec2::Y);
            game.wait_until(2.0, |game| game.place().y > at.y + 2.0);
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
fn ice_tires_of_a_light_bag_until_it_steps_off() {
    let (mut game, at) = on_the_ice(5);
    game.wait(10.0);
    let platform = (MAP_CORNER + IVec2::new(1, 10)).as_vec2() + 0.5;
    game.put(platform, 0.0, false);
    game.wait(0.1);
    assert_eq!(game.player().on_ice, 0.0);
    game.put(at, 0.0, false);
    game.wait(10.0);
    assert_eq!((game.place(), game.run().me.bag.len()), (at, 5));
    game.wait(5.0);
    assert!(game.place() != at && game.run().me.bag.len() < 5);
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
fn a_quiet_works_stop_has_one_sound_hunter() {
    let mut game = Game::at_a_new_stop(Stop::Yard);
    let world = game.0.world_mut();
    let mut hunters = world.query::<(&SoundHunter, &Stranger)>();
    let found: Vec<_> = hunters.iter(world).collect();
    assert_eq!(found.len(), 1);
    assert!(found[0].1.is_asleep());
}

/// Out of the way of the hunter in the yard, but where it would see somebody.
const QUIET_CORNER: Vec2 = Vec2::new(17.5, 13.5);

impl Game {
    /// In the yard with nobody but the hunter, which sleeps in the shed.
    fn alone_with_the_hunter() -> (Self, Entity) {
        let mut game = Self::at_a_new_stop(Stop::Yard);
        let world = game.0.world_mut();
        let mut others = world.query_filtered::<Entity, (With<Stranger>, Without<SoundHunter>)>();
        for other in others.iter(world).collect::<Vec<_>>() {
            world.despawn(other);
        }
        let mut hunters = world.query_filtered::<Entity, With<SoundHunter>>();
        let hunter = hunters.single(world).unwrap();
        game.put(QUIET_CORNER, 0.0, false);
        game.frame();
        (game, hunter)
    }

    /// Dashes there and slips away, and returns where it was loud last.
    fn dash_at(&mut self, at: Vec2) -> Vec2 {
        self.put(at, 0.0, false);
        self.tap(KeyCode::Space);
        self.wait_until(1.0, |game| !game.player().is_dashing());
        let loud = self.place();
        self.put(QUIET_CORNER, 0.0, false);
        loud
    }

    fn is_asleep(&self, who: Entity) -> bool {
        self.0.world().get::<Stranger>(who).unwrap().is_asleep()
    }

    fn tile_of(&self, who: Entity) -> Vec2 {
        self.0.world().get::<Pos>(who).unwrap().tile
    }
}

#[test]
fn the_sound_hunter_goes_from_noise_to_noise_until_it_is_quiet() {
    let (mut game, hunter) = Game::alone_with_the_hunter();
    for at in [Vec2::new(11.5, 8.5), Vec2::new(16.5, 5.5)] {
        let loud = game.dash_at(at);
        game.wait_until(4.0, |game| game.tile_of(hunter).distance(loud) < 2.7);
        // Somebody stands in plain sight, and it still only listens.
        for _ in 0..20 {
            game.wait(0.1);
            let there = game.tile_of(hunter);
            assert!(there.distance(loud) < 2.7, "{there} left {loud}");
            assert!(!game.is_asleep(hunter));
        }
    }
    game.wait_until(8.0, |game| game.is_asleep(hunter));
    let bed = game.tile_of(hunter);
    game.wait(5.0);
    assert!(game.is_asleep(hunter) && game.tile_of(hunter) == bed);
    // It is no safer than before.
    game.dash_at(bed - Vec2::X * 2.0);
    assert!(!game.is_asleep(hunter));
}

#[test]
fn whoever_hits_the_sound_hunter_from_afar_is_hunted() {
    let (mut game, hunter) = Game::alone_with_the_hunter();
    let world = game.0.world_mut();
    let mut other = world.get_mut::<Stranger>(hunter).unwrap();
    other.hurt(1.0, Vec2::X, false, Some(0));
    game.wait_until(6.0, |game| {
        game.tile_of(hunter).distance(QUIET_CORNER) < 3.0
    });
}

#[test]
fn a_listening_sound_hunter_still_joins_those_who_go_for_the_train() {
    let (mut game, hunter) = Game::alone_with_the_hunter();
    let loud = game.dash_at(Vec2::new(11.5, 8.5));
    game.wait_until(4.0, |game| game.tile_of(hunter).distance(loud) < 2.7);
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    let world = game.0.world_mut();
    world.get_mut::<Stranger>(hunter).unwrap().come_in();
    game.wait_until(12.0, |game| {
        game.0.world().get::<Stranger>(hunter).unwrap().aboard
    });
}

#[test]
fn passengers_sleep_until_somebody_makes_noise() {
    let mut game = Game::at_a_new_stop(Stop::Express);
    // A shooter can get into range during the quiet walk and wake the passengers first.
    let world = game.0.world_mut();
    let shooters: Vec<_> = world
        .query::<(Entity, &Stranger)>()
        .iter(world)
        .filter_map(|(entity, other)| (other.breed == Breed::Shooter).then_some(entity))
        .collect();
    for shooter in shooters {
        world.despawn(shooter);
    }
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

/// Everything at a stop that has something of its own, fetched on foot: nothing lies behind a wall for
/// ever, nobody gets stuck, and there is a way home from everywhere.
fn fetch_everything_on_foot(stop: Stop) {
    let mut game = Game::at_a_new_stop(stop);
    game.clear_the_deck();
    let mut bot = Bot::sitting_at(game, true);
    let door = OUTSIDE_THE_DOOR;
    bot.game.put(door, 0.0, false);
    let mut fetched = 0;
    loop {
        let from = bot.game.place();
        let world = bot.game.0.world_mut();
        let mut rich = world.query::<(&Rich, &Pos)>();
        let left = rich
            .iter(world)
            // Those at the edge only close the map.
            .filter(|(it, at)| it.kind != RichKind::Tree && at.tile.x > TRAIN_WIDTH)
            .map(|(_, at)| at.tile);
        let next = left.min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
        let Some(next) = next else { break };
        bot.go(next, 1.5);
        bot.game.run().me.bag.clear();
        bot.game.work(next, 5.0);
        let world = bot.game.0.world_mut();
        let is_left = rich.iter(world).any(|(_, at)| at.tile == next);
        assert!(!is_left, "{stop:?}: still there at {next}");
        fetched += 1;
    }
    assert!(fetched > 8, "{stop:?}: only {fetched}");
    bot.go(door, 0.7);
}

impl Bot {
    /// With the keys alone, as far as this from a place.
    fn go(&mut self, to: Vec2, within: f32) {
        for _ in 0..300 {
            self.let_go();
            if self.game.place().distance(to) < within {
                return;
            }
            assert!(self.walk_to(to), "no way to {to}");
            self.game.wait(THINKS);
        }
        panic!("stuck at {} on the way to {to}", self.game.place());
    }
}

#[test]
fn everything_at_the_places_with_a_prize_is_fetched_on_foot() {
    let all = OWN_PRIZES.map(|stop| std::thread::spawn(move || fetch_everything_on_foot(stop)));
    all.into_iter().for_each(|it| it.join().unwrap());
}

/// The stops at which something lies that is nowhere else.
const OWN_PRIZES: [Stop; 3] = [Stop::Glasshouse, Stop::Camp, Stop::Pit];

impl Game {
    /// Hands over what only this stop has.
    fn fetch_the_prize(&mut self) {
        let world = self.0.world_mut();
        let mut rich = world.query::<(&Rich, &Pos)>();
        let prize = rich.iter(world).find(|(it, _)| it.kind == RichKind::Prize);
        let at = prize.expect("nothing there").1.tile;
        let ground = world.resource::<Ground>();
        let beside = [Vec2::NEG_X, Vec2::Y, Vec2::X, Vec2::NEG_Y]
            .into_iter()
            .find(|side| ground.is_open((at + side).floor().as_ivec2(), false))
            .unwrap();
        self.put(at + beside, 0.0, false);
        self.work(at, 4.0);
        self.wait(2.0);
    }
}

#[test]
fn each_prize_is_at_its_stop_once() {
    for stop in OWN_PRIZES {
        let mut game = Game::at_a_new_stop(stop);
        game.clear_the_deck();
        let kind = FOUND.into_iter().find(|kind| kind.only_at() == Some(stop));
        let has_it = |game: &mut Game| match kind {
            Some(kind) => game.run().has_found(kind),
            None => game.run().has_made(Recipe::PitLamp),
        };
        assert!(!has_it(&mut game), "{stop:?}");
        assert!(kind.is_none_or(|kind| !game.run().still_out_there().contains(&kind)));
        game.fetch_the_prize();
        assert!(has_it(&mut game), "{stop:?}");
        // The second time there is only a little scrap in it.
        game.put(Vec2::new(2.0, 5.5), FLOOR, true);
        game.run().journey = Journey::leg(stop, 9.0);
        game.0.world_mut().resource_mut::<Ground>().stop = None;
        game.wait_until(20.0, |game| game.run().is_docked());
        let world = game.0.world_mut();
        let mut rich = world.query::<&Rich>();
        let yields = rich.iter(world).filter(|it| it.kind == RichKind::Prize);
        assert!(
            yields
                .flat_map(|it| &it.yields)
                .all(|it| *it == Loot::Scrap)
        );
    }
}

/// What the warmth does within a second at a place outside.
fn felt_at(game: &mut Game, tile: Vec2) -> f32 {
    game.run().me.warmth = 50.0;
    game.put(tile, 0.0, false);
    game.wait(1.0);
    game.run().me.warmth - 50.0
}

#[test]
fn behind_the_glass_it_is_warm_by_day_and_they_sleep() {
    // In the aisle of the house at the back.
    let aisle = Vec2::new(18.5, -1.5);
    let arrive = |hour: f32| {
        let mut game = Game::later_on();
        let mut run = game.run();
        (run.trips, run.hour) = (5, hour);
        run.rival = Rival::new(run.legacy).resting();
        run.fire = Fire::burning(90.0);
        run.journey = Journey::leg(Stop::Glasshouse, 12.0);
        game.wait_until(30.0, |game| game.run().is_docked());
        game
    };
    let mut day = arrive(12.0);
    assert!(asleep(&mut day) >= 5);
    assert!(felt_at(&mut day, aisle) > 2.5);
    assert!(felt_at(&mut day, Vec2::new(8.5, 8.0)) < -1.0, "outside");
    // It does not wake them that the sun goes down.
    day.run().hour = 17.9;
    assert!(felt_at(&mut day, aisle) < -1.0);
    assert!(asleep(&mut day) >= 5);
    let mut night = arrive(22.0);
    assert_eq!(asleep(&mut night), 0);
    assert!(felt_at(&mut night, aisle) < -1.0);
}

#[test]
fn whoever_walks_in_the_light_of_the_tower_gets_through_their_rows() {
    let mut game = Game::at_a_new_stop(Stop::Camp);
    let in_line = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut strangers = world.query::<&Stranger>();
        strangers.iter(world).filter(|it| !it.is_awake()).count()
    };
    let light = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut beams = world.query_filtered::<&Pos, With<crate::spots::Beam>>();
        beams.single(world).unwrap().tile
    };
    let all = in_line(&mut game);
    assert!(all >= 16, "{all} of them");
    game.wait_until(20.0, |game| light(game).x < 8.6);
    // Once round the whole yard.
    for _ in 0..80 {
        let at = light(&mut game);
        game.put(at, 0.0, false);
        game.wait(0.5);
        let from = light(&mut game);
        for (other, _) in game.strangers_outside() {
            // They get in each other's way, but nobody is left within reach of whoever is in it.
            assert!(other.distance(from) > 2.0, "{other} in {from}");
        }
    }
    assert_eq!(in_line(&mut game), all, "nobody has noticed");
    // Without it they do.
    let away = game.strangers_outside();
    let from = light(&mut game);
    let (other, _) = away
        .into_iter()
        .max_by(|(a, _), (b, _)| a.distance(from).total_cmp(&b.distance(from)))
        .unwrap();
    game.put(other + Vec2::new(-1.2, 0.0), 0.0, false);
    game.wait(0.5);
    assert!(in_line(&mut game) < all);
}

#[test]
fn a_fire_basket_takes_a_coal_and_warms_whoever_stands_there() {
    let mut game = Game::at_a_new_stop(Stop::Pit);
    game.clear_the_deck();
    game.run().tries.is_unhurt = false;
    let first = Vec2::new(12.5, 5.5);
    assert!(
        felt_at(&mut game, first + Vec2::X) > 4.0,
        "it burns already"
    );
    let second = game.fixture(Action::Brazier);
    let beside = second + Vec2::Y;
    assert!(felt_at(&mut game, beside) < -0.5);
    game.run().coal = 5;
    game.work(second, 1.0);
    assert!(felt_at(&mut game, beside) < -0.5, "only out of the bag");
    game.run().me.bag = vec![Loot::Wood, Loot::Coal, Loot::Coal];
    game.put(beside, 0.0, false);
    game.work(second, 3.0);
    assert_eq!(game.run().me.bag, [Loot::Wood, Loot::Coal], "one piece");
    assert!(felt_at(&mut game, beside) > 4.0);
    game.wait(50.0);
    assert!(felt_at(&mut game, beside) < -0.5, "it has burnt down");
}

#[test]
fn the_boss_of_a_branch_says_what_it_wants_at_the_stop_and_a_gust_opens_its_armour() {
    let mut game = Game::at_a_new_stop(Stop::Observatory);
    let says = |game: &Game, wanted: &str| {
        let says = game.0.world().resource::<Messages<Say>>();
        let mut says = says.iter_current_update_messages();
        says.any(|say| say.line.contains(wanted))
    };
    game.wait_until(0.5, |game| says(game, "A gust in the open blinds"));
    // It stays in the open, wherever it wants to go.
    let open = game.strangers_outside()[0].0;
    let boss = |game: &mut Game, does: &dyn Fn(&mut Stranger)| {
        let world = game.0.world_mut();
        let mut bosses = world.query::<(&mut Stranger, &mut Pos)>();
        let (mut boss, mut at) = bosses.iter_mut(world).find(|(it, _)| it.is_boss()).unwrap();
        at.tile = open;
        does(&mut boss);
        boss.health()
    };
    let healthy = Stranger::most_health(Breed::Stargazer);
    let hit = |game: &mut Game| {
        let before = boss(game, &|it| it.set_health(healthy));
        before - boss(game, &|it| it.hurt(1.0, Vec2::ZERO, false, None))
    };
    let is_armoured = |hit: f32| (hit - 0.55).abs() < 0.001;
    // Not by the warmth, which its nails take too.
    let cold = |game: &mut Game| {
        game.put(open + Vec2::Y * 3.0, 0.0, false);
        game.frame();
        let world = game.0.world_mut();
        let mut players = world.query::<&Exposure>();
        -players.single(world).unwrap().per_second
    };
    game.wait(0.1);
    assert!(is_armoured(hit(&mut game)), "it is calm");
    boss(&mut game, &|it| it.burns = 1.0);
    game.wait(0.5);
    let burnt = healthy - 0.55 - boss(&mut game, &|_| {});
    assert!((0.6..0.8).contains(&burnt), "{burnt} through the armour");
    boss(&mut game, &|it| it.set_health(1.0));
    game.wait_until(0.1, |game| says(game, "is wounded."));
    assert!(
        !says(&game, "Keep it there"),
        "it is not where it should be"
    );
    boss(&mut game, &|it| it.set_health(healthy));

    let calm = cold(&mut game);
    game.wait_until(5.0, |game| says(game, "The observatory wind rises"));
    let gust = cold(&mut game);
    assert!(gust > calm * 1.4, "{gust} in the gust and {calm} before");
    boss(&mut game, &|_| {});
    game.wait(0.1);
    assert_eq!(hit(&mut game), 1.0, "the gust blinds it");
    game.wait_until(7.0, |game| says(game, "The observatory wind falls"));
    boss(&mut game, &|_| {});
    game.wait(0.1);
    assert!(is_armoured(hit(&mut game)));

    // It has fallen, and does not come back in this round.
    assert!(game.run().bosses_beaten.is_empty());
    boss(&mut game, &|it| {
        it.set_health(0.1);
        it.burns = 3.0;
    });
    game.wait(2.0);
    assert_eq!(game.run().bosses_beaten, [BossKind::Observatory]);
}
