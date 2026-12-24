//! Plays the game without a window. Keys go down and up like they do for a person, and the clock
//! runs in steps of one frame.

use std::time::Duration;

use bevy::{ecs::schedule::SingleThreadedExecutor, prelude::*, time::TimeUpdateStrategy};

use crate::{
    arms::Item,
    art::{Art, models::FLOOR},
    fire::{Fire, Notch},
    flare::BurningFlare,
    iso::Pos,
    journey::Motion,
    legacy::Legacy,
    loot::{Rich, RichKind},
    menu::{Menu, MenuKind},
    mouse::Aim,
    player::Player,
    rival::Phase,
    run::{Ending, Journey, Run, Screen, Socket},
    stops::Stop,
    strangers::{Breed, Stranger},
    train::{CAR_PITCH, Cost, Kind, Place},
};

const FRAME: f32 = 1.0 / 60.0;

struct Game(App);

impl Game {
    /// Begins at the title with the given key.
    fn begin(key: KeyCode) -> Self {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::state::app::StatesPlugin,
            TransformPlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            FRAME,
        )))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .insert_resource(Art::blank())
        .add_plugins(crate::rules);
        // The world of a test is so small that handing it to other threads costs more than it saves.
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
        let mut game = Self(app);
        game.wait(0.1);
        game.run().legacy = Legacy::default();
        game.tap(key);
        game.wait_until(20.0, |game| game.screen() == Screen::Playing);
        game.wait(0.1);
        game
    }

    fn frame(&mut self) {
        self.0.update();
        let world = self.0.world_mut();
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world.resource_mut::<ButtonInput<MouseButton>>().clear();
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME) as usize {
            self.frame();
        }
    }

    #[track_caller]
    fn wait_until(&mut self, seconds: f32, mut is_so: impl FnMut(&mut Self) -> bool) {
        for _ in 0..(seconds / FRAME) as usize {
            if is_so(self) {
                return;
            }
            self.frame();
        }
        panic!("it did not happen within {seconds} seconds");
    }

    fn hold(&mut self, key: KeyCode, seconds: f32) {
        self.keys().press(key);
        self.wait(seconds);
        self.keys().release(key);
        self.frame();
    }

    fn tap(&mut self, key: KeyCode) {
        self.hold(key, 0.05);
    }

    fn aim(&mut self, at: Vec2) {
        self.0.insert_resource(Aim {
            at: Some(at),
            over: Some(at),
        });
    }

    /// Holds the key of the hands while looking at a tile.
    fn work(&mut self, at: Vec2, seconds: f32) {
        self.aim(at);
        self.frame();
        self.hold(KeyCode::KeyE, seconds);
    }

    fn keys(&mut self) -> Mut<'_, ButtonInput<KeyCode>> {
        self.0.world_mut().resource_mut()
    }

    fn buttons(&mut self) -> Mut<'_, ButtonInput<MouseButton>> {
        self.0.world_mut().resource_mut()
    }

    fn run(&mut self) -> Mut<'_, Run> {
        self.0.world_mut().resource_mut()
    }

    fn screen(&mut self) -> Screen {
        *self.0.world().resource::<State<Screen>>().get()
    }

    fn put(&mut self, tile: Vec2, height: f32, aboard: bool) {
        let world = self.0.world_mut();
        let mut players = world.query::<(&mut Player, &mut Pos)>();
        let (mut player, mut pos) = players.single_mut(world).unwrap();
        player.aboard = aboard;
        *pos = Pos { tile, height };
    }

    fn clear_the_deck(&mut self) {
        let world = self.0.world_mut();
        let mut strangers = world.query_filtered::<Entity, With<Stranger>>();
        let all: Vec<Entity> = strangers.iter(world).collect();
        for stranger in all {
            world.despawn(stranger);
        }
    }

    fn meet(&mut self) {
        self.run().rival.is_called = true;
        self.wait_until(20.0, |game| game.run().rival.is_beside());
        self.clear_the_deck();
    }

    /// Standing at the first stop, with a train that has been woken.
    fn at_the_halt() -> Self {
        let mut game = Self::begin(KeyCode::KeyE);
        game.run().fire = Fire::burning(90.0);
        game.wait_until(60.0, |game| {
            game.run().journey == Journey::Docked(Stop::Halt)
        });
        game
    }

    /// Past the cards that come up first.
    fn skip_lessons(&mut self) {
        self.run().lessons = 0;
        *self.0.world_mut().resource_mut::<Menu>() = Menu::default();
    }
}

