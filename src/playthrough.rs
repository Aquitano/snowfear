//! Plays the game without a window. Keys go down and up like they do for a person, and the clock
//! runs in steps of one frame.

use std::time::Duration;

use bevy::{ecs::schedule::SingleThreadedExecutor, prelude::*, time::TimeUpdateStrategy};

use crate::{
    art::{Art, models::FLOOR},
    iso::Pos,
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
    fn wait_until(&mut self, seconds: f32, is_so: impl Fn(&mut Self) -> bool) {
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

    /// Holds the left button with the pointer over a tile.
    fn click(&mut self, at: Vec2, seconds: f32) {
        self.0.insert_resource(Aim {
            at: Some(at),
            over: Some(at),
        });
        self.buttons().press(MouseButton::Left);
        self.wait(seconds);
        self.buttons().release(MouseButton::Left);
        self.frame();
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

    /// Past the cards that come up first.
    fn skip_lessons(&mut self) {
        self.run().lessons = 0;
        *self.0.world_mut().resource_mut::<Menu>() = Menu::default();
    }
}

#[test]
fn the_first_ride_ends_at_the_halt() {
    let mut game = Game::begin(KeyCode::KeyE);
    game.wait_until(60.0, |game| {
        game.run().journey == Journey::Docked(Stop::Halt)
    });
    assert!(game.run().is_burning());
    let world = game.0.world_mut();
    let count = world.query::<&Rich>().iter(world).count();
    assert!(count > 8, "only {count} things to hit");
}

#[test]
fn coal_goes_into_the_fire_by_hand() {
    let mut game = Game::begin(KeyCode::KeyE);
    let stove = game.run().belongings[0].tile();
    game.put(stove + Vec2::new(0.6, 1.1), FLOOR, true);
    let (coal, heat) = (game.run().coal, game.run().heat);
    game.click(stove, 0.7);
    game.wait(0.6);
    assert!(game.run().coal < coal);
    assert!(game.run().heat > heat);
}

#[test]
fn a_blueprint_is_filled_piece_by_piece() {
    let mut game = Game::begin(KeyCode::KeyE);
    let cost = Kind::Workbench.make().cost;
    let mut run = game.run();
    (run.wood, run.scrap) = (cost.wood, cost.scrap);
    let bench = run.settle(Kind::Workbench, Place::new(0, 3), Cost::default());
    game.put(bench.tile() + Vec2::new(1.4, 0.0), FLOOR, true);
    game.click(bench.tile(), 0.1);
    game.wait(0.6);
    assert!(!game.run().has_built(Kind::Workbench));
    assert!(game.run().project(Socket::Thing(bench.id)).is_some());
    game.click(bench.tile(), 3.0);
    game.wait(0.6);
    assert!(game.run().has_built(Kind::Workbench));
    assert_eq!((game.run().wood, game.run().scrap), (0, 0));
}

#[test]
fn what_is_hit_outside_comes_home() {
    let mut game = Game::begin(KeyCode::KeyE);
    game.wait_until(60.0, |game| {
        game.run().journey == Journey::Docked(Stop::Halt)
    });
    let world = game.0.world_mut();
    let heap = world
        .query::<(&Rich, &Pos)>()
        .iter(world)
        .find(|(rich, _)| rich.kind == RichKind::Coal)
        .map(|(_, at)| at.tile)
        .unwrap();
    game.put(heap + Vec2::new(0.0, 0.9), 0.0, false);
    game.click(heap, 4.0);
    game.wait(1.5);
    let carried = game.run().me.bag.len();
    assert!(carried > 1, "the bag holds {carried}");
    let coal = game.run().coal;
    game.put(Vec2::new(2.0, 6.0), FLOOR, true);
    game.wait(4.0);
    assert!(game.run().me.bag.is_empty());
    assert!(game.run().coal > coal);
}

#[test]
fn whoever_kills_the_driver_has_won() {
    let mut game = Game::begin(KeyCode::Digit3);
    game.skip_lessons();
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
        KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyE, KeyE, Space, KeyB, KeyF, KeyR, KeyQ,
        KeyX, Digit1,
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
            run.heat = run.heat.max(40.0);
            if let Some(kind) = game.0.world().resource::<Menu>().kind {
                seen.push(kind);
            }
        }
        assert!(seen.contains(&MenuKind::Learn));
    }
}