#[test]
fn the_dead_train_wakes_with_the_first_coal_and_drives_to_the_halt() {
    let mut game = Game::begin(KeyCode::KeyE);
    game.wait(3.0);
    let speed = |game: &mut Game| game.0.world().resource::<Motion>().speed;
    assert_eq!(speed(&mut game), 0.0);
    assert!(!game.run().is_lit(0));
    let stove = game.run().stove().tile;
    let coal = game.run().coal;
    game.work(stove, 0.6);
    game.wait(6.0);
    assert!(game.run().coal < coal);
    assert!(game.run().is_lit(0) && speed(&mut game) > 1.0);
    game.wait_until(60.0, |game| {
        game.run().journey == Journey::Docked(Stop::Halt)
    });
    let world = game.0.world_mut();
    let count = world.query::<&Rich>().iter(world).count();
    assert!(count > 8, "only {count} things to break open");
}

#[test]
fn a_train_without_fire_stands_until_somebody_feeds_it() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    game.run().fire.fuel = 0.5;
    game.wait(12.0);
    let journey = game.run().journey;
    game.wait(2.0);
    assert_eq!(game.run().journey, journey);
    assert!(game.run().is_cold_in(0));
}

#[test]
fn whoever_only_throws_in_coal_at_full_loses_the_boiler() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    let mut run = game.run();
    run.coal = 60;
    run.fire = Fire {
        notch: Notch::Full,
        ..Fire::burning(100.0)
    };
    let stove = game.run().stove().tile;
    game.aim(stove);
    game.keys().press(KeyCode::KeyE);
    game.wait_until(40.0, |game| game.run().fire.notch == Notch::Low);
}

#[test]
fn a_blueprint_is_filled_piece_by_piece() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Workbench.make().cost;
    let mut run = game.run();
    (run.wood, run.scrap) = (cost.wood, cost.scrap);
    let bench = run.settle(Kind::Workbench, Place::new(0, 3), Cost::default());
    game.put(bench.tile() + Vec2::new(1.4, 0.0), FLOOR, true);
    game.work(bench.tile(), 0.1);
    game.wait(0.6);
    assert!(!game.run().has_built(Kind::Workbench));
    assert!(game.run().project(Socket::Thing(bench.id)).is_some());
    game.work(bench.tile(), 3.0);
    game.wait(0.6);
    assert!(game.run().has_built(Kind::Workbench));
    assert_eq!(game.run().pinned, None);
    assert_eq!((game.run().wood, game.run().scrap), (0, 0));
}

#[test]
fn what_is_broken_open_outside_comes_home() {
    let mut game = Game::at_the_halt();
    let world = game.0.world_mut();
    let heap = world
        .query::<(&Rich, &Pos)>()
        .iter(world)
        .find(|(rich, _)| rich.kind == RichKind::Coal)
        .map(|(_, at)| at.tile)
        .unwrap();
    game.put(heap + Vec2::new(0.0, 0.9), 0.0, false);
    game.work(heap, 4.0);
    game.wait(1.5);
    let carried = game.run().me.bag.len();
    assert!(carried > 1, "the bag holds {carried}");
    let coal = game.run().coal;
    game.put(Vec2::new(2.0, 6.0), FLOOR, true);
    game.wait(4.0);
    assert!(game.run().me.bag.is_empty());
    assert!(game.run().coal > coal);
}

/// The second stop shows what a flare does before the player owns one.
#[test]
fn nothing_steps_into_the_light_of_a_flare() {
    let mut game = Game::at_the_halt();
    game.run().trips = 0;
    game.run().depart(Stop::Post);
    game.run().fire = Fire::burning(500.0);
    game.wait_until(90.0, |game| {
        game.run().journey == Journey::Docked(Stop::Post)
    });
    assert_eq!(game.run().me.flares, 0);
    game.put(Vec2::new(8.0, 6.6), 0.0, false);
    for _ in 0..200 {
        game.wait(0.1);
        game.run().warm(100.0);
        let world = game.0.world_mut();
        let mut lights = world.query_filtered::<&Pos, With<BurningFlare>>();
        let light = lights.single(world).unwrap().tile;
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        for (_, at) in strangers.iter(world) {
            assert!(at.tile.distance(light) > 3.0);
        }
    }
    assert_eq!(game.run().me.flares, 3);
    assert!(game.run().me.slots.contains(&Some(Item::Flare)));
}

/// The hands never fire, and the weapon never works.
#[test]
fn each_button_does_its_own_thing() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    let stove = game.run().stove().tile;
    game.put(stove + Vec2::new(0.4, 1.2), FLOOR, true);
    game.run().fire.fuel = 20.0;
    let (coal, loaded) = (game.run().coal, game.run().me.gun().unwrap().loaded);
    game.aim(stove);
    game.buttons().press(MouseButton::Left);
    game.wait(0.1);
    game.buttons().release(MouseButton::Left);
    game.wait(0.5);
    assert_eq!(game.run().coal, coal);
    assert_eq!(game.run().me.gun().unwrap().loaded, loaded - 1);
    game.work(stove, 0.3);
    game.wait(0.5);
    assert!(game.run().coal < coal);
    assert_eq!(game.run().me.gun().unwrap().loaded, loaded - 1);
}

#[test]
fn a_ride_can_go_through_a_tunnel_and_out_again() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    game.run().fire.fuel = 100.0;
    let darkness = |game: &mut Game| game.0.world().resource::<Motion>().darkness;
    game.wait_until(60.0, |game| {
        game.run().fire.fuel = 100.0;
        darkness(game) == 1.0
    });
    assert!(game.run().is_lit(0), "the lamps stay on");
    game.wait_until(60.0, |game| darkness(game) == 0.0);
    assert!(matches!(game.run().journey, Journey::Leg { .. }));
}

#[test]
fn the_other_train_gives_notice_before_it_comes() {
    let mut game = Game::begin(KeyCode::Digit3);
    game.skip_lessons();
    assert_eq!(game.run().rival.distance(), None);
    let mut seen_behind = false;
    game.wait_until(60.0, |game| {
        game.run().fire.fuel = 100.0;
        game.skip_lessons();
        seen_behind |= game.run().rival.distance().is_some();
        game.run().rival.is_beside()
    });
    assert!(seen_behind);
}

#[test]
fn whoever_kills_the_driver_has_won() {
    let mut game = Game::begin(KeyCode::Digit3);
    game.skip_lessons();
    game.run().rival.cars = 1;
    game.run().rival.is_called = true;
    game.wait_until(20.0, |game| game.run().rival.is_beside());
    let world = game.0.world_mut();
    let mut strangers = world.query::<&mut Stranger>();
    for mut stranger in strangers.iter_mut(world) {
        if stranger.breed == Breed::Driver {
            stranger.set_health(0.0);
        }
    }
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    assert_eq!(game.run().ending, Some(Ending::TookTheSeat));
    assert_eq!(game.run().legacy.line, 1);
}

#[test]
fn cutting_a_car_loose_makes_the_other_train_shorter() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    game.meet();
    let cars = game.run().rival.cars;
    let lever = Vec2::new(9.0, (cars - 1) as f32 * CAR_PITCH - 0.8);
    game.put(lever - Vec2::Y * 0.8, FLOOR, false);
    game.hold(KeyCode::KeyE, 2.2);
    assert_eq!(game.run().rival.cars, cars - 1);
    assert_eq!(game.run().tally.cars_cut, 1);
}

#[test]
fn whoever_stays_too_long_drives_the_next_train() {
    let mut game = Game::begin(KeyCode::Digit2);
    game.skip_lessons();
    game.meet();
    game.put(Vec2::new(8.0, 4.5), FLOOR, false);
    game.run().rival.phase = Some(Phase::Beside(0.3));
    let skin = game.run().skins[0];
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    assert_eq!(game.run().ending, Some(Ending::CarriedOff));
    assert_eq!(game.run().legacy.skin, Some(skin));
    game.wait(1.5);
    game.tap(KeyCode::KeyE);
    game.wait_until(12.0, |game| game.screen() == Screen::Playing);
    assert_eq!(game.run().skins[1], skin);
    assert_ne!(game.run().skins[0], skin);
}

/// Somebody who leans on the keyboard finds no way to stop the game.
#[test]
fn any_keys_in_any_order() {
    use KeyCode::*;
    const KEYS: [KeyCode; 17] = [
        KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyE, KeyE, Space, KeyB, Tab, KeyR, Digit1,
        Digit2, Escape,
    ];
    for begin in [Digit2, Digit3] {
        let mut game = Game::begin(begin);
        let mut rng = fastrand::Rng::with_seed(7);
        let mut seen = Vec::new();
        for _ in 0..900 {
            let key = KEYS[rng.usize(..KEYS.len())];
            let at = Vec2::new(rng.f32() * 14.0 - 1.0, rng.f32() * 28.0);
            game.0.insert_resource(Aim {
                at: Some(at),
                over: Some(at),
            });
            let button = [MouseButton::Left, MouseButton::Right][rng.usize(..2)];
            game.buttons().press(button);
            game.hold(key, 0.05 + rng.f32() * 0.4);
            game.buttons().release(button);
            if game.screen() != Screen::Playing {
                break;
            }
            // Nobody is that hard to kill, but the test is about what comes after.
            let mut run = game.run();
            run.warm(100.0);
            run.fire.fuel = run.fire.fuel.max(40.0);
            if let Some(kind) = game.0.world().resource::<Menu>().kind {
                seen.push(kind);
            }
        }
        assert!(seen.contains(&MenuKind::Learn));
    }
}
