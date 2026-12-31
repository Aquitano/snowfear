//! Plays the game without a window. Keys go down and up like they do for a person, and the clock
//! runs in steps of one frame.

use std::time::Duration;

use bevy::{ecs::schedule::SingleThreadedExecutor, prelude::*, time::TimeUpdateStrategy};

use crate::{
    arms::{Gun, Item},
    art::{Art, creatures::read_creatures, models::FLOOR},
    bodies::Body,
    choices::Choice,
    cold::Exposure,
    controls::{Fingers, read_hands},
    dread::{Face, spawn_face},
    effects::{Banner, Effects, Fades, Say},
    eyes::{Gaze, Heading},
    fire::{Fire, Heat, Notch},
    flare::BurningFlare,
    furnish::{What, walkable_near},
    goal::{Entry, Page, Wish},
    ground::Ground,
    haunt::{Haunt, Intruder, Stolen},
    interact::{Action, Target},
    intro::{Opening, Passing},
    iso::{Pos, screen_to_tile_direction},
    journey::{Motion, ride_lasts},
    learn::{Card, Recipe},
    legacy::Legacy,
    loot::{Chance, Drop, Rich, RichKind},
    lying_fire::{LyingFire, OfTheFire},
    menu::{Menu, MenuKind, Mouse},
    mouse::Aim,
    player::{DASH_RESTS, Player},
    rime::Crystal,
    rival::{Phase, Rival},
    room::{Shown, When},
    run::{Belonging, Ending, Journey, Loot, Run, SEATS, Screen, Socket, Toll},
    salvage::{PANEL_WOOD, Panel},
    station::{Door, Sleeps, Works},
    stops::{Land, Stop},
    strangers::{Breed, OUTSIDE_THE_DOOR, Stranger, new_stranger, spawn_stranger},
    train::{
        CAR_PITCH, CARS, CRATES, Compartment, Cost, Kind, Place, TRAIN_WIDTH, WINDOWS, car_at,
        car_start,
    },
    tryout::{Extras, Try},
    turns::sit_down,
    view::{Mood, Outlook},
    visitors::Near,
    volume::{Dial, Volume},
};

mod city;
mod districts;
mod fights;
mod ice;
mod institute;
mod legacy;
#[cfg(feature = "measure")]
mod measure;
mod patrol;
mod properties;
mod reactor;
mod spots;
mod together;
mod twitches;
mod updates;
mod upgrades;
mod woods;
mod works;
mod workshop;

const FRAME: f32 = 1.0 / 60.0;

/// The game without a window, with a picture every so often.
fn computer(frame: Duration) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, bevy::state::app::StatesPlugin))
        .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .insert_resource(Art::blank())
        .add_plugins(crate::rules);
    // The world of a test is so small that handing it to other threads costs more than it saves.
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
    app
}

struct Game(App);

/// The keyboards and mice of several people who play in one world.
#[derive(Resource, Default)]
struct Hands {
    seat: usize,
    all: [(ButtonInput<KeyCode>, ButtonInput<MouseButton>); SEATS],
}

impl Game {
    /// Begins at the title with the given key.
    fn begin(key: KeyCode) -> Self {
        let mut game = Self::at_the_title();
        game.tap(key);
        if game.open_page() == Some(MenuKind::Lands) {
            game.tap(KeyCode::Enter);
        }
        game.wait_until(20.0, |game| game.is_in_control());
        game.wait(0.1);
        game
    }

    /// Later in a round, past the cards that come up first.
    fn later_on() -> Self {
        let mut game = Self::begin(KeyCode::Digit2);
        game.skip_lessons();
        game
    }

    fn at_the_title() -> Self {
        Self::at_the_title_of(computer(Duration::from_secs_f32(FRAME)))
    }

    fn at_the_title_of(app: App) -> Self {
        let mut game = Self(app);
        game.wait(0.1);
        game.run().legacy = Legacy::default();
        game.0.world_mut().resource_mut::<Opening>().seen = true;
        game
    }

    /// At the title with so many people at one computer. `sit` says whose hands the keys are.
    fn with_so_many(players: usize) -> Self {
        Self::at_the_title().and_so_many(players)
    }

    fn and_so_many(self, players: usize) -> Self {
        let mut game = self;
        if players > 1 {
            let world = game.0.world_mut();
            world.insert_resource(Extras::new(players - 1));
            world.insert_resource(Hands::default());
            world.resource_mut::<NextState<Screen>>().set(Screen::Title);
            game.0.update();
            assert_eq!(game.run().players(), players);
        }
        game
    }

    /// From here on everything is about this player: the keys, `Run::me`, and where they are.
    fn sit(&mut self, who: usize) {
        let world = self.0.world_mut();
        if !world.contains_resource::<Hands>() {
            return;
        }
        world.resource_scope(|world, mut hands: Mut<Hands>| {
            let before = std::mem::replace(&mut hands.seat, who);
            for seat in [before, who] {
                let (keys, buttons) = &mut hands.all[seat];
                std::mem::swap(&mut *world.resource_mut(), keys);
                std::mem::swap(&mut *world.resource_mut(), buttons);
            }
        });
        sit_down(world, who);
    }

    fn frame(&mut self) {
        let seat = self.0.world().get_resource::<Hands>().map(|it| it.seat);
        if seat.is_some() {
            // A guest leaving does not renumber the seats after theirs.
            for who in self.run().taken().skip(1) {
                self.sit(who);
                let world = self.0.world_mut();
                world.run_system_cached(read_hands).unwrap();
                let deeds = world.resource_mut::<Fingers>().take();
                world.resource_mut::<Extras>().does(who, deeds);
                self.let_go_of_taps();
            }
        }
        self.sit(0);
        #[cfg(feature = "measure")]
        measure::update(&mut self.0);
        #[cfg(not(feature = "measure"))]
        self.0.update();
        self.let_go_of_taps();
        self.sit(seat.unwrap_or(0));
    }

    fn let_go_of_taps(&mut self) {
        self.keys().clear();
        self.buttons().clear();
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

    /// The same, and the fire does not go out in the meantime.
    #[track_caller]
    fn stoke_until(&mut self, seconds: f32, mut is_so: impl FnMut(&mut Self) -> bool) {
        self.wait_until(seconds, |game| {
            game.run().fire.fuel = 100.0;
            is_so(game)
        });
    }

    #[track_caller]
    fn get_to(&mut self, stop: Stop, within: f32) {
        self.wait_until(within, |game| game.run().journey == Journey::Docked(stop));
    }

    /// Where such things are to be broken open.
    fn rich(&mut self, kind: RichKind) -> Vec<Vec2> {
        let world = self.0.world_mut();
        let mut rich = world.query::<(&Rich, &Pos)>();
        let rich = rich.iter(world).filter(|(it, _)| it.kind == kind);
        rich.map(|(_, at)| at.tile).collect()
    }

    /// Somebody steps up to them.
    fn send(&mut self, other: Stranger, at: Vec2, height: f32) {
        let world = self.0.world_mut();
        spawn_stranger(&mut world.commands(), &Art::blank(), at, height, other);
        world.flush();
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

    /// Begins from the title page, in the land that is marked first.
    fn set_off(&mut self) {
        self.tap(KeyCode::Enter);
        self.tap(KeyCode::Enter);
    }

    fn aim(&mut self, at: Vec2) {
        self.0.insert_resource(Aim {
            at: Some(at),
            over: Some(at),
            ..default()
        });
    }

    /// Holds the left button on a tile.
    fn work(&mut self, at: Vec2, seconds: f32) {
        self.aim(at);
        self.frame();
        self.hold(KeyCode::KeyE, seconds);
    }

    fn press(&mut self, button: MouseButton, seconds: f32) {
        self.buttons().press(button);
        self.wait(seconds);
        self.buttons().release(button);
        self.frame();
    }

    fn shoot(&mut self, at: Vec2) {
        self.aim(at);
        self.frame();
        self.press(MouseButton::Left, 0.05);
    }

    fn click(&mut self, at: Vec2) {
        self.work(at, 0.05);
    }

    fn open_page(&mut self) -> Option<MenuKind> {
        self.0.world().resource::<Menu>().kind
    }

    /// Opens the page of what one puts up by hand and takes a row.
    fn pick(&mut self, wanted: Entry) {
        self.aim(Vec2::new(20.0, 20.0));
        self.tap(KeyCode::KeyQ);
        self.take_row(Page::Build, wanted);
    }

    fn take_row(&mut self, page: Page, wanted: Entry) {
        let open = self.open_page().and_then(MenuKind::page);
        assert_eq!(open, Some(page));
        let entries = self.run().entries(page);
        let row = entries.iter().position(|entry| *entry == wanted).unwrap();
        self.0.world_mut().resource_mut::<Menu>().cursor = row;
        self.tap(KeyCode::Enter);
        assert_eq!(self.open_page(), None);
    }

    fn place(&mut self) -> Vec2 {
        let world = self.0.world_mut();
        let turn = world.resource::<Run>().turn();
        let mut players = world.query::<(&Player, &Pos)>();
        let mut players = players.iter(world);
        players.find(|(it, _)| it.who == turn).unwrap().1.tile
    }

    fn player(&mut self) -> Player {
        let world = self.0.world_mut();
        let turn = world.resource::<Run>().turn();
        let mut players = world.query::<&Player>();
        let mut players = players.iter(world);
        players.find(|it| it.who == turn).unwrap().clone()
    }

    /// Where something of the train is that cannot be moved.
    fn fixture(&mut self, wanted: Action) -> Vec2 {
        let world = self.0.world_mut();
        let mut options = world.query::<(&Action, &Pos)>();
        let mut found = options.iter(world).filter(|(action, _)| **action == wanted);
        found.next().map(|(_, at)| at.tile).unwrap()
    }

    fn target_action(&mut self) -> Option<Action> {
        let world = self.0.world_mut();
        let turn = world.resource::<Run>().turn();
        let mut players = world.query::<(&Player, &Target)>();
        let mut players = players.iter(world);
        players.find(|(it, _)| it.who == turn).unwrap().1.action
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

    /// As if so many cars had been won long ago.
    fn win_cars(&mut self, cars: usize) {
        let mut run = self.run();
        while run.cars_open < cars {
            run.win_car();
        }
        run.crates.clear();
        run.ice = [0.0; CARS];
        self.frame();
    }

    fn thing(&mut self, kind: Kind) -> Belonging {
        let run = self.run();
        *run.belongings.iter().find(|it| it.kind == kind).unwrap()
    }

    /// Stands in front of a thing with the pointer on it.
    fn stand_at(&mut self, kind: Kind) -> Vec2 {
        let at = self.thing(kind).tile();
        let beside = walkable_near(&self.run(), at).as_vec2() + 0.5;
        self.put(beside, FLOOR, true);
        self.aim(at);
        self.frame();
        at
    }

    fn screen(&mut self) -> Screen {
        *self.0.world().resource::<State<Screen>>().get()
    }

    fn put(&mut self, tile: Vec2, height: f32, aboard: bool) {
        let world = self.0.world_mut();
        let turn = world.resource::<Run>().turn();
        let mut players = world.query::<(&mut Player, &mut Pos)>();
        let (mut player, mut pos) = players
            .iter_mut(world)
            .find(|(it, _)| it.who == turn)
            .unwrap();
        player.aboard = aboard;
        *pos = Pos::at(tile, height);
    }

    fn is_in_control(&mut self) -> bool {
        self.screen() == Screen::Playing && !self.0.world().resource::<Opening>().is_on()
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
        game.get_to(Stop::Halt, 60.0);
        game
    }

    /// Twice each, which makes up for how tough a boss is.
    fn upgrade_weapons(&mut self) {
        self.run().for_each(|run| run.me.forged = [2; 9]);
    }

    /// Standing at a stop where the country has become hard, with the other train far away.
    fn at_a_hard_stop(stop: Stop) -> Self {
        let mut game = Self::later_on();
        game.arrive_late(stop);
        game
    }

    fn arrive_late(&mut self, stop: Stop) {
        let mut run = self.run();
        run.trips = 8;
        run.rival = Rival::new(run.legacy).resting();
        run.fire = Fire::burning(90.0);
        run.journey = Journey::leg(stop, 12.0);
        self.wait_until(30.0, |game| game.run().is_docked());
    }

    fn strangers_aboard(&mut self) -> Vec<Breed> {
        let world = self.0.world_mut();
        let mut strangers = world.query::<&Stranger>();
        let aboard = strangers.iter(world).filter(|other| other.aboard);
        aboard.map(|other| other.breed).collect()
    }

    /// Where everybody stands who is not aboard, and whether somebody can stand there.
    fn strangers_outside(&mut self) -> Vec<(Vec2, bool)> {
        let world = self.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        let ground = world.resource::<Ground>();
        strangers
            .iter(world)
            .filter(|(other, _)| !other.aboard)
            .map(|(_, at)| {
                let is_open = ground.is_open(at.tile.floor().as_ivec2(), false);
                (at.tile, is_open)
            })
            .collect()
    }

    /// Past the cards that come up first.
    fn skip_lessons(&mut self) {
        self.run().me.lessons = 0;
        *self.0.world_mut().resource_mut::<Menu>() = Menu::default();
    }
}

#[test]
fn walk_straight_across_every_platform_step_without_spending_a_dash() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    for car in 0..CARS {
        let y = car_start(car) + 7.5;
        game.put(Vec2::new(3.35, y), FLOOR, true);
        for (aboard, keys) in [
            (false, [KeyCode::KeyD, KeyCode::KeyS]),
            (true, [KeyCode::KeyA, KeyCode::KeyW]),
        ] {
            game.hold_only(&keys);
            game.wait_until(0.7, |game| game.player().aboard == aboard);
            game.hold_only(&[]);
            game.frame();
            assert_eq!(game.run().me.is_out, !aboard);
            assert_eq!(game.player().rests, 0.0);
            assert!((game.place().y - y).abs() < 0.05);
            let tile = game.place();
            let ground = game.0.world().resource::<Ground>();
            for cell in Ground::body_cells(tile) {
                assert!(ground.is_open(cell, aboard), "car {car} at {cell}");
            }
        }
    }
}

#[test]
fn the_floor_stays_lit_under_a_reversing_carriage_cutaway() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    let roofs = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut roofs = [0.; CARS];
        let mut lit = [false; CARS];
        let mut parts = world.query::<(
            &Shown,
            &Visibility,
            Option<&Sprite>,
            Has<crate::room::Hangs>,
        )>();
        for (part, visible, sprite, lamp) in parts.iter(world) {
            if *visible != Visibility::Hidden {
                if matches!(part.when, When::Hull { .. }) {
                    roofs[part.car] = sprite.unwrap().color.alpha();
                }
                if lamp {
                    lit[part.car] = true;
                }
            }
        }
        for (i, alpha) in roofs.iter().enumerate() {
            assert_eq!(lit[i], *alpha < 1.);
        }
        roofs
    };
    game.put(Vec2::new(5.5, 7.5), 0., false);
    game.wait(0.5);
    assert_eq!(roofs(&mut game), [1.; CARS]);
    game.hold_only(&[KeyCode::KeyW, KeyCode::KeyA]);
    game.wait_until(0.6, |g| g.player().aboard);
    game.hold_only(&[]);
    game.wait(0.05);
    let half = roofs(&mut game);
    assert!(0. < half[0] && half[0] < half[1] && half[1] < 1.);
    game.hold_only(&[KeyCode::KeyS, KeyCode::KeyD]);
    game.wait_until(0.6, |g| !g.player().aboard);
    game.hold_only(&[]);
    game.wait(0.5);
    assert_eq!(roofs(&mut game), [1.; CARS]);
    game.hold_only(&[KeyCode::KeyW, KeyCode::KeyA]);
    game.wait_until(0.6, |g| g.player().aboard);
    game.hold_only(&[]);
    game.wait(0.5);
    assert_eq!(roofs(&mut game), [0.; CARS]);
}

#[test]
fn a_running_start_can_dash_onto_a_train_but_walking_along_it_does_not_board() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(4.35, 6.0), 0.0, false);
    game.hold_only(&[KeyCode::KeyA, KeyCode::KeyS]);
    game.wait(0.6);
    assert!(!game.player().aboard);
    game.put(Vec2::new(5.85, 7.4), 0.0, false);
    game.hold_only(&[KeyCode::KeyW, KeyCode::KeyA]);
    game.keys().press(KeyCode::Space);
    game.frame();
    game.keys().release(KeyCode::Space);
    assert!(game.player().is_dashing());
    game.hold_only(&[]);
    game.wait(0.3);
    assert!(game.player().aboard);
    assert!(game.place().x < TRAIN_WIDTH);
}

#[test]
fn the_way_out_and_in_is_the_key_for_jumping() {
    let mut game = Game::at_the_halt();
    game.put(Vec2::new(TRAIN_WIDTH - 0.4, 7.4), FLOOR, true);
    game.tap(KeyCode::KeyE);
    assert!(game.player().aboard, "not by using something beside it");
    game.tap(KeyCode::Space);
    assert!(!game.player().aboard, "goes out");
    game.wait(0.3);
    game.tap(KeyCode::Space);
    assert!(game.player().aboard, "and in again");
}

#[test]
fn the_dead_train_wakes_with_the_first_coal_and_drives_to_the_halt() {
    let mut game = Game::begin(KeyCode::Enter);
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
    game.get_to(Stop::Halt, 60.0);
    let world = game.0.world_mut();
    let count = world.query::<&Rich>().iter(world).count();
    assert!(count > 8, "only {count} things to break open");
}

#[test]
fn a_train_without_fire_stands_until_somebody_feeds_it() {
    let mut game = Game::later_on();
    game.run().fire.fuel = 0.5;
    game.wait(12.0);
    let journey = game.run().journey;
    game.wait(2.0);
    assert_eq!(game.run().journey, journey);
    assert!(game.run().is_cold_in(0));
}

#[test]
fn whoever_only_throws_in_coal_at_full_loses_the_boiler() {
    let mut game = Game::later_on();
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
    assert_eq!(game.run().me.goal, None);
    assert_eq!((game.run().wood, game.run().scrap), (0, 0));
}

#[test]
fn what_is_broken_open_outside_comes_home() {
    let mut game = Game::at_the_halt();
    let heap = game.rich(RichKind::Coal)[0];
    game.put(heap + Vec2::new(0.0, 0.9), 0.0, false);
    game.work(heap, 4.0);
    game.wait(1.5);
    let carried = game.run().me.bag.len();
    assert!(carried > 1, "the bag holds {carried}");
    let coal = game.run().coal;
    game.put(Vec2::new(2.6, 7.4), FLOOR, true);
    game.wait(2.0);
    assert_eq!(game.run().me.bag.len(), carried, "nothing falls out of it");
    let stores = game.fixture(Action::Stores);
    game.work(stores, 0.1);
    game.wait(0.5);
    let left = game.run().me.bag.len();
    assert!(left < carried && left > 0, "piece by piece: {left}");
    game.work(stores, 3.0);
    assert!(game.run().me.bag.is_empty());
    assert!(game.run().coal > coal);
}

/// Whoever comes in from the cold throws what they carry straight into the fire or a blueprint.
#[test]
fn what_is_in_the_bag_is_used_before_the_stores() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Workbench.make().cost;
    let mut run = game.run();
    run.fire = Fire::burning(20.0);
    (run.coal, run.wood, run.scrap) = (2, 1, 0);
    run.me.bag = vec![
        Loot::Coal,
        Loot::Wood,
        Loot::Scrap,
        Loot::Scrap,
        Loot::Scrap,
    ];
    let bench = run.settle(
        Kind::Workbench,
        Place::new(0, 3),
        Cost {
            wood: cost.wood - 2,
            scrap: 0,
        },
    );
    let stove = run.stove().tile;
    game.put(stove + Vec2::new(0.4, 1.6), FLOOR, true);
    game.work(stove, 0.05);
    game.wait(0.4);
    assert!(!game.run().me.bag.contains(&Loot::Coal));
    assert_eq!(game.run().coal, 2);
    game.work(bench.tile(), 2.5);
    game.wait(0.6);
    assert!(game.run().has_built(Kind::Workbench));
    assert!(game.run().me.bag.is_empty() && game.run().wood == 0);
}

/// Whatever is outlined gives way, also at the end of the arm.
#[test]
fn the_bar_reaches_what_the_prompt_offers() {
    let mut game = Game::at_the_halt();
    let mut crates = game.rich(RichKind::Crate).into_iter();
    let crate_at = crates.find(|at| at.x > TRAIN_WIDTH).unwrap();
    for away in [1.0, 1.6, 1.9, 2.5] {
        game.put(crate_at + Vec2::Y * away, 0.0, false);
        game.aim(crate_at);
        game.wait(0.1);
        assert_eq!(game.target_action(), Some(Action::Rich), "at {away}");
    }
    game.work(crate_at, 0.6);
    assert!(!game.rich(RichKind::Crate).contains(&crate_at));
    // A wall is only one tile thick.
    let locker = game.rich(RichKind::Locker)[0];
    let ground = game.0.world().resource::<Ground>();
    let wall = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .find(|side| ground.cover.contains(&(locker + *side).floor().as_ivec2()));
    game.put(locker + wall.unwrap() * 1.9, 0.0, false);
    game.aim(locker);
    game.wait(0.1);
    assert_eq!(game.target_action(), None, "through the wall");
}

#[test]
fn a_press_does_one_thing_and_only_what_it_is_meant_for() {
    let mut game = Game::at_the_halt();
    game.run().trips = 3;
    let place = Place::new(0, 3);
    let bench = game
        .run()
        .settle(Kind::Workbench, place, Kind::Workbench.make().cost);
    game.frame();
    // Beside the bench, but with the pointer elsewhere.
    game.stand_at(Kind::Workbench);
    let here = game.place();
    game.aim(here + Vec2::new(0.0, 3.5));
    game.press(MouseButton::Right, 3.0);
    let whole = game.run().belonging(bench.id).copied();
    assert_eq!(whole.map(|it| it.cracks), Some(0), "not broken by the way");
    // The key that takes a row does not put the thing down as well.
    game.tap(KeyCode::KeyQ);
    game.wait(0.6);
    let rows = game.run().entries(Page::Build);
    let stool = rows
        .iter()
        .position(|it| *it == Entry::Wish(Wish::Build(Kind::Stool)));
    game.0.world_mut().resource_mut::<Menu>().cursor = stool.unwrap();
    game.tap(KeyCode::KeyE);
    assert_eq!(game.open_page(), None);
    assert!(game.player().placing.is_some(), "still in the hands");
}

#[test]
fn pointing_at_the_door_while_running_past_shows_where_space_will_land() {
    use crate::{iso::project, mouse::Cursor, own::Own, train::side_door};

    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    let door = side_door(7.0);
    let beside = door + Vec2::X * 0.7;
    game.put(beside, 0.0, false);
    // Run parallel to the train. Space would ordinarily dash.
    game.keys().press(KeyCode::KeyA);
    game.keys().press(KeyCode::KeyS);
    game.frame();
    let preview = |game: &Game| game.0.world().resource::<Own>().target.crossing;
    assert!(preview(&game).is_none());
    // One key alone runs aslant, and still means the door when nothing is after anybody.
    game.keys().release(KeyCode::KeyA);
    game.keys().release(KeyCode::KeyS);
    game.keys().press(KeyCode::KeyW);
    game.put(beside - Vec2::Y * 0.5, 0.0, false);
    game.frame();
    assert!(preview(&game).is_some());
    game.keys().release(KeyCode::KeyW);
    game.keys().press(KeyCode::KeyA);
    game.keys().press(KeyCode::KeyS);
    game.put(beside, 0.0, false);
    game.0
        .insert_resource(Cursor::at(project(door, FLOOR + 26.0)));
    game.frame();
    let landing = preview(&game).unwrap().landing();
    game.keys().press(KeyCode::Space);
    game.frame();
    assert!(game.player().aboard);
    assert_eq!(game.place(), landing.tile);
    assert_eq!(landing.height, FLOOR);
    game.put(beside + Vec2::X * 3.0, 0.0, false);
    game.frame();
    assert!(preview(&game).is_none(), "pointing cannot board from afar");
}

#[test]
fn the_whistle_wakes_only_those_near_the_train() {
    for (x, hears) in [(8.5, true), (19.5, false)] {
        let mut game = Game::at_the_halt();
        let walker = game.stand_there(Breed::Walker, Vec2::new(x, 7.5), false);
        game.tap(KeyCode::KeyH);
        let other = game.0.world().get::<Stranger>(walker).unwrap();
        assert_eq!(other.is_awake(), hears, "walker at {x}");
    }
}

fn recovering_from_a_dodge(seconds_left: f32) -> Game {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(7.5, 7.5), 0.0, false);
    game.keys().press(KeyCode::KeyD);
    game.tap(KeyCode::Space);
    game.keys().release(KeyCode::KeyD);
    game.wait_until(1.0, |game| game.player().rests <= seconds_left);
    assert!(game.player().rests > 0.0);
    game
}

#[test]
fn a_second_dodge_can_be_tapped_just_before_the_first_recovers() {
    let mut game = recovering_from_a_dodge(0.1);
    game.keys().press(KeyCode::KeyA);
    game.keys().press(KeyCode::Space);
    game.frame();
    game.keys().release(KeyCode::KeyA);
    game.keys().release(KeyCode::Space);

    // The feet have turned again by the time the dodge starts.
    game.keys().press(KeyCode::KeyD);
    game.wait_until(0.2, |game| {
        assert!(!game.player().is_dashing());
        game.player().rests <= FRAME
    });
    game.frame();
    let dash = game.player().dash.expect("the tap should still count");
    assert_eq!(dash.way, screen_to_tile_direction(Vec2::NEG_X));
    game.wait(DASH_RESTS + 0.1);
    assert_eq!(game.player().rests, 0.0);
}

#[test]
fn holding_space_too_early_does_not_repeat_a_dodge() {
    let mut game = recovering_from_a_dodge(0.15);
    game.hold(KeyCode::Space, 0.3);
    assert_eq!(game.player().rests, 0.0);
}

#[test]
fn pausing_forgets_the_next_dodge() {
    let mut game = recovering_from_a_dodge(0.1);
    game.tap(KeyCode::Space);
    assert!(game.player().queued_dash.is_some());
    game.tap(KeyCode::Escape);
    assert_eq!(game.open_page(), Some(MenuKind::Pause));
    game.tap(KeyCode::Escape);
    game.wait(0.2);
    assert_eq!(game.player().rests, 0.0);
}

#[test]
fn a_fresh_press_at_the_door_replaces_a_queued_dodge() {
    let mut game = recovering_from_a_dodge(0.1);
    game.tap(KeyCode::Space);
    assert!(game.player().queued_dash.is_some());
    game.put(Vec2::new(TRAIN_WIDTH + 0.7, 7.5), 0.0, false);
    game.tap(KeyCode::Space);
    assert!(game.player().aboard);
    game.wait(0.2);
    assert_eq!(game.player().rests, 0.0);
}

#[test]
fn an_early_jump_between_trains_does_not_queue_a_dodge() {
    let mut game = Game::later_on();
    game.meet();
    game.put(Vec2::new(1.5, 7.5), FLOOR, true);
    game.tap(KeyCode::Space);
    game.wait_until(1.0, |game| game.player().rests <= 0.1);
    assert!(game.player().rests > 0.0);
    game.put(Vec2::new(3.5, 7.5), FLOOR, true);
    game.tap(KeyCode::Space);
    game.wait(0.2);
    assert_eq!(game.player().rests, 0.0);
    assert!(game.player().leap.is_none());
    game.tap(KeyCode::Space);
    assert!(game.player().leap.is_some());
}

#[test]
fn a_dodge_beside_the_door_stays_a_dodge() {
    let mut game = Game::at_the_halt();
    let beside = Vec2::new(TRAIN_WIDTH + 0.7, 7.9);
    game.clear_the_deck();
    let hunter = new_stranger(Breed::Walker, false).hunt_at_once();
    let at = Vec2::new(TRAIN_WIDTH + 5.0, 6.2);
    game.send(hunter, at, 0.0);
    game.put(beside, 0.0, false);
    game.wait(0.3);
    // Along the train, and not at the door.
    game.keys().press(KeyCode::KeyA);
    game.tap(KeyCode::Space);
    assert!(!game.player().aboard);
    game.keys().release(KeyCode::KeyA);
    game.wait(0.2);
    // Straight at it, while the legs still rest from the dodge.
    game.put(Vec2::new(TRAIN_WIDTH + 0.7, 7.1), 0.0, false);
    game.keys().press(KeyCode::KeyW);
    game.keys().press(KeyCode::KeyA);
    game.wait(0.1);
    game.tap(KeyCode::Space);
    assert!(game.player().aboard, "in, away from it");
}

/// The cupboard of the second car is carried off, turned, and broken up in its new place.
#[test]
fn a_cupboard_is_moved_turned_and_broken_up() {
    let mut game = Game::at_the_halt();
    game.run().trips = 1;
    game.run().fire = Fire::burning(500.0);
    // With the forge aboard as well, which is hard to reach around.
    game.win_cars(CARS);
    let before = game.thing(Kind::Cabinet);
    game.stand_at(Kind::Cabinet);
    game.tap(KeyCode::KeyQ);
    game.tap(KeyCode::KeyR);
    let to = Vec2::new(0.5, 14.5);
    game.aim(to);
    game.frame();
    game.press(MouseButton::Left, 0.05);
    let after = game.thing(Kind::Cabinet);
    assert_eq!((after.tile(), after.place.turned), (to, true));
    assert!(!before.place.turned && !after.is_lifted);

    let wood = game.run().stored(Loot::Wood);
    game.stand_at(Kind::Cabinet);
    for _ in 0..3 {
        game.press(MouseButton::Right, 0.05);
        game.wait(1.0);
    }
    let run = game.run();
    assert!(run.belongings.iter().all(|it| it.kind != Kind::Cabinet));
    game.wait(3.0);
    assert_eq!(game.run().holds(Loot::Wood), wood + 3);
}

/// The second stop shows what a flare does before the player owns one.
#[test]
fn nothing_steps_into_the_light_of_a_flare() {
    let mut game = Game::at_the_halt();
    game.run().trips = 0;
    game.run().depart(Stop::Post);
    game.run().fire = Fire::burning(500.0);
    game.get_to(Stop::Post, 90.0);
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
    let light = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut lights = world.query_filtered::<(), With<BurningFlare>>();
        lights.iter(world).count()
    };
    game.clear_the_deck();
    let burn = light(&mut game);
    game.aim(Vec2::new(9.0, 9.0));
    game.tap(KeyCode::KeyF);
    game.wait(0.6);
    assert_eq!((game.run().me.flares, light(&mut game)), (2, burn + 1));
}

/// The left button does what the pointer is on, and never both things in one press.
#[test]
fn one_key_works_and_the_left_button_shoots() {
    let mut game = Game::later_on();
    let stove = game.run().stove().tile;
    let me = stove + Vec2::new(0.4, 1.2);
    game.put(me, FLOOR, true);
    game.run().fire.fuel = 20.0;
    let left = |game: &mut Game| (game.run().coal, game.run().me.gun().unwrap().loaded);
    let (coal, loaded) = left(&mut game);
    game.work(stove, 0.05);
    game.wait(0.5);
    assert_eq!(left(&mut game), (coal - 1, loaded));
    // The key stays down while the pointer leaves the stove.
    game.aim(stove);
    game.frame();
    game.keys().press(KeyCode::KeyE);
    game.wait(0.05);
    game.aim(Vec2::new(2.0, 8.0));
    game.wait(0.05);
    game.keys().release(KeyCode::KeyE);
    game.wait(0.5);
    let (coal, loaded_now) = left(&mut game);
    assert_eq!(loaded_now, loaded);
    game.shoot(Vec2::new(2.0, 8.0));
    assert_eq!(left(&mut game), (coal, loaded - 1));
    // Also with the pointer on something that one can use.
    game.wait(0.5);
    game.shoot(stove);
    assert_eq!(left(&mut game), (coal, loaded - 2));
}

#[test]
fn a_ride_can_go_through_a_tunnel_and_out_again() {
    let mut game = Game::later_on();
    game.run().fire.fuel = 100.0;
    let darkness = |game: &mut Game| game.0.world().resource::<Motion>().darkness;
    game.stoke_until(60.0, |game| darkness(game) == 1.0);
    assert!(game.run().is_lit(0), "the lamps stay on");
    game.wait_until(60.0, |game| darkness(game) == 0.0);
    assert!(matches!(game.run().journey, Journey::Leg { .. }));
}

/// Drives into a tunnel that does not end.
fn swallowed() -> Game {
    let mut game = Game::later_on();
    game.run().tries.wants_throat = true;
    let world = game.0.world_mut();
    world.resource_mut::<Motion>().meet_a_tunnel();
    game.stoke_until(30.0, |game| game.run().throat.is_some());
    game
}

#[test]
fn a_tunnel_without_an_end_lets_a_slow_train_go() {
    let mut game = swallowed();
    let left = |game: &mut Game| match game.run().journey {
        Journey::Leg { left, .. } => left,
        _ => 0.0,
    };
    let before = left(&mut game);
    game.wait(14.0);
    assert!(game.run().throat.is_some());
    assert_eq!(left(&mut game), before, "it gets no closer to the stop");
    game.run().fire.notch = Notch::Low;
    game.stoke_until(50.0, |game| game.run().throat.is_none());
    assert!(game.strangers_aboard().is_empty());
    game.run().fire.notch = Notch::Normal;
    game.stoke_until(60.0, |game| game.run().is_docked());
}

#[test]
fn whoever_flees_through_a_tunnel_without_an_end_has_it_aboard() {
    let mut game = swallowed();
    game.stoke_until(45.0, |game| game.run().throat.is_none());
    assert_eq!(game.strangers_aboard(), [Breed::Double]);
}

#[test]
fn whoever_turns_their_back_to_the_fire_gets_rid_of_what_sits_on_it() {
    let mut game = Game::later_on();
    game.run().intruder = None;
    let stove = game.run().stove().tile;
    let beside = walkable_near(&game.run(), stove + Vec2::new(1.2, 0.6)).as_vec2() + 0.5;
    game.put(beside, FLOOR, true);
    game.run().saddle();
    let whole = game.run().me.warmth;
    let away = (beside - stove).normalize();
    game.aim(beside - away * 2.0);
    game.wait(6.0);
    game.run().fire.fuel = 50.0;
    assert!(game.run().me.rider.is_some(), "it does not mind their face");
    assert!(game.run().me.warmth < whole - 4.0, "beside a good fire");
    game.aim(beside + away * 2.0);
    game.wait(3.0);
    assert!(game.run().me.rider.is_none());
    assert_eq!(game.strangers_aboard(), [Breed::Crawler]);
}

#[test]
fn a_fire_that_lies_only_warms_the_needle_and_breaks_when_it_is_struck() {
    let mut game = Game::at_the_halt();
    game.run().tries.wants_fire = true;
    game.run().trips = 8;
    game.run().depart(Stop::Yard);
    game.run().journey = Journey::leg(Stop::Yard, 14.0);
    game.wait_until(40.0, |game| {
        game.run().fire.fuel = 50.0;
        game.run().is_docked()
    });
    game.clear_the_deck();
    let world = game.0.world_mut();
    let mut fires = world.query_filtered::<&Pos, With<LyingFire>>();
    let fire = fires.single(world).expect("one burns there").tile;

    game.run().me.warmth = 60.0;
    game.put(fire + Vec2::X * 1.2, 0.0, false);
    game.aim(fire);
    let felt = game.run().felt_share();
    game.wait(5.0);
    assert!(game.run().felt_share() > felt + 20.0);
    assert!(game.run().me.warmth < 50.0);
    game.put(fire + Vec2::X * 5.0, 0.0, false);
    game.wait(0.1);
    assert_eq!(game.run().felt_share(), game.run().warmth_share());

    game.put(fire + Vec2::X * 1.2, 0.0, false);
    game.press(MouseButton::Right, 0.3);
    let world = game.0.world_mut();
    let mut fires = world.query_filtered::<(), Or<(With<LyingFire>, With<OfTheFire>)>>();
    assert!(fires.iter(world).next().is_none(), "nor its light");
    let ground = world.resource::<Ground>();
    let cell = fire.floor().as_ivec2();
    assert!(ground.is_open(cell, false), "nothing stands there any more");
    let mut strangers = world.query::<&Stranger>();
    assert!(
        strangers
            .iter(world)
            .any(|other| other.breed == Breed::Double)
    );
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
fn killing_the_rival_driver_does_not_end_the_round() {
    let mut game = Game::begin(KeyCode::Digit3);
    game.skip_lessons();
    game.run().rival.cars = 1;
    game.run().rival.is_called = true;
    game.wait_until(20.0, |game| game.run().rival.is_beside());
    let world = game.0.world_mut();
    let mut strangers = world.query::<(Entity, &mut Stranger)>();
    let mut others = Vec::new();
    for (entity, mut stranger) in strangers.iter_mut(world) {
        if stranger.breed == Breed::Driver {
            stranger.set_health(0.0);
        } else {
            others.push(entity);
        }
    }
    // The watchdog would shoot some of them, and their bodies would count too.
    for entity in others {
        world.despawn(entity);
    }
    game.wait(0.1);
    assert_eq!(game.run().ending, None);
    let bodies = |game: &mut Game| {
        let world = game.0.world_mut();
        world.query::<&Body>().iter(world).count()
    };
    assert_eq!(bodies(&mut game), 0, "he is still falling");
    game.run().tries.is_unhurt = true;
    game.wait_until(8.0, |game| bodies(game) == 1);
    game.wait(0.5);
    assert_eq!(game.screen(), Screen::Playing, "time to see him lie there");
    game.wait(8.0);
    assert_eq!(game.screen(), Screen::Playing);
    assert_eq!(game.run().legacy.line, 0);
}

fn says(game: &Game, line: &str) -> bool {
    let says = game.0.world().resource::<Messages<Say>>();
    says.iter_current_update_messages()
        .any(|say| say.line == line)
}

#[test]
fn full_fire_can_leave_the_rival_train_behind_after_it_arrives() {
    let mut game = Game::later_on();
    game.meet();
    game.run().fire.notch = Notch::Full;
    let mut told = false;
    game.wait_until(8.0, |game| {
        told |= says(game, "They fall behind.");
        game.run().rival.phase.is_none()
    });
    assert_eq!(game.run().ending, None);
    assert_eq!(game.run().rival.meetings, 1);
    assert!(game.0.world().resource::<Ground>().deck.is_none());
    assert!(told);
}

#[test]
fn empty_fire_cannot_escape_the_rival_train() {
    let mut game = Game::later_on();
    game.meet();
    game.run().fire.fuel = 0.0;
    game.run().fire.notch = Notch::Full;
    game.wait(0.1);
    assert!(game.run().rival.is_beside());
}

#[test]
fn cutting_a_car_loose_makes_the_other_train_shorter() {
    let mut game = Game::later_on();
    game.meet();
    let cars = game.run().rival.cars;
    let lever = Vec2::new(9.0, (cars - 1) as f32 * CAR_PITCH - 0.8);
    game.put(lever - Vec2::Y * 0.8, FLOOR, false);
    game.work(lever, 2.2);
    assert_eq!(game.run().rival.cars, cars - 1);
    assert_eq!(game.run().tally.cars_cut, 1);
}

#[test]
fn whoever_stays_too_long_drives_the_next_train() {
    let mut game = Game::later_on();
    game.meet();
    game.put(Vec2::new(8.0, 4.5), FLOOR, false);
    game.run().rival.phase = Some(Phase::Beside(0.3));
    let skin = game.run().skin();
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    assert_eq!(game.run().ending, Some(Ending::CarriedOff));
    assert_eq!(game.run().legacy.skin, Some(skin));
    assert_eq!(game.run().legacy.progress, default(), "practice start");
    game.wait(2.7);
    game.tap(KeyCode::Enter);
    game.wait_until(12.0, |game| game.open_page() == Some(MenuKind::Lands));
    game.tap(KeyCode::Enter);
    game.wait_until(12.0, |game| game.screen() == Screen::Playing);
    assert_eq!(game.run().driver, skin);
}

#[test]
fn the_other_train_takes_the_fire_before_the_first_word() {
    let mut game = Game::at_the_title();
    game.0.world_mut().resource_mut::<Opening>().seen = false;
    game.set_off();
    game.wait_until(2.0, |game| game.screen() == Screen::Playing);
    let from = game.place();
    game.hold(KeyCode::KeyS, 0.5);
    assert!(game.place().distance(from) > 0.5, "the feet are free");
    assert!(game.run().is_burning() && game.run().is_lit(0));
    game.wait_until(16.0, Game::is_in_control);
    assert!(!game.run().is_burning() && !game.run().is_lit(0));
    assert_eq!(game.0.world().resource::<Motion>().speed, 0.0);
    assert_eq!(game.run().warmth_share().round(), 100.0);
    let world = game.0.world_mut();
    assert_eq!(world.query::<&Passing>().iter(world).count(), 0);
}

#[test]
fn the_stamp_book_remembers_which_page_was_opened() {
    let mut game = Game::at_the_title();
    for (from, button, page) in [
        (MenuKind::Title, Choice::Trophies, MenuKind::Trophies),
        (
            MenuKind::Trophies,
            Choice::StampBook,
            MenuKind::Album(Land::Works),
        ),
    ] {
        let cursor = from
            .choices()
            .iter()
            .position(|choice| *choice == button)
            .unwrap();
        game.0.world_mut().resource_mut::<Menu>().cursor = cursor;
        game.tap(KeyCode::Enter);
        assert_eq!(game.open_page(), Some(page));
    }
    for land in [
        Land::Woods,
        Land::Waste,
        Land::City,
        Land::Ice,
        Land::Institute,
    ] {
        game.tap(KeyCode::KeyS);
        game.tap(KeyCode::Enter);
        assert_eq!(game.open_page(), Some(MenuKind::Album(land)));
    }
    game.tap(KeyCode::Escape);
    assert_eq!(game.open_page(), Some(MenuKind::Trophies));
    let cursor = game.0.world().resource::<Menu>().cursor;
    assert_eq!(MenuKind::Trophies.choices()[cursor], Choice::StampBook);
    game.tap(KeyCode::Escape);
    assert_eq!(game.open_page(), Some(MenuKind::Title));
}

#[test]
fn every_round_begins_with_the_choice_of_a_land() {
    let mut game = Game::at_the_title();
    game.tap(KeyCode::Enter);
    assert_eq!(game.open_page(), Some(MenuKind::Lands));
    assert_eq!(game.screen(), Screen::Title);
    game.tap(KeyCode::Escape);
    assert_eq!(game.open_page(), Some(MenuKind::Title));
    game.tap(KeyCode::Enter);
    assert_eq!(game.open_page(), Some(MenuKind::Lands));
    let rows = MenuKind::Lands.choices();
    let ice = rows.iter().position(|it| *it == Choice::Land(Land::Ice));
    game.0.world_mut().resource_mut::<Menu>().cursor = ice.unwrap();
    game.tap(KeyCode::Enter);
    game.wait_until(5.0, |game| game.screen() == Screen::Playing);
    let run = game.run();
    assert_eq!(run.start, Some(Land::Ice));
    assert_eq!([run.coal, run.wood, run.scrap], Land::Ice.stores());
    let first = Land::Ice.first_stop();
    assert!(matches!(run.journey, Journey::Leg { to, .. } if to == first));
}

/// Whoever has played before has something to learn, but not in the middle of the opening.
#[test]
fn the_opening_comes_before_the_first_lesson() {
    let mut game = Game::at_the_title();
    game.0.world_mut().resource_mut::<Opening>().seen = false;
    game.run().legacy.rounds = 1;
    game.tap(KeyCode::Enter);
    game.tap(KeyCode::Enter);
    while !game.is_in_control() {
        assert_eq!(game.open_page(), None);
        game.wait(0.5);
    }
    game.wait(2.0);
    assert_eq!(game.open_page(), None, "the stove comes first");
    let stove = game.run().stove().tile;
    game.work(stove, 0.6);
    game.wait_until(8.0, |game| game.open_page() == Some(MenuKind::Learn));
    game.wait(0.5);
    game.tap(KeyCode::Digit2);
    assert_eq!(game.open_page(), None);
}

#[test]
fn a_button_that_is_already_down_wakes_the_train() {
    let mut game = Game::at_the_title();
    game.set_off();
    let (stove, coal) = (game.run().stove().tile, game.run().coal);
    game.aim(stove);
    game.keys().press(KeyCode::KeyE);
    game.wait_until(5.0, |game| game.is_in_control());
    game.wait(1.0);
    assert!(game.run().coal < coal);
}

/// Some click once for each piece, and once too often.
#[test]
fn one_click_too_many_does_nothing_to_what_is_just_done() {
    let mut game = Game::later_on();
    game.win_cars(3);
    let press = game.thing(Kind::Press);
    let cost = press.kind.make().cost;
    let mut run = game.run();
    run.belonging_mut(press.id).unwrap().paid = Cost::default();
    (run.wood, run.scrap) = (cost.wood, cost.scrap + 1);
    game.stand_at(Kind::Press);
    for _ in 0..cost.wood + cost.scrap + 2 {
        game.click(press.tile());
        game.wait(0.15);
    }
    game.wait(0.6);
    assert!(game.run().has_built(Kind::Press));
    assert_eq!(game.run().scrap, 1);
    game.click(press.tile());
    assert_eq!(game.run().scrap, 0, "and then it works");
}

#[test]
fn no_coal_is_thrown_into_a_full_stove() {
    let mut game = Game::later_on();
    let mut run = game.run();
    (run.coal, run.fire) = (20, Fire::burning(10.0));
    let stove = run.stove().tile;
    // Long enough for several pieces to be in the air at once.
    game.work(stove, 3.0);
    assert_eq!(game.run().coal, 17);
}

#[test]
fn a_number_on_a_page_leaves_the_weapon_alone() {
    let mut game = Game::later_on();
    let mut run = game.run();
    run.take_gun(Gun::Scattergun);
    let hand = run.me.hand;
    run.me.loading = 0.9;
    game.tap(KeyCode::KeyQ);
    assert_eq!(game.open_page(), Some(MenuKind::Build));
    game.tap(KeyCode::Digit1);
    game.tap(KeyCode::KeyQ);
    assert_eq!((game.open_page(), game.run().me.hand), (None, hand));
    assert!(game.run().me.loading > 0.0);
}

#[test]
fn moving_the_mouse_cannot_change_a_numbered_route() {
    let mut game = Game::at_the_halt();
    let second = game.run().forks[1].stop;
    game.0
        .world_mut()
        .resource_mut::<Menu>()
        .open(MenuKind::Routes);
    game.0.insert_resource(Mouse {
        row: Some(0),
        ..default()
    });
    game.tap(KeyCode::Digit2);
    assert!(matches!(game.run().journey, Journey::Leg { to, .. } if to == second));
}

#[test]
fn a_bench_opens_its_own_page_and_a_new_choice_replaces_what_was_begun() {
    let mut game = Game::later_on();
    let mut run = game.run();
    run.lay_out(Recipe::Flares);
    run.pay(Socket::Job(0, Recipe::Flares), Loot::Wood);
    // The bench opens the page once there is nothing to put in.
    (run.wood, run.scrap) = (0, 0);
    let bench = game.stand_at(Kind::Workbench);
    game.click(bench);
    let edge = Entry::Wish(Wish::Make(Recipe::Edge));
    game.take_row(Page::Station(Kind::Workbench), edge);
    let run = game.run();
    assert_eq!(run.job(Kind::Workbench).unwrap().recipe, Recipe::Edge);
    assert_eq!(run.me.goal, Some(Wish::Make(Recipe::Edge)));
    assert_eq!(run.wood, 1);
}

#[test]
fn a_burst_in_the_works_brings_visitors_one_step_closer_then_goes_quiet() {
    let mut game = Game::at_a_hard_stop(Stop::Yard);
    game.clear_the_deck();
    game.put(Vec2::new(4.5, 3.5), 0.0, false);
    let mut run = game.run();
    run.take_gun(Gun::Nailer);
    run.me.assign(Item::Gun(Gun::Nailer), 0);
    run.me.hand = 0;
    run.me.held_mut(Gun::Nailer).unwrap().loaded = 8;
    game.aim(Vec2::new(4.5, 8.5));
    game.press(MouseButton::Left, 0.8);
    assert!(game.run().visitors.sound > 6.0);
    assert_eq!(game.run().visitors.near, Near::Nowhere);
    game.wait(0.2);
    game.shoot(Vec2::new(4.5, 8.5));
    assert_eq!(game.run().visitors.near, Near::Calling);
    assert_eq!(game.run().visitors.sound, 0.0);
    game.wait(1.0);
    assert_eq!(game.run().visitors.near, Near::Calling);
    game.tap(KeyCode::Space);
    assert!(game.run().visitors.sound > 0.0);
    game.wait(2.0);
    assert_eq!(game.run().visitors.sound, 0.0);
}

#[test]
fn a_watchdog_is_heard_in_the_works_like_any_other_gun() {
    let mut game = Game::at_a_hard_stop(Stop::Yard);
    game.clear_the_deck();
    let mut run = game.run();
    let cost = Kind::Watchdog.make().cost;
    run.place(Kind::Watchdog, Place::new(0, 1), cost);
    run.me.rounds = 10;
    game.put(Vec2::new(1.5, 9.0), FLOOR, true);
    let mut other = new_stranger(Breed::Walker, true).stare(60.0);
    other.set_health(1000.0);
    game.send(other, Vec2::new(1.5, 5.0), FLOOR);
    game.wait(1.0);
    assert!(game.run().me.rounds < 10);
    assert!(game.run().visitors.sound > 1.0);
}

/// Those that only bosses have do something that no other gun does.
#[test]
fn each_gun_of_a_boss_has_a_trick_of_its_own() {
    let arm = |game: &mut Game, gun: Gun| {
        game.clear_the_deck();
        let mut run = game.run();
        run.take_gun(gun);
        run.me.assign(Item::Gun(gun), 0);
        run.me.hand = 0;
        run.me.loading = 0.0;
    };
    let shoot = |game: &mut Game, at: Vec2| {
        game.aim(at);
        game.buttons().press(MouseButton::Left);
        game.wait(0.1);
        game.buttons().release(MouseButton::Left);
    };
    let target = |aboard: bool| {
        let mut other = new_stranger(Breed::Walker, aboard).stare(60.0);
        other.set_health(200.0);
        other
    };
    let hurt = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut strangers = world.query::<&Stranger>();
        let hurt = strangers.iter(world).filter(|it| it.health() < 200.0);
        hurt.count()
    };
    let mut game = Game::later_on();
    let me = Vec2::new(1.9, 5.0);

    // The arc goes around corners that no straight line does.
    arm(&mut game, Gun::Arc);
    game.put(me, FLOOR, true);
    for (x, y) in [(1.9, 6.5), (0.9, 7.5), (2.8, 7.9), (1.2, 9.0)] {
        game.send(target(true), Vec2::new(x, y), FLOOR);
    }
    shoot(&mut game, Vec2::new(1.9, 6.5));
    game.wait(0.5);
    assert_eq!((hurt(&mut game), game.run().me.feats.chain), (4, 4));

    // The blade comes back from the wall and hits whoever stands behind the one who has fired it.
    arm(&mut game, Gun::Saw);
    game.put(me, FLOOR, true);
    game.send(target(true), me - Vec2::X * 1.1, FLOOR);
    shoot(&mut game, me + Vec2::X);
    game.wait(0.5);
    assert_eq!((hurt(&mut game), game.run().me.feats.banked), (1, true));

    // The snow burns, and with it whoever stands beside the one who was hit.
    let mut game = Game::at_the_halt();
    arm(&mut game, Gun::Slag);
    let out_there = Vec2::new(7.5, 7.5);
    game.put(out_there, 0.0, false);
    game.send(target(false), out_there + Vec2::Y * 2.0, 0.0);
    game.send(target(false), out_there + Vec2::new(0.8, 1.8), 0.0);
    shoot(&mut game, out_there + Vec2::Y * 2.0);
    game.wait(1.5);
    assert_eq!(hurt(&mut game), 2);
}

#[test]
fn a_shot_hits_whoever_stands_right_in_front() {
    let mut game = Game::later_on();
    // The muzzle is beside the body only where the hands have been drawn.
    game.0.insert_resource(crate::art::figures::read_figures());
    let me = Vec2::new(1.9, 5.0);
    for gun in Gun::ALL {
        let mut run = game.run();
        run.take_gun(gun);
        run.me.assign(Item::Gun(gun), 0);
        run.me.hand = 0;
        for eighth in 0..8 {
            let prey = me + Vec2::from_angle(eighth as f32 * std::f32::consts::FRAC_PI_4) * 0.8;
            // Until the last shot is over, also when a hit has held everything still for a moment.
            game.clear_the_deck();
            game.wait(1.0);
            // Those who fall here are worth a card, and its page stops the world.
            game.skip_lessons();
            game.put(me, FLOOR, true);
            let mut run = game.run();
            run.me.loading = 0.0;
            run.me.held_mut(gun).unwrap().loaded = 1;
            game.send(new_stranger(Breed::Walker, true), prey, FLOOR);
            game.aim(prey);
            game.buttons().press(MouseButton::Left);
            game.wait(0.1);
            game.buttons().release(MouseButton::Left);
            let world = game.0.world_mut();
            let mut strangers = world.query::<&Stranger>();
            let is_hit = strangers
                .iter(world)
                // Others may already stand at the next stop.
                .filter(|it| it.aboard)
                .all(|it| it.health() < Stranger::most_health(Breed::Walker));
            assert!(is_hit, "{gun:?} {eighth}");
        }
    }
}

#[test]
fn nobody_gets_away_from_what_they_have_not_noticed() {
    for (gap, is_told) in [(599.0, false), (481.0, true)] {
        let mut game = Game::begin(KeyCode::Digit3);
        game.skip_lessons();
        game.run().rival.gap = Some(gap);
        game.wait(0.3);
        game.run().fire.notch = Notch::Full;
        let mut told = false;
        game.wait_until(20.0, |game| {
            let mut run = game.run();
            run.fire.fuel = 100.0;
            run.fire.pressure = 0.0;
            let is_gone = run.rival.gap.is_none();
            told |= says(game, "Its horn is gone.");
            is_gone
        });
        assert_eq!(told, is_told, "{gap}");
    }
}

#[test]
fn a_slow_computer_shows_the_end_as_long_as_a_fast_one() {
    let mut game = Game::later_on();
    let slow = Duration::from_millis(50);
    game.0
        .insert_resource(TimeUpdateStrategy::ManualDuration(slow));
    game.run().ending = Some(Ending::Killed);
    let mut frames = 0;
    while game.screen() != Screen::Over {
        game.frame();
        frames += 1;
    }
    assert!((30..36).contains(&frames), "{frames} frames of a twentieth");
    game.tap(KeyCode::KeyE);
    assert_eq!(game.screen(), Screen::Over, "a tap from the fight");
}

#[test]
fn shots_after_a_death_do_not_skip_the_page_with_the_numbers() {
    let mut game = Game::later_on();
    game.run().ending = Some(Ending::Killed);
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    let mut shoot_for = |shots: u32| {
        for _ in 0..shots {
            for clicked in [true, false] {
                game.0.insert_resource(Mouse {
                    clicked,
                    ..default()
                });
                game.wait(0.05);
            }
        }
        game.screen()
    };
    // The large words are there for about two seconds of them.
    assert_eq!(shoot_for(25), Screen::Over);
    assert_eq!(shoot_for(15), Screen::Title);
}

#[test]
fn walking_does_not_skip_the_middle_of_a_tunnel() {
    let mut game = Game::later_on();
    let place = |game: &mut Game| game.0.world().resource::<Motion>().tunnel;
    game.stoke_until(60.0, |game| place(game).is_some_and(|mouth| mouth > 33.5));
    assert_eq!(game.run().tunnels, 0);
    // The middle was a hair away, and one step along the car puts it behind the player.
    let mouth = place(&mut game).unwrap();
    game.put(Vec2::new(2.0, mouth - 32.0 - 0.2), FLOOR, true);
    game.frame();
    assert_eq!(game.run().tunnels, 1);
}

/// Somebody who leans on the keyboard finds no way to stop the game.
#[test]
fn any_keys_in_any_order() {
    use KeyCode::*;
    const KEYS: [KeyCode; 17] = [
        KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyE, KeyQ, Space, KeyF, Tab, KeyR, Digit1,
        Digit2, Escape,
    ];
    for begin in [Digit2, Digit3] {
        let mut game = Game::begin(begin);
        let mut rng = fastrand::Rng::with_seed(7);
        let mut seen = Vec::new();
        for _ in 0..900 {
            let key = KEYS[rng.usize(..KEYS.len())];
            let at = Vec2::new(rng.f32() * 14.0 - 1.0, rng.f32() * 28.0);
            game.aim(at);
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

#[test]
fn whoever_is_killed_falls_bursts_open_and_is_soon_gone() {
    let mut game = Game::later_on();
    game.0
        .insert_resource(crate::art::creatures::read_creatures());
    let count = |game: &mut Game| {
        let world = game.0.world_mut();
        let loot = world.query::<&Drop>().iter(world).count();
        let bodies = world.query::<&Body>().iter(world).count();
        let others = world.query::<&Stranger>().iter(world).count();
        (loot, bodies, others)
    };
    let kill = |game: &mut Game, many: usize| {
        let world = game.0.world_mut();
        for index in 0..many {
            let mut other = new_stranger(Breed::Walker, true);
            other.set_health(0.0);
            // Too far away for the player to pick anything up.
            let tile = Vec2::new(2.0, 11.0 + index as f32 * 0.3);
            spawn_stranger(&mut world.commands(), &Art::blank(), tile, FLOOR, other);
        }
        world.flush();
    };
    game.put(Vec2::new(1.9, 5.0), FLOOR, true);
    kill(&mut game, 1);
    game.wait(0.1);
    assert_eq!(count(&mut game), (0, 0, 0), "it is still falling");
    game.wait(1.0);
    let (loot, bodies, _) = count(&mut game);
    assert!(loot > 0);
    assert_eq!(bodies, 1);
    kill(&mut game, 14);
    game.wait(1.2);
    assert_eq!(count(&mut game).1, 15);
    game.wait(8.0);
    assert_eq!(count(&mut game).1, 0, "they do not fill the floor");
}

#[test]
fn an_open_window_eats_the_fire_until_somebody_shuts_it() {
    let mut game = Game::later_on();
    let mut run = game.run();
    run.rival = Rival::new(run.legacy);
    run.fire.fuel = 50.0;
    // Too late for a tunnel and for what waits in it.
    run.journey = Journey::leg(Stop::Post, 27.0);
    let is_open = |game: &mut Game| game.run().is_draughty;
    game.wait_until(10.0, is_open);
    assert!(is_open(&mut game));
    let lasts = game.run().fire_lasts();
    let world = game.0.world_mut();
    // The pointer only finds what is drawn, so what one uses has to have the picture.
    let (window, picture) = world
        .query_filtered::<(Entity, &Action, &Pos), With<Sprite>>()
        .iter(world)
        .find(|(_, action, _)| **action == Action::Window)
        .map(|(entity, _, at)| (at.tile, entity))
        .unwrap();
    let bench = world
        .query::<(Entity, &Action)>()
        .iter(world)
        .find(|(_, action)| **action == Action::Bench)
        .map(|(entity, _)| entity)
        .unwrap();
    let beside = walkable_near(&game.run(), window).as_vec2() + 0.5;
    game.put(beside, FLOOR, true);
    game.0.insert_resource(Aim {
        at: Some(window + Vec2::new(3.0, 3.0)),
        // Furniture is drawn in front of it.
        on: vec![bench, picture],
        ..default()
    });
    game.frame();
    assert_eq!(game.target_action(), Some(Action::Window));
    game.hold(KeyCode::KeyE, 1.0);
    assert!(!is_open(&mut game));
    assert!(game.run().fire_lasts() > lasts * 1.8);
}

#[test]
fn a_window_does_not_fly_open_because_of_the_last_round() {
    let mut game = Game::later_on();
    let mut run = game.run();
    run.rival = Rival::new(run.legacy).resting();
    run.fire = Fire::burning(90.0);
    run.journey = Journey::leg(Stop::Post, 26.0);
    game.wait(0.1);
    game.run().ending = Some(Ending::Frozen);
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    game.wait(2.7);
    game.tap(KeyCode::Enter);
    game.wait_until(12.0, |game| game.open_page() == Some(MenuKind::Lands));
    game.tap(KeyCode::Enter);
    game.wait_until(12.0, |game| game.screen() == Screen::Playing);
    game.wait(0.5);
    assert!(!game.run().is_draughty);
}

#[test]
fn nobody_waits_inside_a_wall() {
    for stop in [Stop::Halt, Stop::ColdStore] {
        let mut game = Game::at_a_hard_stop(stop);
        let others = game.strangers_outside();
        assert!(others.len() > 5);
        assert!(others.iter().all(|(_, is_open)| *is_open), "{others:?}");
    }
}

#[test]
fn the_cold_thing_shows_itself_to_whoever_looks() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Cactus.make().cost;
    game.run().settle(Kind::Cactus, Place::new(3, 6), cost);
    let thing = game.run().belongings.last().unwrap().id;
    game.run().intruder = Some(Intruder::Posing {
        haunt: Haunt::Cold { thing },
        tunnels: 0,
        stolen: Stolen::default(),
    });
    game.wait(20.0);
    let taken = game.run().me.tolls[Toll::Drain as usize];
    assert!(taken > 10.0, "{taken}");
    let world = game.0.world_mut();
    let mut crystals = world.query_filtered::<&Pos, With<Crystal>>();
    let around = Vec2::new(3.5, 6.5);
    assert!(crystals.iter(world).count() > 60);
    assert!(
        crystals
            .iter(world)
            .all(|at| at.tile.distance(around) < 3.0)
    );

    // Now and then all of it gleams for a moment.
    let frames = 480;
    let mut lit = 0;
    for _ in 0..frames {
        game.frame();
        let world = game.0.world_mut();
        let mut gleams = world.query_filtered::<(&Pos, &Shown), With<Fades>>();
        lit += usize::from(gleams.iter(world).any(|(at, shown)| {
            at.tile.distance(around) < 0.5
                && shown.car == car_at(around.y)
                && matches!(shown.when, When::Inside)
        }));
    }
    assert!((30..frames / 3).contains(&lit), "{lit} of {frames}");
}

#[test]
fn whoever_does_not_find_the_cold_thing_is_told_which_one_it_is() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Cactus.make().cost;
    let thing = game.run().settle(Kind::Cactus, Place::new(3, 6), cost).id;
    game.run().intruder = Some(Intruder::Posing {
        haunt: Haunt::Cold { thing },
        tunnels: 0,
        stolen: Stolen::default(),
    });
    let mut said = Vec::new();
    for tick in 0..18 {
        game.run().me.warmth = 90.0 - 2.0 * tick as f32;
        for _ in 0..3 {
            game.frame();
            let says = game.0.world().resource::<Messages<Say>>();
            said.extend(
                says.iter_current_update_messages()
                    .map(|it| it.line.clone()),
            );
        }
    }
    said.retain(|line| line.contains("warmth") || line.contains("cold comes from"));
    let wanted = [
        "The pipes are hot. Something in here takes the warmth.",
        "The cold comes from the cactus.",
    ];
    assert_eq!(said, wanted);
}

#[test]
fn the_cold_hint_keeps_count_outside_and_starts_again_for_another_thing() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Cactus.make().cost;
    let first = game.run().settle(Kind::Cactus, Place::new(3, 6), cost).id;
    let second = game
        .run()
        .settle(Kind::Chair, Place::new(2, 4), Kind::Chair.make().cost)
        .id;
    let haunt = |game: &mut Game, thing: u32| {
        game.run().intruder = Some(Intruder::Posing {
            haunt: Haunt::Cold { thing },
            tunnels: 0,
            stolen: Stolen::default(),
        });
    };
    fn drain(game: &mut Game, ticks: usize) -> Vec<String> {
        let mut said = Vec::new();
        game.run().me.warmth = 90.0;
        for _ in 0..3 {
            game.frame();
        }
        for tick in 1..=ticks {
            game.run().me.warmth = 90.0 - 2.0 * tick as f32;
            for _ in 0..3 {
                game.frame();
                let says = game.0.world().resource::<Messages<Say>>();
                said.extend(
                    says.iter_current_update_messages()
                        .map(|it| it.line.clone()),
                );
            }
        }
        said.retain(|line| line.contains("warmth") || line.contains("cold comes from"));
        said
    }
    haunt(&mut game, first);
    let one = drain(&mut game, 10);
    let at = *game
        .0
        .world_mut()
        .query::<(&Player, &Pos)>()
        .single(game.0.world())
        .unwrap()
        .1;
    game.put(Vec2::new(7.0, 7.5), 0.0, false);
    game.wait(0.5);
    game.put(at.tile, at.height, true);
    let two = drain(&mut game, 9);
    haunt(&mut game, second);
    let three = drain(&mut game, 9);
    assert!(one.iter().all(|line| line.contains("pipes")) && !one.is_empty());
    assert!(
        two.iter()
            .any(|line| line == "The cold comes from the cactus.")
    );
    assert!(three.iter().all(|line| line.contains("pipes")) && !three.is_empty());
}

/// Somebody stands where nobody can get to them, and three want to.
#[test]
fn whoever_cannot_get_to_somebody_does_not_twitch() {
    let mut game = Game::later_on();
    game.clear_the_deck();
    let mut run = game.run();
    run.belongings.retain(|thing| thing.kind == Kind::Stove);
    // A row of them leaves no way through the car.
    for x in 0..4 {
        run.settle(Kind::Cactus, Place::new(x, 6), Kind::Cactus.make().cost);
    }
    // Let the furniture settle before deliberately putting somebody on the unreachable side.
    game.wait(0.1);
    game.put(Vec2::new(2.0, 3.5), FLOOR, true);
    for index in 0..3 {
        let other = new_stranger(Breed::Walker, true).hunt_at_once();
        let from = Vec2::new(1.0 + index as f32, 8.6);
        game.send(other, from, FLOOR);
    }
    game.wait(3.0);
    let mut looks = std::collections::HashMap::<Entity, u8>::new();
    let mut turns = 0;
    for _ in 0..400 {
        game.run().me.warmth = 90.0;
        game.wait(1.0 / 60.0);
        let world = game.0.world_mut();
        for (who, other) in world.query::<(Entity, &Stranger)>().iter(world) {
            let way = crate::player::direction_index(other.facing);
            turns += u32::from(looks.insert(who, way).is_some_and(|before| before != way));
        }
    }
    println!("{turns} turns");
    assert!(
        looks.len() == 3 && turns < 24,
        "{} turn {turns} times",
        looks.len()
    );
}

#[test]
fn whoever_steps_aside_in_time_is_not_run_over() {
    for steps_aside in [true, false] {
        let mut game = Game::later_on();
        let mut run = game.run();
        run.belongings.retain(|thing| thing.kind == Kind::Stove);
        run.warm(500.0);
        let whole = run.me.warmth;
        game.put(Vec2::new(2.0, 4.5), FLOOR, true);
        let brute = new_stranger(Breed::Brute, true).hunt_at_once();
        let from = Vec2::new(2.0, 9.0);
        game.send(brute, from, FLOOR);
        game.wait(0.45);
        if steps_aside {
            game.keys().press(KeyCode::KeyD);
            game.keys().press(KeyCode::KeyS);
        }
        game.wait(1.0);
        let is_hurt = game.run().me.warmth < whole - 10.0;
        assert_eq!(is_hurt, !steps_aside);
    }
}

#[test]
fn a_kill_pays_before_the_body_lies_still() {
    for breed in [Breed::Crawler, Breed::Walker, Breed::Shooter, Breed::Brute] {
        let mut game = Game::at_the_halt();
        game.0.insert_resource(read_creatures());
        game.clear_the_deck();
        game.put(Vec2::new(7.0, 7.5), 0.0, false);
        let mut other = new_stranger(breed, false);
        other.set_health(0.0);
        let at = Vec2::new(9.5, 7.5);
        game.send(other, at, 0.0);
        let embers = |game: &mut Game| {
            let world = game.0.world_mut();
            let mut drops = world.query::<&Drop>();
            drops.iter(world).any(|drop| drop.loot == Loot::Ember)
        };
        game.wait_until(0.4, embers);
    }
}

#[test]
fn the_last_page_names_what_took_the_warmth() {
    let mut game = Game::at_the_halt();
    let mut run = game.run();
    run.lose(70.0, Toll::Strangers);
    run.lose(20.0, Toll::Cold);
    assert_eq!(run.worst_tolls()[0], (Toll::Strangers, 70.0));
    run.warm(500.0);
    assert!(run.worst_tolls().is_empty(), "all of it is back");
}

#[test]
fn a_walker_keeps_coming_while_the_player_crosses_a_tile_edge() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    let start = Vec2::new(6.5, 7.5);
    let world = game.0.world_mut();
    let walker = new_stranger(Breed::Walker, false).hunt_at_once();
    let who = spawn_stranger(&mut world.commands(), &Art::blank(), start, 0.0, walker).id();
    world.flush();

    // A small sidestep across the boundary and back, several times on open ground.
    let mut directions = Vec::new();
    for frame in 0..90 {
        let y = 8.0 + 0.12 * (frame as f32 * 0.25).cos();
        game.put(Vec2::new(14.5, y), 0.0, false);
        game.frame();
        let walker = game.0.world().get::<Stranger>(who).unwrap();
        directions.push(crate::player::direction_index(walker.facing));
    }
    directions.dedup();
    let end = game.0.world().get::<Pos>(who).unwrap().tile;
    assert!(
        end.x - start.x > 4.0,
        "ended at {end}, facing {directions:?}"
    );
    assert_eq!(directions, [0]);
}

#[test]
fn a_crowd_splits_without_pushing_the_back_row_away() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(14.5, 7.5), 0.0, false);
    let world = game.0.world_mut();
    let start = Vec2::new(6.5, 7.5);
    let walkers = [0.0, 0.3, 0.3].map(|ahead| {
        let at = start + Vec2::X * ahead;
        let walker = new_stranger(Breed::Walker, false).hunt_at_once();
        spawn_stranger(&mut world.commands(), &Art::blank(), at, 0.0, walker).id()
    });
    world.flush();
    let mut back = start;
    for _ in 0..60 {
        game.frame();
        let next = game.0.world().get::<Pos>(walkers[0]).unwrap().tile;
        assert!(next.x > back.x, "{back} to {next}");
        back = next;
    }
    let [_, a, b] = walkers.map(|who| game.0.world().get::<Pos>(who).unwrap().tile);
    assert!(a.distance(b) > 0.4, "{a} and {b}");
}

#[test]
fn the_first_creature_leaves_time_to_see_it_coming() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    let me = Vec2::new(7.0, 7.5);
    game.put(me, 0.0, false);
    let other = new_stranger(Breed::Crawler, false).hunt_at_once();
    let prey = me + Vec2::new(1.4, 0.0);
    game.send(other, prey, 0.0);
    game.wait(0.65);
    assert_eq!(game.run().me.tolls[Toll::Strangers as usize], 0.0);
    // Whoever stands still for half a minute is hurt, but does not die of it.
    game.wait(30.0);
    let taken = game.run().me.tolls[Toll::Strangers as usize];
    assert!((9.0..50.0).contains(&taken), "it took {taken}");
}

/// Somebody wins the last car and stands there without a weapon.
#[test]
fn what_is_in_the_last_car_gives_a_fair_chance() {
    let mut game = Game::later_on();
    game.win_cars(3);
    let price = Compartment::Foundry.room().price;
    let mut run = game.run();
    run.radiator_paid = Cost {
        scrap: price.scrap - 1,
        ..price
    };
    run.scrap = 1;
    let radiator = Compartment::Foundry.radiator().tile;
    game.put(radiator + Vec2::X * 1.4, FLOOR, true);
    game.work(radiator, 0.4);
    game.wait_until(2.0, |game| game.run().cars_open == CARS);
    game.wait(3.0);
    assert_eq!(game.run().me.tolls[Toll::Strangers as usize], 0.0);
}

#[test]
fn the_first_gun_comes_with_rounds() {
    let mut game = Game::at_the_halt();
    let mut run = game.run();
    let bench = run.settle(
        Kind::Workbench,
        Place::new(0, 3),
        Kind::Workbench.make().cost,
    );
    let cost = Recipe::Nailer.cost();
    (run.wood, run.scrap) = (cost.wood, cost.scrap);
    run.lay_out(Recipe::Nailer);
    game.put(bench.tile() + Vec2::new(1.4, 0.0), FLOOR, true);
    game.work(bench.tile(), 3.0);
    game.wait(1.2);
    assert_eq!(game.run().me.rounds, 24);
    assert_eq!(game.run().me.gun().unwrap().loaded, 8);
}

#[test]
fn whoever_freezes_is_warned_once_for_each_fall() {
    let mut game = Game::at_the_halt();
    game.put(Vec2::new(7.0, 7.5), 0.0, false);
    let mut falls = |from: f32, to: f32| {
        let mut warnings = Vec::new();
        for share in [from, to + 0.5] {
            game.run().me.warmth = game.run().max_warmth() * share / 100.0;
            game.0.insert_resource(Banner::default());
            game.wait(1.0);
            let world = game.0.world();
            let bad = world.resource::<Banner>().of(0).filter(|it| it.is_bad);
            warnings.extend(bad.map(|it| it.title.clone()));
        }
        warnings
    };
    assert_eq!(falls(90.0, 35.0), ["YOU ARE FREEZING"]);
    assert!(falls(45.0, 35.0).is_empty(), "it does not nag at the edge");
    assert_eq!(falls(30.0, 15.0), ["YOU ARE NEARLY DEAD"]);
    assert!(falls(20.0, 15.0).is_empty(), "nor there");
    assert_eq!(falls(30.0, 15.0), ["YOU ARE NEARLY DEAD"]);
    assert_eq!(falls(70.0, 35.0), ["YOU ARE FREEZING"], "without the train");
}

#[test]
fn whoever_is_pulled_up_is_warned_again() {
    let mut game = Game::with_so_many(2);
    game.set_off();
    game.wait_until(20.0, |game| game.is_in_control());
    game.arrive_late(Stop::Halt);
    game.clear_the_deck();
    game.put(Vec2::new(7.0, 7.5), 0.0, false);
    let warning = |game: &mut Game, share: f32| {
        game.run().me.warmth = game.run().max_warmth() * share / 100.0;
        game.0.insert_resource(Banner::default());
        game.wait(0.3);
        let banner = game.0.world().resource::<Banner>();
        let bad = banner.of(0).filter(|it| it.is_bad);
        bad.map(|it| it.title.clone())
    };
    assert!(warning(&mut game, 14.0).is_some());
    game.run().fall(Ending::Frozen);
    game.wait(0.3);
    game.run().me.fallen = None;
    assert!(warning(&mut game, 34.0).is_some());
}

#[test]
fn beside_a_good_stove_nobody_is_dying_of_what_sits_on_their_back() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.run().fire = Fire::burning(90.0);
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    game.run().me.warmth = 30.0;
    game.wait(0.3);
    game.run().saddle();
    game.0.insert_resource(Banner::default());
    game.run().me.warmth = 15.5;
    game.wait(2.0);
    let share = game.run().warmth_share();
    assert!(share < 15.5, "{share}");
    let banner = game.0.world().resource::<Banner>();
    assert!(banner.of(0).is_none_or(|it| !it.is_bad));
}

#[test]
fn the_settings_lead_back_to_where_it_was_opened() {
    for (mut game, behind) in [
        (Game::at_the_title(), MenuKind::Title),
        (Game::at_the_halt(), MenuKind::Pause),
    ] {
        if behind == MenuKind::Pause {
            game.tap(KeyCode::Escape);
        }
        let rows = behind.choices().iter();
        let main = Choice::Settings(crate::settings::Page::Main);
        let row = rows.clone().position(|it| *it == main).unwrap();
        game.0.world_mut().resource_mut::<Menu>().cursor = row;
        game.tap(KeyCode::Enter);
        game.tap(KeyCode::Enter);
        game.tap(KeyCode::KeyS);
        game.tap(KeyCode::KeyA);
        let volume = game.0.world().resource::<Volume>();
        assert_eq!([Dial::All, Dial::Fights].map(|it| volume.step(it)), [7, 6]);
        // The row of the shaking is the last one but one among the graphics.
        game.tap(KeyCode::Escape);
        game.tap(KeyCode::KeyS);
        game.tap(KeyCode::KeyS);
        game.tap(KeyCode::Enter);
        game.tap(KeyCode::KeyW);
        game.tap(KeyCode::KeyW);
        for shakes in [false, true] {
            game.tap(KeyCode::Enter);
            let world = game.0.world_mut();
            world.resource_mut::<Effects>().jolt(14.0);
            world.resource_mut::<Effects>().kick = Vec2::X * 14.0;
            game.0.update();
            let mood = game.0.world().resource::<Mood>();
            assert_eq!([mood.shake > 0.0, mood.push != Vec2::ZERO], [shakes; 2]);
        }
        game.tap(KeyCode::Escape);
        game.tap(KeyCode::Escape);
        assert_eq!(game.open_page(), Some(behind));
        assert_eq!(game.0.world().resource::<Menu>().cursor, row);
    }
}

#[test]
fn giving_up_asks_once_more_and_counts_as_a_round() {
    let mut game = Game::at_the_halt();
    let row = |choice| {
        let rows = MenuKind::Pause.choices();
        rows.iter().position(|other| *other == choice).unwrap()
    };
    game.tap(KeyCode::Escape);
    game.0.world_mut().resource_mut::<Menu>().cursor = row(Choice::GiveUp);
    game.tap(KeyCode::Enter);
    // As fast as a double click.
    game.tap(KeyCode::Enter);
    assert_eq!(game.open_page(), Some(MenuKind::Pause));
    // Whoever looks elsewhere is asked again.
    game.wait(0.5);
    game.tap(KeyCode::KeyW);
    game.tap(KeyCode::KeyS);
    game.tap(KeyCode::Enter);
    assert_eq!(game.run().ending, None);
    game.wait(0.5);
    game.tap(KeyCode::Enter);
    game.wait_until(8.0, |game| game.screen() == Screen::Over);
    let legacy = game.run().legacy;
    assert_eq!((legacy.rounds, legacy.given_up, legacy.line), (1, 1, 0));
}

#[test]
fn jumping_back_to_a_rear_car_lands_beside_the_furniture() {
    let mut game = Game::later_on();
    game.meet();
    game.put(Vec2::new(3.5, 17.5), FLOOR, true);
    game.tap(KeyCode::Space);
    game.wait(0.8);
    assert!(!game.player().aboard);
    assert_eq!(game.place().y, 17.5);
    // The trolley occupies the tile directly across the gap.
    game.put(Vec2::new(7.6, 12.5), FLOOR, false);
    game.frame();
    let landing = game
        .0
        .world()
        .resource::<crate::own::Own>()
        .target
        .crossing
        .unwrap()
        .landing();
    game.tap(KeyCode::Space);
    game.wait(0.8);
    assert!(game.player().aboard);
    let back = game.place();
    assert_eq!(back, landing.tile);
    assert!((10.0..19.0).contains(&back.y));
    assert!(
        game.0
            .world()
            .resource::<Ground>()
            .is_open(back.floor().as_ivec2(), true)
    );
}

/// Once nobody is left on it, the other train still waits long enough for somebody to jump over.
#[test]
fn an_empty_train_says_that_it_leaves() {
    let mut game = Game::later_on();
    game.meet();
    game.run().fire.fuel = 500.0;
    game.run().rival.waves = 0;
    let door = Vec2::new(3.6, 7.5);
    game.put(door, FLOOR, true);
    game.wait_until(12.0, |game| {
        game.run().rival.time_left().is_some_and(|left| left < 15.0)
    });
    game.wait(10.0);
    assert!(game.run().rival.is_beside());
    game.tap(KeyCode::Space);
    game.wait(0.8);
    assert!(!game.player().aboard, "over there");
    game.tap(KeyCode::Space);
    game.wait(0.8);
    assert!(game.player().aboard, "and back");
}

#[test]
fn putting_a_chair_back_cannot_trap_somebody_in_a_corner() {
    let mut game = Game::at_the_halt();
    let corner = Vec2::new(0.5, 8.5);
    let chair = Kind::Chair;
    let cost = chair.make().cost;
    game.run().settle(chair, Place::new(1, 8), cost);
    let gate = game.run().settle(chair, Place::new(0, 7), cost);
    game.run().belonging_mut(gate.id).unwrap().is_lifted = true;
    game.wait(0.2);
    game.put(corner, FLOOR, true);
    assert_eq!(walkable_near(&game.run(), corner), IVec2::new(0, 8));
    game.run().belonging_mut(gate.id).unwrap().is_lifted = false;
    game.wait(0.2);
    let at = game.place();
    assert_eq!(walkable_near(&game.run(), at), at.floor().as_ivec2());
}

#[test]
fn a_blueprint_and_a_found_chair_are_set_down_with_one_click_each() {
    let mut game = Game::at_the_halt();
    game.put(Vec2::new(2.0, 6.0), FLOOR, true);
    // Nothing to pay with is no obstacle.
    let mut run = game.run();
    (run.wood, run.scrap) = (0, 0);
    game.pick(Entry::Wish(Wish::Build(Kind::Workbench)));
    assert_eq!(
        game.player().placing.unwrap().what,
        What::Plan(Kind::Workbench)
    );
    game.click(Vec2::new(0.5, 4.0));
    assert!(game.player().placing.is_none());
    let bench = *game.run().belongings.last().unwrap();
    assert_eq!((bench.kind, bench.is_built()), (Kind::Workbench, false));
    game.run().belongings.last_mut().unwrap().paid = Kind::Workbench.make().cost;
    game.run().unpacked = vec![Kind::Chair];
    game.pick(Entry::Found(Kind::Chair));
    // On the bench there is no room, but right beside it.
    game.click(bench.tile());
    assert!(game.player().placing.is_none());
    assert_eq!(game.run().belongings.last().unwrap().kind, Kind::Chair);
    // The key lifts what the pointer is on. The right button puts it back, and strikes at nothing.
    game.run().trips = 3;
    game.stand_at(Kind::Workbench);
    game.tap(KeyCode::KeyQ);
    assert_eq!(game.open_page(), None);
    assert!(game.run().belonging(bench.id).unwrap().is_lifted);
    // Someone can step into the empty space before the bench goes back.
    game.put(bench.tile(), FLOOR, true);
    game.press(MouseButton::Right, 1.5);
    let bench = *game.run().belonging(bench.id).unwrap();
    assert_eq!((bench.is_lifted, bench.cracks), (false, 0));
    let cells = Ground::body_cells(game.place());
    let ground = game.0.world().resource::<Ground>();
    for cell in cells {
        assert!(ground.is_open(cell, true));
    }
}

impl Game {
    /// Puts somebody there who does nothing but stand, and returns them.
    fn stand_there(&mut self, breed: Breed, tile: Vec2, aboard: bool) -> Entity {
        self.clear_the_deck();
        let height = if tile.x > TRAIN_WIDTH && !self.run().rival.is_beside() {
            0.0
        } else {
            FLOOR
        };
        let world = self.0.world_mut();
        let other = new_stranger(breed, aboard).wait();
        let art = Art::blank();
        let entity = spawn_stranger(&mut world.commands(), &art, tile, height, other).id();
        world.flush();
        entity
    }

    fn is_hurt(&mut self, who: Entity) -> bool {
        let stranger = self.0.world().get::<Stranger>(who);
        stranger.is_none_or(|it| it.health() < Stranger::most_health(it.breed))
    }

    /// Whether one shot from here to there hurts whoever stands there.
    fn shot_hits(&mut self, me: Vec2, aboard: bool, prey: Vec2, prey_aboard: bool) -> bool {
        self.wait(0.8);
        self.put(me, FLOOR, aboard);
        let mut run = self.run();
        run.take_gun(Gun::Longarm);
        run.me.assign(Item::Gun(Gun::Longarm), 0);
        run.me.hand = 0;
        run.me.loading = 0.0;
        run.me.held_mut(Gun::Longarm).unwrap().loaded = 1;
        let other = self.stand_there(Breed::Brute, prey, prey_aboard);
        self.shoot(prey);
        let loaded = self.run().me.held_mut(Gun::Longarm).unwrap().loaded;
        assert_eq!(loaded, 0, "shoots, whatever is in the way");
        self.wait(0.3);
        self.is_hurt(other)
    }
}

#[test]
fn a_shot_goes_through_open_doors_and_sides_but_not_through_walls() {
    let mut game = Game::at_the_halt();
    let (inside, outside) = (Vec2::new(2.0, 4.0), Vec2::new(6.0, 4.0));
    let door = Vec2::Y * 3.0;
    assert!(!game.shot_hits(outside, false, inside, true), "the side");
    assert!(!game.shot_hits(inside, true, outside, false), "and back");
    assert!(game.shot_hits(outside + door, false, inside + door, true));

    let mut game = Game::later_on();
    // Nothing that stands around may be in the way of the one who is hit.
    game.run()
        .belongings
        .retain(|thing| thing.kind == Kind::Stove);
    let (here, there) = (Vec2::new(2.0, 7.0), Vec2::new(2.0, 11.5));
    let aside = Vec2::X * 1.5;
    assert!(!game.shot_hits(here + aside, true, there + aside, true));
    assert!(game.shot_hits(here, true, there, true), "the open door");
    game.meet();
    let over_there = inside + Vec2::X * 6.0;
    assert!(game.shot_hits(inside, true, over_there, false), "over");
    assert!(game.shot_hits(over_there, false, inside, true), "and back");
}

#[test]
fn the_bar_does_not_reach_through_a_wall() {
    let mut game = Game::later_on();
    game.run()
        .belongings
        .retain(|thing| thing.kind == Kind::Stove);
    // One stands in the first car, the other between the cars. The wall has its end in the middle.
    let me = Vec2::new(0.5, 8.6);
    for (prey, is_reached) in [(Vec2::new(1.4, 9.5), false), (Vec2::new(1.4, 8.4), true)] {
        game.wait(0.6);
        game.put(me, FLOOR, true);
        let other = game.stand_there(Breed::Brute, prey, true);
        game.aim(prey);
        game.press(MouseButton::Right, 0.1);
        assert_eq!(game.is_hurt(other), is_reached, "{prey}");
    }
}

/// Whoever cannot shoot at the player from over there goes where they can, or comes over.
#[test]
fn a_shooter_behind_a_wall_does_not_stay_there() {
    for (cars, me) in [
        // Between the cars, seen only from the side.
        (3, Vec2::new(2.0, 9.5)),
        // In a corner behind the wall.
        (3, Vec2::new(0.5, 8.6)),
        // Nothing is beside the second car any more.
        (1, Vec2::new(2.0, 15.0)),
    ] {
        let mut game = Game::later_on();
        game.run().rival.cars = cars;
        game.meet();
        game.put(me, FLOOR, true);
        let shooter = new_stranger(Breed::Shooter, false).hunt_at_once();
        let from = Vec2::new(8.6, 1.5);
        game.send(shooter, from, FLOOR);
        game.run().rival.next_wave_in(60.0);
        let taken = |game: &mut Game| game.run().me.tolls[Toll::Strangers as usize];
        game.wait_until(14.0, |game| taken(game) > 0.0);
    }
}

/// How a meeting has gone for the bot.
#[derive(Default, Debug)]
struct Meeting {
    /// What the crew has taken from all bots, in warmth.
    harm: f32,
    lost: usize,
    damaged: usize,
    kills: u32,
    /// The longest that one of them has stood in one place, in seconds. Much more than a shooter takes
    /// to load means that somebody is stuck.
    stood: f32,
}

impl Game {
    fn hold_only(&mut self, wanted: &[KeyCode]) {
        for key in [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD] {
            if wanted.contains(&key) {
                self.keys().press(key);
            } else {
                self.keys().release(key);
            }
        }
    }

    /// Walks in the direction that is closest to this one.
    fn walk_towards(&mut self, way: Vec2) {
        use KeyCode::{KeyA, KeyD, KeyS, KeyW};
        let ways: [(&[KeyCode], Vec2); 8] = [
            (&[KeyW], Vec2::Y),
            (&[KeyS], Vec2::NEG_Y),
            (&[KeyA], Vec2::NEG_X),
            (&[KeyD], Vec2::X),
            (&[KeyW, KeyA], Vec2::new(-1.0, 1.0)),
            (&[KeyW, KeyD], Vec2::new(1.0, 1.0)),
            (&[KeyS, KeyA], Vec2::new(-1.0, -1.0)),
            (&[KeyS, KeyD], Vec2::new(1.0, -1.0)),
        ];
        let fits = |on_screen: Vec2| screen_to_tile_direction(on_screen).dot(way);
        let best = ways.iter().max_by(|a, b| fits(a.1).total_cmp(&fits(b.1)));
        self.hold_only(best.map_or(&[], |(keys, _)| keys));
    }

    /// A meeting, fought with the scattergun and one watchdog. The bot goes for whoever is
    /// closest aboard, keeps two tiles away and shoots only at what it sees.
    fn play_a_meeting(seed: u64, meetings: u32, players: usize) -> Meeting {
        let mut game = Self::with_so_many(players);
        game.tap(KeyCode::Digit3);
        game.wait_until(20.0, |game| game.is_in_control());
        game.wait(0.1);
        let mut run = game.run();
        run.rng = fastrand::Rng::with_seed(seed);
        run.for_each(|run| {
            run.me.assign(Item::Gun(Gun::Scattergun), 0);
            run.me.hand = 0;
        });
        run.fire = Fire::burning(45.0);
        run.rival = Rival::new(run.legacy);
        run.rival.meetings = meetings;
        run.rival.is_called = true;
        let machines: Vec<u32> = run.belongings.iter().map(|thing| thing.id).collect();
        let before = run.tally.kills;
        game.0
            .insert_resource(Chance(fastrand::Rng::with_seed(seed)));
        game.wait_until(40.0, |game| game.run().rival.is_beside());
        let mut stands: Vec<(Entity, Vec2, f32)> = Vec::new();
        let mut meeting = Meeting::default();
        for step in 0.. {
            let is_over = !game.run().rival.is_beside() || game.run().ending.is_some();
            if is_over {
                break;
            }
            for who in 0..players {
                game.sit(who);
                game.skip_lessons();
                if step % 6 == 0 {
                    game.think();
                }
                // It always plays to the end, so that every blow counts.
                let mut run = game.run();
                meeting.harm += std::mem::take(&mut run.me.tolls[Toll::Strangers as usize]);
                run.me.warmth = run.max_warmth();
            }
            game.frame();
            let world = game.0.world_mut();
            let mut strangers = world.query::<(Entity, &Stranger, &Pos)>();
            let there: Vec<(Entity, Vec2)> = strangers
                .iter(world)
                .filter(|(_, other, _)| other.is_awake())
                .map(|(entity, _, at)| (entity, at.tile))
                .collect();
            for (entity, at) in there {
                match stands.iter_mut().find(|(other, ..)| *other == entity) {
                    Some((_, was, seconds)) if was.distance(at) < 0.3 => {
                        *seconds += FRAME;
                        meeting.stood = meeting.stood.max(*seconds);
                    }
                    Some(stand) => *stand = (entity, at, 0.0),
                    None => stands.push((entity, at, 0.0)),
                }
            }
        }
        let run = game.run();
        let built = |id: &&u32| run.belonging(**id).is_some_and(|thing| thing.is_built());
        meeting.kills = run.tally.kills - before;
        meeting.lost = machines.iter().filter(|id| !built(id)).count();
        let cracked = |id: &&u32| run.belonging(**id).is_some_and(|thing| thing.cracks > 0);
        meeting.damaged = machines.iter().filter(built).filter(cracked).count();
        meeting
    }

    /// Ten times a second the bot looks around and decides.
    fn think(&mut self) {
        let me = self.place();
        let world = self.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        let nearest = strangers
            .iter(world)
            .filter(|(other, _)| other.aboard && other.can_be_hurt())
            .map(|(other, at)| (at.tile, other.is_open()))
            .min_by(|a, b| a.0.distance(me).total_cmp(&b.0.distance(me)));
        let (ground, run) = (world.resource::<Ground>(), world.resource::<Run>());
        let to = nearest.map_or(Vec2::new(2.0, 5.5), |(at, _)| at);
        let away = me.distance(to);
        let way = ground.way(me, to, true).unwrap_or(to - me);
        // Between two cars one only sees through the middle.
        let sees = [9.0, 10.0, 19.0, 20.0].iter().all(|wall| {
            let share = (wall - me.y) / (to.y - me.y);
            !(0.0..=1.0).contains(&share) || (1.0..=3.0).contains(&me.lerp(to, share).x)
        });
        let is_met = nearest.is_some() && sees;
        // Whoever lifts an arm is struck with the bar, and so is everybody while the gun is loading.
        let is_loaded = run.me.loading == 0.0 && run.me.gun().is_some_and(|gun| gun.loaded > 0);
        let strikes = is_met && away < 1.7 && (nearest.is_some_and(|(_, open)| open) || !is_loaded);
        // Close to the open side a dash would be a jump to the other train.
        let stays = crate::rival::leap_from(run, true, me).is_none();
        for (button, is_down) in [
            (MouseButton::Left, is_met && away < 3.5 && !strikes),
            (MouseButton::Right, strikes),
        ] {
            if is_down {
                self.buttons().press(button);
            } else {
                self.buttons().release(button);
            }
        }
        self.aim(to);
        self.keys().release(KeyCode::Space);
        match nearest {
            Some(_) if away < 2.0 => self.walk_towards(me - to + (Vec2::new(2.0, 5.0) - me) * 0.3),
            Some(_) if away < 3.0 && sees => self.hold_only(&[]),
            _ if way.length() > 0.5 => self.walk_towards(way),
            _ => self.hold_only(&[]),
        }
        if stays && nearest.is_some_and(|(_, is_open)| is_open && !strikes && away < 2.6) {
            self.keys().press(KeyCode::Space);
        }
    }
}

/// For the table in `docs/playtest.md`: `cargo test how_hard -- --ignored --nocapture`.
fn print_how_hard(meetings: u32) {
    for players in bands() {
        print_how_hard_for(meetings, players);
    }
}

/// The numbers of players that a report is about: all, or those in `BANDS=34`.
fn bands() -> Vec<usize> {
    let asked = std::env::var("BANDS").unwrap_or("1234".into());
    asked.bytes().map(|it| usize::from(it - b'0')).collect()
}

fn print_how_hard_for(meetings: u32, players: usize) {
    const ROUNDS: u64 = 48;
    const AT_ONCE: u64 = 3;
    let played: Vec<Meeting> = std::thread::scope(|scope| {
        let rounds: Vec<_> = (0..AT_ONCE)
            .map(|first| {
                let seeds = (first..ROUNDS).step_by(AT_ONCE as usize);
                let play = move |seed| Game::play_a_meeting(seed, meetings, players);
                scope.spawn(move || seeds.map(play).collect::<Vec<_>>())
            })
            .collect();
        rounds
            .into_iter()
            .flat_map(|round| round.join().unwrap())
            .collect()
    });
    let mean =
        |of: &dyn Fn(&Meeting) -> f32| played.iter().map(of).sum::<f32>() / played.len() as f32;
    let harm = mean(&|it| it.harm);
    println!(
        "meeting {}, {players} players: harm for each {:.0} (give or take {:.0}), lost {:.2}, damaged {:.2}, kills {:.1}, stood {:.0} s",
        meetings + 1,
        harm / players as f32,
        (mean(&|it| (it.harm - harm).powi(2)) / played.len() as f32).sqrt() / players as f32,
        mean(&|it| it.lost as f32),
        mean(&|it| it.damaged as f32),
        mean(&|it| it.kills as f32),
        played.iter().map(|it| it.stood).fold(0.0, f32::max),
    );
}

#[test]
#[ignore = "only prints how hard the first meeting with the other train is"]
fn how_hard_the_first_meeting_is() {
    print_how_hard(0);
}

#[test]
#[ignore = "only prints how hard the second meeting with the other train is"]
fn how_hard_the_second_meeting_is() {
    print_how_hard(1);
}

#[test]
fn a_frozen_car_can_be_walked_into_and_kills_whoever_stays() {
    let mut game = Game::at_the_halt();
    game.put(Vec2::new(2.0, 8.0), FLOOR, true);
    // Down the picture to the left is along the train.
    game.keys().press(KeyCode::KeyA);
    game.hold(KeyCode::KeyS, 1.2);
    game.keys().release(KeyCode::KeyA);
    let inside = game.place().y;
    assert!(inside > car_start(1) + 1.0, "only at {inside}");
    game.wait_until(20.0, |game| game.run().warmth_share() < 35.0);
    game.wait(4.0);
    assert_eq!(game.run().ending, None, "there is time to get out");
    game.wait_until(8.0, |game| game.run().ending == Some(Ending::Frozen));
}

/// What a dash is for: in, one crate, and out again.
#[test]
fn a_dash_brings_the_coal_of_one_crate_home() {
    let mut game = Game::at_the_halt();
    let coal = game.run().coal;
    let cell = CRATES[0].0;
    let crate_at = cell.as_vec2() + 0.5;
    game.put(crate_at - Vec2::X * 1.3, FLOOR, true);
    game.work(crate_at, 0.6);
    game.wait(1.4);
    assert!(game.run().coal >= coal + 3);
    assert!(!game.run().crates.contains(&cell));
    assert!(game.run().warmth_share() > 80.0);
}

#[test]
fn a_filled_radiator_wins_each_car_and_its_prize() {
    let mut game = Game::at_the_halt();
    for car in &Compartment::ALL[1..] {
        let price = car.room().price;
        let mut run = game.run();
        run.fire.fuel = 50.0;
        run.me.lessons = 0;
        (run.wood, run.scrap) = (price.wood, price.scrap);
        let radiator = car.radiator().tile;
        game.put(radiator + Vec2::X * 1.4, FLOOR, true);
        game.aim(radiator);
        game.frame();
        game.keys().press(KeyCode::KeyE);
        game.wait_until(20.0, |game| {
            game.run().warm(100.0);
            game.run().cars_open > car.car()
        });
        game.keys().release(KeyCode::KeyE);
        assert_eq!((game.run().wood, game.run().scrap), (0, 0));
        game.wait(1.2);
        game.clear_the_deck();
        let has_it = match car.room().prize.unwrap().0 {
            Loot::Made(recipe) => game.run().has_made(recipe),
            Loot::Drawing(recipe) => game.run().known.contains(&recipe),
            _ => false,
        };
        assert!(has_it, "{car:?}");
        for (kind, _) in car.room().stations {
            assert!(game.run().has_built(*kind), "{kind:?}");
        }
        assert_eq!(game.run().heat(car.car()), Heat::Thawing);
        game.wait_until(20.0, |game| {
            game.skip_lessons();
            game.run().fire.fuel = 50.0;
            game.run().warm(100.0);
            game.run().heat(car.car()) == Heat::Warm
        });
    }
}

#[test]
fn a_station_only_works_in_a_warm_car() {
    let mut game = Game::later_on();
    game.win_cars(CARS);
    for kind in [Kind::Press, Kind::Stand, Kind::Forge] {
        let car = game.thing(kind).car();
        for is_on in [false, true] {
            let mut run = game.run();
            run.heating[car] = is_on;
            run.fire.fuel = 50.0;
            run.ice[car] = 0.0;
            (run.scrap, run.wood) = (3, 0);
            let rounds = run.me.rounds;
            let at = game.stand_at(kind);
            game.click(at);
            let works = game.open_page().is_some() || game.run().me.rounds > rounds;
            assert_eq!(works, is_on, "{kind:?}");
            game.skip_lessons();
        }
    }
}

#[test]
fn the_board_beside_the_stove_switches_a_car_off_and_saves_the_fire() {
    let mut game = Game::later_on();
    let switch = game.fixture(Action::Switch(1));
    game.put(Vec2::new(2.5, 1.5), FLOOR, true);
    let lasts = game.run().fire_lasts();
    game.click(switch);
    assert_eq!(game.run().heat(1), Heat::Warm, "not by a slip of the hand");
    game.work(switch, 1.2);
    assert_eq!(game.run().heat(1), Heat::Frozen);
    assert!(game.run().fire_lasts() > lasts * 1.15);
    game.wait(4.0);
    game.work(switch, 1.2);
    assert_eq!(game.run().heat(1), Heat::Thawing);
}

/// It is where they climb in, so this is the car in which most things get broken.
#[test]
fn what_is_broken_in_a_cold_car_can_be_mended() {
    let mut game = Game::later_on();
    let bed = game.thing(Kind::Sickbed).id;
    let mut run = game.run();
    run.heating[1] = false;
    run.ice[1] = 1.0;
    (run.wood, run.scrap) = (20, 20);
    while !run.crack(bed) {}
    assert!(!run.has_built(Kind::Sickbed));
    game.frame();
    let at = game.stand_at(Kind::Sickbed);
    for _ in 0..12 {
        game.run().me.warmth = 90.0;
        game.work(at, 1.0);
    }
    assert!(game.run().has_built(Kind::Sickbed));
}

#[test]
fn what_draws_the_warmth_does_not_stay_in_a_heap_of_pieces() {
    let mut game = Game::at_the_halt();
    let cost = Kind::Press.make().cost;
    let thing = game.run().settle(Kind::Press, Place::new(0, 6), cost).id;
    let mut run = game.run();
    run.fire.fuel = 50.0;
    run.intruder = Some(Intruder::Posing {
        haunt: Haunt::Cold { thing },
        tunnels: 0,
        stolen: Stolen::default(),
    });
    assert!(run.is_cold_in(0));
    while !run.crack(thing) {}
    assert!(!run.is_cold_in(0));
    // And the next one does not move into it.
    for _ in 0..40 {
        run.intruder = Some(Intruder::Aboard);
        run.settle_in(|_| false);
        assert!(!run.is_frozen(thing));
    }
}

#[test]
fn a_lesson_waits_for_the_ride() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.put(Vec2::new(2.0, 5.0), FLOOR, true);
    game.run().me.lessons = 1;
    game.wait(3.0);
    assert_eq!(game.open_page(), None, "a stop is for what one does there");
    game.run().fire.fuel = 50.0;
    game.run().depart(Stop::Post);
    game.wait_until(8.0, |game| game.open_page() == Some(MenuKind::Learn));
}

/// They lie side by side, so left and right lead from one to the next.
#[test]
fn a_card_that_was_taken_has_its_moment_before_the_next_three() {
    let mut game = Game::later_on();
    let learns = |game: &mut Game| game.open_page() == Some(MenuKind::Learn);
    game.run().me.lessons = 2;
    game.stoke_until(20.0, learns);
    let last = game.run().me.cards[2];
    game.wait(0.6);
    game.tap(KeyCode::ArrowLeft);
    game.tap(KeyCode::Enter);
    assert_eq!(game.run().me.lessons, 1);
    assert!(match last {
        Card::Perk(perk) => game.run().has(perk),
        Card::Recipe(recipe) => game.run().known.contains(&recipe),
    });
    game.wait(0.7);
    assert_eq!(game.open_page(), None);
    game.stoke_until(2.0, learns);
}

#[test]
fn whoever_falls_gets_up_on_the_sickbed_once_and_only_while_it_is_warm() {
    let mut game = Game::later_on();
    let fall = |game: &mut Game| {
        game.clear_the_deck();
        game.put(Vec2::new(2.0, 5.0), FLOOR, true);
        game.run().fire.fuel = 50.0;
        game.run().me.warmth = 1.0;
        let other = new_stranger(Breed::Walker, true).hunt_at_once();
        let beside = Vec2::new(2.0, 6.0);
        game.send(other, beside, FLOOR);
        for _ in 0..240 {
            game.frame();
            // Only the blow is meant to kill.
            if game.run().me.tolls[Toll::Strangers as usize] == 0.0 {
                game.run().me.warmth = 1.0;
            }
        }
        game.clear_the_deck();
        game.run().me.tolls = default();
    };
    fall(&mut game);
    assert_eq!(game.run().ending, None);
    let bed = game.thing(Kind::Sickbed).tile();
    assert!(game.place().distance(bed) < 3.0);
    fall(&mut game);
    assert_eq!(game.run().ending, Some(Ending::Killed), "not twice");
}

#[test]
fn the_first_ride_is_short_and_the_others_are_not_long() {
    let mut game = Game::begin(KeyCode::Enter);
    let stove = game.run().stove().tile;
    game.work(stove, 0.9);
    let seconds = |game: &mut Game| {
        let mut frames = 0;
        while !game.run().is_docked() {
            game.run().fire.fuel = 50.0;
            game.frame();
            frames += 1;
        }
        frames as f32 * FRAME
    };
    let first = seconds(&mut game);
    assert!((21.0..28.0).contains(&first), "{first}");
    game.run().depart(Stop::Post);
    let second = seconds(&mut game);
    assert!((34.0..41.0).contains(&second), "{second}");
}

/// Resting takes the same coal as waiting, but an eighth of the time.
#[test]
fn whoever_rests_at_the_table_is_at_the_stop_soon() {
    let rides = |rests: bool| {
        let mut game = Game::at_the_halt();
        game.run().depart(Stop::Post);
        game.run().fire = Fire::burning(80.0);
        let table = game.fixture(Action::RouteTable);
        game.put(Vec2::new(2.6, 1.6), FLOOR, true);
        game.wait(1.0);
        if rests {
            game.click(table);
            assert!(game.run().is_resting);
        }
        let mut frames = 0;
        while !game.run().is_docked() {
            game.frame();
            frames += 1;
        }
        assert!(!game.run().is_resting || game.run().is_docked());
        (frames as f32 * FRAME, game.run().fire.fuel)
    };
    let (slow, fuel) = rides(false);
    let (fast, fuel_after_rest) = rides(true);
    assert!(fast < slow / 6.0, "{fast} {slow}");
    assert!((fuel - fuel_after_rest).abs() < 1.0);
}

#[test]
fn nobody_rests_when_the_fire_does_not_last_or_sleeps_through_a_blow() {
    let mut game = Game::at_the_halt();
    game.run().depart(Stop::Post);
    game.run().fire = Fire::burning(6.0);
    let table = game.fixture(Action::RouteTable);
    game.put(Vec2::new(2.6, 1.6), FLOOR, true);
    game.wait(0.5);
    game.click(table);
    assert!(!game.run().is_resting, "the fire is about to die");
    game.run().fire = Fire::burning(20.0);
    game.click(table);
    assert!(game.run().is_resting);
    game.wait_until(4.0, |game| !game.run().is_resting);
    assert!(game.run().fire_lasts() > 6.0, "gets up in time to shovel");
    game.run().fire = Fire::burning(80.0);
    game.click(table);
    assert!(game.run().is_resting);
    game.run().lose(5.0, Toll::Strangers);
    game.wait(0.05);
    assert!(!game.run().is_resting, "awake");
    game.click(table);
    assert!(game.run().is_resting);
    game.hold(KeyCode::KeyS, 0.1);
    assert!(!game.run().is_resting, "gets up");
}

#[test]
fn the_bridge_to_the_plant_wakes_whoever_rests() {
    let mut game = Game::at_the_halt();
    game.run().depart(Stop::Station);
    game.run().fire = Fire::burning(80.0);
    let table = game.fixture(Action::RouteTable);
    game.put(Vec2::new(2.6, 1.6), FLOOR, true);
    game.wait(1.0);
    game.click(table);
    assert!(game.run().is_resting);
    let is_there = |game: &mut Game| {
        let bridge = game.0.world().resource::<Motion>().bridge;
        bridge.is_some_and(|it| it.keeps_awake())
    };
    game.wait_until(8.0, is_there);
    game.wait(0.1);
    assert!(!game.run().is_resting, "awake");
    game.click(table);
    assert!(!game.run().is_resting, "not before it is behind the train");
    game.wait_until(30.0, |game| !is_there(game));
    game.click(table);
    assert!(game.run().is_resting);
}

/// The last pieces only fall once the train has left them, so a train that stands would wait for good.
#[test]
fn the_view_comes_back_when_the_train_stops_while_the_bridge_falls() {
    let mut game = Game::at_the_halt();
    game.run().depart(Stop::Station);
    let looks = |game: &mut Game| game.0.world().resource::<Outlook>().0.is_some();
    game.stoke_until(30.0, looks);
    // Near the stop it would roll on without a fire.
    game.run().journey = Journey::leg(Stop::Station, 30.0);
    game.run().fire.fuel = 0.0;
    game.wait_until(6.0, |game| !looks(game));
    let motion = game.0.world().resource::<Motion>();
    assert!(motion.speed < 1.5 && motion.bridge.is_some());
}

/// Seconds at a stop until the visitors have got this far, with the fire held at so much fuel.
fn visitors_take(fuel: f32, near: Near) -> f32 {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    let mut frames = 0;
    while game.run().visitors.near < near {
        game.run().fire.fuel = fuel;
        game.run().me.warmth = 100.0;
        game.frame();
        frames += 1;
        assert!(frames < 60 * 400, "nobody comes");
    }
    frames as f32 * FRAME
}

#[test]
fn a_good_fire_holds_the_visitors_off() {
    let [good, weak, out] = [40.0, 6.0, 0.0].map(|fuel| visitors_take(fuel, Near::Inside));
    assert!(good > 1.8 * weak && weak > 1.3 * out, "{good} {weak} {out}");
    // Long enough for two trips and to get warm after each.
    assert!(visitors_take(40.0, Near::Calling) > 150.0);
}

/// They find their way through every stop to the door and climb in. Each stop has a thread of its own.
#[test]
fn visitors_climb_in_at_every_stop() {
    std::thread::scope(|threads| {
        for stop in Stop::ALL {
            threads.spawn(move || visitors_climb_in_at(stop));
        }
    });
}

fn visitors_climb_in_at(stop: Stop) {
    // Those who live at the stop stay where they are and keep nobody away.
    let mut game = Game::at_a_hard_stop(stop);
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    game.run().fire = Fire::dead();
    let mut came = [false; 2];
    // Each round has its own dice. The last one at the door takes up to two minutes.
    for _ in 0..60 * 150 {
        game.run().me.warmth = 100.0;
        game.frame();
        let world = game.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        for (_, at) in strangers.iter(world).filter(|(other, _)| other.aboard) {
            let by_the_door = at.tile.x > 2.5 && (6.5..8.5).contains(&at.tile.y);
            came[usize::from(by_the_door)] = true;
        }
        if came == [true; 2] {
            break;
        }
    }
    assert_eq!(came, [true; 2], "{stop:?}: by a window, by the door");
}

#[test]
fn the_call_goes_past_the_locked_laboratory_to_someone_who_can_board() {
    let mut game = Game::at_a_hard_stop(Stop::Laboratory);
    game.clear_the_deck();
    game.put(Vec2::new(2., 2.4), FLOOR, true);
    // Closest to the platform, but behind the jammed door in the west room.
    let room = Vec2::new(10.5, 4.5);
    let at = OUTSIDE_THE_DOOR + Vec2::Y * 9.;
    let ground = game.0.world().resource::<Ground>();
    assert!(ground.way(room, OUTSIDE_THE_DOOR, false).is_none());
    assert!(ground.way(at, OUTSIDE_THE_DOOR, false).is_some());
    game.send(new_stranger(Breed::Walker, false), room, 0.);
    game.send(new_stranger(Breed::Walker, false), at, 0.);
    game.run().visitors.noise = 150;
    game.wait_until(2., |game| game.run().visitors.near == Near::Inside);
    let world = game.0.world_mut();
    let mut actors = world.query::<(&Stranger, &Pos)>();
    let ground = world.resource::<Ground>();
    let arrivals: Vec<_> = actors
        .iter(world)
        .filter(|(other, _)| other.is_a_visitor() && !other.watches() && !other.aboard)
        .map(|(_, pos)| pos.tile)
        .collect();
    assert!(!arrivals.is_empty());
    for place in arrivals {
        assert!(
            ground.way(place, OUTSIDE_THE_DOOR, false).is_some(),
            "{place}"
        );
    }
}

/// From the door a shooter sees nobody through the side of the train, and comes in all the same.
#[test]
fn a_shooter_who_is_called_climbs_in() {
    let mut game = Game::at_a_hard_stop(Stop::Halt);
    game.clear_the_deck();
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    let mut other = new_stranger(Breed::Shooter, false);
    other.come_in();
    let at = OUTSIDE_THE_DOOR + Vec2::X * 2.0;
    game.send(other, at, 0.0);
    game.wait_until(15.0, |game| !game.strangers_aboard().is_empty());
}

/// The first place they come in is a car that is won and cold, and they go for what stands there.
#[test]
fn a_cold_car_is_the_way_in() {
    let mut game = Game::at_a_hard_stop(Stop::Halt);
    game.clear_the_deck();
    let mut run = game.run();
    run.heating[1] = false;
    let cost = Kind::Press.make().cost;
    run.belongings.retain(|thing| thing.kind != Kind::Press);
    let press = run.settle(Kind::Press, Place::new(0, 13), cost).id;
    game.put(Vec2::new(2.0, 2.4), FLOOR, true);
    game.wait_until(300.0, |game| {
        let mut run = game.run();
        run.fire.fuel = 50.0;
        run.me.warmth = 100.0;
        run.belonging(press).is_none_or(|press| !press.is_built())
    });
    assert!(game.run().visitors.near >= Near::AtTheWindows);
    let stove = game.run().stove();
    assert!(game.run().is_burning(), "the stove was not first {stove:?}");
}

#[test]
fn whoever_hangs_on_outside_falls_off_when_the_train_rolls() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.wait_until(400.0, |game| {
        game.run().fire.fuel = 50.0;
        game.run().me.warmth = 100.0;
        game.run().visitors.near == Near::AtTheWindows
    });
    let faces = |game: &mut Game| {
        let world = game.0.world_mut();
        world.query::<&Face>().iter(world).count()
    };
    game.wait(0.1);
    assert!(faces(&mut game) > 0);
    game.run().depart(Stop::Post);
    game.wait(0.1);
    assert_eq!(faces(&mut game), 0);
    assert_eq!(game.run().visitors.near, Near::Nowhere);
    game.wait(20.0);
    assert!(game.strangers_aboard().is_empty());
}

#[test]
fn the_lever_drives_off_at_once_and_costs_what_it_says() {
    for coal in [9, 3] {
        let mut game = Game::at_the_halt();
        let mut run = game.run();
        run.coal = coal;
        run.fire = Fire::burning(30.0);
        run.visitors.near = Near::AtTheWindows;
        let table = game.fixture(Action::RouteTable);
        game.put(Vec2::new(2.6, 1.6), FLOOR, true);
        game.click(table);
        assert_eq!(game.open_page(), None, "nobody has the time to choose");
        let lever = game.fixture(Action::Lever);
        game.work(lever, 0.9);
        assert_eq!(game.run().coal, coal.saturating_sub(5));
        assert_eq!(game.run().fire.notch, Notch::Low);
        assert!(matches!(game.run().journey, Journey::Leg { .. }));
        game.wait(2.5);
        assert!(game.0.world().resource::<Motion>().speed > 0.5, "it rolls");
    }
}

/// Nobody is lost as long as something of the train is left.
#[test]
fn the_boards_on_the_wall_burn_when_the_coal_is_gone() {
    let mut game = Game::later_on();
    let mut run = game.run();
    (run.coal, run.wood) = (0, 0);
    run.fire = Fire::dead();
    let boards = {
        let world = game.0.world_mut();
        let mut panels = world.query_filtered::<&Pos, With<Panel>>();
        let mut tiles = panels.iter(world).map(|pos| pos.tile);
        tiles.find(|tile| tile.y == WINDOWS[1]).unwrap()
    };
    let beside = walkable_near(&game.run(), boards).as_vec2() + 0.5;
    game.put(beside, FLOOR, true);
    game.wait(0.1);
    assert!(game.run().has_run_dry);
    game.aim(boards);
    game.frame();
    assert_eq!(game.target_action(), Some(Action::Panelling));
    game.press(MouseButton::Right, 1.0);
    game.wait(1.5);
    assert_eq!(game.run().holds(Loot::Wood), PANEL_WOOD);
    let stove = game.run().stove().tile;
    game.put(stove + Vec2::new(0.4, 1.2), FLOOR, true);
    game.work(stove, 0.5);
    game.wait(0.5);
    assert!(game.run().is_burning());
}

/// Plays a round the way a person does who thinks a little: out for what the fire and the bench need,
/// back before the cold bites, and on before anybody climbs in.
struct Bot {
    game: Game,
    /// Never leaves the first stop, and fights for it.
    stays: bool,
    /// Has been outside so many times at this stop.
    trips_out: u32,
    was_aboard: bool,
    /// What it could not get at.
    given_up: Vec<Vec2>,
    at_it_for: f32,
    report: Vec<String>,
    since: f32,
    /// Seconds for which something has been wrong aboard.
    haunted_for: f32,
    /// Where the last keys did not quite lead, so that the next ones make up for it.
    owed: Vec2,
    /// Seconds since it last let go of the button.
    held_for: f32,
    /// Wins so many cars, one after each stop, and pays nothing for them.
    cars: usize,
    /// What the others are walking to.
    claimed: Vec<Vec2>,
    heap: Option<Vec2>,
    /// Has done everything it wants to do at this stop, and so have the others.
    is_ready: bool,
    are_ready: bool,
    falls: u32,
    was_down: bool,
    /// The stop at which it counts its trips.
    at_stop: u32,
}

/// One decision of the bot.
const THINKS: f32 = 0.1;

impl Bot {
    fn new(seed: u64, stays: bool) -> Self {
        Self::with_legacy(1, seed, stays, Legacy::default())
    }

    fn with_legacy(players: usize, seed: u64, stays: bool, legacy: Legacy) -> Self {
        let mut game = Game::with_so_many(players);
        game.0.insert_resource(read_creatures());
        game.run().legacy = legacy;
        game.run().rng = fastrand::Rng::with_seed(seed);
        game.set_off();
        game.wait_until(20.0, |game| game.is_in_control());
        Self::sitting_at(game, stays)
    }

    fn sitting_at(game: Game, stays: bool) -> Self {
        Self {
            game,
            stays,
            trips_out: 0,
            was_aboard: true,
            given_up: Vec::new(),
            at_it_for: 0.0,
            report: Vec::new(),
            since: 0.0,
            haunted_for: 0.0,
            owed: Vec2::ZERO,
            held_for: 0.0,
            cars: 0,
            claimed: Vec::new(),
            heap: None,
            is_ready: false,
            are_ready: true,
            falls: 0,
            was_down: false,
            at_stop: 0,
        }
    }

    fn let_go(&mut self) {
        self.game.keys().release_all();
        self.game.buttons().release_all();
    }

    /// Holds down the keys that go this way.
    fn walk(&mut self, way: Vec2) {
        if way.length() < 0.05 {
            return;
        }
        use KeyCode::{KeyA, KeyD, KeyS, KeyW};
        let options: [&[KeyCode]; 8] = [
            &[KeyW],
            &[KeyW, KeyD],
            &[KeyD],
            &[KeyD, KeyS],
            &[KeyS],
            &[KeyS, KeyA],
            &[KeyA],
            &[KeyA, KeyW],
        ];
        // Through its own eyes ahead is somewhere else.
        let heading = self.game.0.world().get_resource::<Heading>();
        let heading = heading.copied().unwrap_or_default();
        let towards = |keys: &[KeyCode]| {
            let has = |key: KeyCode| f32::from(u8::from(keys.contains(&key)));
            let on_screen = Vec2::new(has(KeyD) - has(KeyA), has(KeyW) - has(KeyS));
            screen_to_tile_direction(heading.turn(on_screen))
        };
        self.owed = (self.owed + way.normalize()).clamp_length_max(1.5);
        let share = |keys: &[KeyCode]| towards(keys).dot(self.owed);
        let best = options
            .into_iter()
            .max_by(|a, b| share(a).total_cmp(&share(b)))
            .unwrap();
        self.owed -= towards(best);
        for key in best {
            self.game.keys().press(*key);
        }
    }

    fn walk_to(&mut self, to: Vec2) -> bool {
        let (at, aboard) = (self.game.place(), self.game.player().aboard);
        let way = self.game.0.world().resource::<Ground>().way(at, to, aboard);
        match way {
            Some(way) => self.walk(way),
            None => return false,
        }
        true
    }

    /// Whoever hunts the bot from close by, the nearest first.
    fn foe(&mut self) -> Option<(Vec2, bool)> {
        let (at, aboard) = (self.game.place(), self.game.player().aboard);
        let world = self.game.0.world_mut();
        let mut strangers = world.query::<(&Stranger, &Pos)>();
        strangers
            .iter(world)
            .filter(|(other, _)| other.aboard == aboard && other.is_hunting())
            .map(|(other, there)| (there.tile, other.is_open()))
            .filter(|(there, _)| there.distance(at) < if aboard { 9.0 } else { 6.5 })
            .min_by(|(a, _), (b, _)| a.distance(at).total_cmp(&b.distance(at)))
    }

    fn fight(&mut self, foe: Vec2, is_about_to_strike: bool) {
        let at = self.game.place();
        let away = foe.distance(at);
        self.game.aim(foe);
        let run = self.game.run();
        let is_loaded = run.me.gun().is_some_and(|held| held.loaded > 0) && run.me.loading == 0.0;
        let can_load = run.me.gun().is_some() && run.me.rounds > 0;
        if is_loaded {
            self.game.buttons().press(MouseButton::Left);
        } else if away < 1.7 {
            self.game.buttons().press(MouseButton::Right);
        } else if can_load {
            self.game.keys().press(KeyCode::KeyR);
        }
        // Not where the blow lands, and otherwise at arm's length.
        if is_about_to_strike && away < 2.6 {
            self.walk((at - foe).perp());
        } else if away < 1.2 || is_loaded && away < 3.0 {
            self.walk(at - foe);
        } else if !is_loaded && !can_load {
            self.walk_to(foe);
        }
    }

    /// Makes what there is enough for. The pages are tested elsewhere.
    fn make_things(&mut self) {
        let mut run = self.game.run();
        for (kind, place) in [
            (Kind::Workbench, Place::new(0, 3)),
            (Kind::Press, Place::new(0, 6)),
        ] {
            let cost = kind.make().cost;
            let is_next = kind == Kind::Workbench || run.has_made(Recipe::Coat);
            let is_paid = run.wood >= cost.wood && run.scrap >= cost.scrap;
            if run.belongings.iter().all(|it| it.kind != kind) && is_next && is_paid {
                run.wood -= cost.wood;
                run.scrap -= cost.scrap;
                run.settle(kind, place, cost);
            }
        }
        for recipe in [
            Recipe::Nailer,
            Recipe::Coat,
            Recipe::Tin,
            Recipe::Scattergun,
            Recipe::Edge,
        ] {
            let cost = recipe.cost();
            let is_open = run.known.contains(&recipe) && !run.has_made(recipe);
            if !is_open || !run.has_built(Kind::Workbench) {
                continue;
            }
            if run.wood >= cost.wood && run.scrap >= cost.scrap {
                run.wood -= cost.wood;
                run.scrap -= cost.scrap;
                run.finish_recipe(recipe);
                run.me.rounds += if recipe.gun().is_some() { 24 } else { 0 };
            }
            break;
        }
        if run.has_built(Kind::Press) && run.me.rounds < 40 && run.scrap > 2 {
            run.scrap -= 1;
            run.me.rounds += 6;
        }
    }

    /// Goes to something in the train and holds the left button on it.
    fn work_on(&mut self, at: Vec2, from: Vec2) {
        self.game.aim(at);
        if self.game.place().distance(from) > 0.4 {
            self.walk_to(from);
        }
        if self.game.place().distance(at) < 2.2 {
            // The button stays with what it began with. Whoever sees that nothing happens lets go.
            self.held_for += THINKS;
            if self.held_for > 1.5 {
                self.game.frame();
                self.held_for = 0.0;
            }
            self.game.keys().press(KeyCode::KeyE);
        }
    }

    /// The heap that is worth the walk most.
    fn next_heap(&mut self) -> Option<Vec2> {
        let at = self.game.place();
        let needs_coal = self.game.run().holds(Loot::Coal) < 9;
        let given_up = self.given_up.clone();
        let claimed = self.claimed.clone();
        let world = self.game.0.world_mut();
        let mut rich = world.query::<(&Rich, &Pos)>();
        rich.iter(world)
            .filter(|(_, there)| there.tile.x < 26.0 && !given_up.contains(&there.tile))
            .filter(|(_, there)| !claimed.contains(&there.tile))
            .filter(|(heap, _)| !matches!(heap.kind, RichKind::Tree | RichKind::Door))
            .map(|(heap, there)| {
                let coal = heap.yields.iter().filter(|it| **it == Loot::Coal).count() as f32;
                let rest = heap.yields.len() as f32 - coal;
                let worth = rest + coal * if needs_coal { 3.0 } else { 0.6 };
                (there.tile, there.tile.distance(at) + 4.0 - 2.5 * worth)
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
            .map(|(tile, _)| tile)
    }

    /// A blow in the wrong moment makes it miss the door, so it lets go and tries again.
    fn go_through(&mut self) {
        self.game.frame();
        self.game.keys().press(KeyCode::Space);
    }

    fn outside(&mut self) {
        let at = self.game.place();
        let door = Vec2::new(4.8, 7.4);
        let cold = {
            let world = self.game.0.world_mut();
            let turn = world.resource::<Run>().turn();
            let mut players = world.query::<(&Player, &Exposure)>();
            let mut players = players.iter(world);
            let (_, cold) = players.find(|(it, _)| it.who == turn).unwrap();
            cold.per_second
        };
        let run = self.game.run();
        // The way home, with something to spare.
        let home = (at.distance(door) * 1.5 + 3.0) / run.walking_speed() * -cold;
        let is_enough = run.me.warmth < home + 24.0 || run.is_bag_full();
        let has_to_go = run.visitors.near >= Near::Calling || is_enough;
        if let Some((foe, strikes)) = self.foe().filter(|_| !has_to_go) {
            return self.fight(foe, strikes);
        }
        let heap = self.next_heap().filter(|_| !has_to_go);
        self.heap = heap;
        let Some(heap) = heap else {
            self.game.aim(door);
            if at.distance(door) > 0.6 {
                self.walk_to(door);
            } else {
                self.go_through();
            }
            return;
        };
        self.game.aim(heap);
        if at.distance(heap) > 1.6 {
            self.at_it_for += THINKS;
            if !self.walk_to(heap) || self.at_it_for > 14.0 {
                self.given_up.push(heap);
                self.at_it_for = 0.0;
            }
            return;
        }
        // Behind a wall, or something else is in the way.
        self.game.frame();
        if self.game.target_action() != Some(Action::Rich) {
            self.at_it_for += 0.5;
            if self.at_it_for > 14.0 {
                self.given_up.push(heap);
                self.at_it_for = 0.0;
            }
            self.walk_to(heap);
        }
        self.game.keys().press(KeyCode::KeyE);
    }

    /// Everything that can be done aboard. Says whether there was something.
    fn inside(&mut self) -> bool {
        if let Some((foe, strikes)) = self.foe() {
            self.fight(foe, strikes);
            return true;
        }
        let face = {
            let world = self.game.0.world_mut();
            let mut faces = world.query::<(&Face, &Pos)>();
            faces.iter(world).map(|(_, at)| at.tile).next()
        };
        if let Some(face) = face {
            self.game.aim(face);
            self.walk_to(Vec2::new(0.9, face.y + 0.45));
            if self.game.place().distance(face) < 1.9 {
                self.game.buttons().press(MouseButton::Right);
            }
            return true;
        }
        self.make_things();
        // Whoever looks finds what is wrong and ends it. The ways to do that are tested elsewhere.
        self.haunted_for = match self.game.run().haunt() {
            Some(_) => self.haunted_for + THINKS,
            None => 0.0,
        };
        if self.haunted_for > 12.0 {
            self.game.run().drive_out();
        }
        let stove = self.game.run().stove().tile;
        let by_the_stove = Vec2::new(1.5, 1.9);
        let run = self.game.run();
        let has_fuel = run.holds(Loot::Coal) > 0 || !run.is_burning() && run.holds(Loot::Wood) > 0;
        let wants = if run.is_docked() { 30.0 } else { 26.0 };
        // Nobody gets warm with somebody on their back, and that one cannot stand the fire.
        if run.me.rider.is_some() && run.fire.fuel > 8.0 {
            let at = self.game.place();
            self.game.aim(at + (at - stove) * 3.0);
            if at.distance(by_the_stove) > 0.4 {
                self.walk_to(by_the_stove);
            }
            return true;
        }
        if run.me.is_wounded && run.is_burning() || has_fuel && run.fire.fuel < wants {
            self.work_on(stove, by_the_stove);
            return true;
        }
        if run.is_draughty {
            let window = self.game.fixture(Action::Window);
            self.work_on(window, Vec2::new(1.0, window.y));
            return true;
        }
        if !run.me.bag.is_empty() {
            let stores = self.game.fixture(Action::Stores);
            self.work_on(stores, Vec2::new(2.6, 7.4));
            return true;
        }
        if run.warmth_share() < 92.0 && run.is_burning() {
            self.walk_to(by_the_stove);
            return true;
        }
        false
    }

    fn drive_off(&mut self) {
        let run = self.game.run();
        let is_ready = run.fire.fuel > 34.0 || run.holds(Loot::Coal) == 0;
        if run.is_too_late_to_choose() {
            let lever = self.game.fixture(Action::Lever);
            return self.work_on(lever, Vec2::new(2.6, 1.6));
        }
        if !is_ready {
            let stove = self.game.run().stove().tile;
            return self.work_on(stove, Vec2::new(1.5, 1.9));
        }
        self.is_ready = true;
        if !self.are_ready || self.game.run().waits_for_mate() {
            return;
        }
        self.note("leaves");
        let mut run = self.game.run();
        let fork = run.forks[0];
        run.depart(fork.stop);
        run.forks = vec![fork];
        self.trips_out = 0;
        self.given_up.clear();
    }

    fn note(&mut self, what: &str) {
        let (since, run) = (self.since, self.game.run());
        let line = format!(
            "{since:5.0} s  {what:9} stop {} {}  out {}  warmth {:3.0}  fuel {:3.0}  coal {:2} wood {:2} scrap {:2} rounds {:3}  {:?} visitors {:?}  strangers took {:3.0}",
            run.trips,
            match run.journey {
                Journey::Docked(stop) => stop.name(),
                _ => "on the way",
            },
            self.trips_out,
            run.me.warmth,
            run.fire.fuel,
            run.coal,
            run.wood,
            run.scrap,
            run.me.rounds,
            run.me.gun().map(|held| held.gun),
            run.visitors.near,
            run.me.tolls[Toll::Strangers as usize],
        );
        self.report.push(line);
    }

    fn think(&mut self) {
        self.let_go();
        self.since += THINKS;
        if self.game.open_page() == Some(MenuKind::Learn) {
            self.pick_skill();
            return;
        }
        self.heap = None;
        let is_down = self.game.run().me.fallen.is_some();
        self.falls += u32::from(is_down && !self.was_down);
        self.was_down = is_down;
        if is_down || self.helps() {
            return;
        }
        // Whoever has pulled out of the last one, and however.
        let stop = self.game.run().trips;
        if stop != self.at_stop {
            self.at_stop = stop;
            self.is_ready = false;
            self.trips_out = 0;
            self.given_up.clear();
        }
        let is_aboard = self.game.player().aboard;
        if is_aboard != self.was_aboard {
            self.was_aboard = is_aboard;
            self.trips_out += u32::from(!is_aboard);
            self.at_it_for = 0.0;
            self.note(if is_aboard { "comes in" } else { "goes out" });
        }
        let is_dying = self.game.run().me.warmth < 15.0 && self.since % 2.0 < THINKS;
        if is_dying {
            let (at, foe, action) = (self.game.place(), self.foe(), self.game.target_action());
            self.note(&format!("DYING at {at} foe {foe:?} {action:?}"));
        }
        if !is_aboard {
            self.outside();
        } else if self.game.run().is_docked() {
            if self.inside() {
                return;
            }
            let run = self.game.run();
            let has_enough = run.holds(Loot::Coal) >= 6 && self.trips_out >= 2;
            let is_called = run.visitors.near >= Near::Calling;
            if self.stays {
                // Out again as long as nobody is at the door.
                if is_called && run.holds(Loot::Coal) + run.holds(Loot::Wood) > 0 {
                    return;
                }
            } else if has_enough || is_called || self.trips_out >= 4 {
                return self.drive_off();
            }
            // Nothing is left out there that is worth a walk.
            if self.next_heap().is_none() {
                if !self.stays {
                    self.drive_off();
                }
                return;
            }
            let door = Vec2::new(3.2, 7.2);
            if self.game.place().distance(door) > 0.6 {
                self.walk_to(door);
            } else {
                self.go_through();
            }
        } else {
            let mut run = self.game.run();
            // It runs from the other train and turns the fire down before the boiler goes.
            run.fire.notch = match run.rival.is_heard() && run.rival.is_hunting() {
                true if run.fire.pressure < 0.7 => Notch::Full,
                _ => Notch::Normal,
            };
            self.inside();
        }
    }

    /// Goes to a friend who lies there and pulls them up. Whoever stands in between comes first.
    fn helps(&mut self) -> bool {
        let (me, aboard) = (self.game.place(), self.game.player().aboard);
        let (turn, lie, stand): (usize, Vec<usize>, Vec<usize>) = {
            let run = self.game.run();
            let lies = |who: &usize| run.person(*who).is_some_and(|it| it.fallen.is_some());
            let (lie, stand) = run.taken().partition(lies);
            (run.turn(), lie, stand)
        };
        // Whoever is about to fall as well goes home first.
        if lie.is_empty() || !aboard && self.game.run().me.warmth < 22.0 {
            return false;
        }
        let world = self.game.0.world_mut();
        let mut players = world.query::<(&Player, &Pos)>();
        let people: Vec<(usize, Vec2, bool)> = players
            .iter(world)
            .map(|(it, at)| (it.who, at.tile, it.aboard))
            .collect();
        // One goes, the nearest, and the others carry on.
        let is_mine = |there: Vec2| {
            let nearest = people
                .iter()
                .filter(|(who, ..)| stand.contains(who))
                .min_by(|(a, x, _), (b, y, _)| {
                    let away = |at: &Vec2| at.distance(there);
                    away(x).total_cmp(&away(y)).then(a.cmp(b))
                });
            nearest.is_some_and(|(who, ..)| *who == turn)
        };
        let lying = people
            .iter()
            .filter(|(who, at, _)| lie.contains(who) && is_mine(*at))
            .min_by(|(_, a, _), (_, b, _)| a.distance(me).total_cmp(&b.distance(me)));
        let Some((_, at, is_inside)) = lying.copied() else {
            return false;
        };
        if let Some((foe, strikes)) = self.foe().filter(|(foe, _)| foe.distance(me) < 3.5) {
            self.fight(foe, strikes);
            return true;
        }
        match (aboard, is_inside) {
            (true, false) => {
                if self.game.run().warmth_share() < 60.0 {
                    return false;
                }
                let door = Vec2::new(3.2, 7.2);
                if me.distance(door) > 0.6 {
                    self.walk_to(door);
                } else {
                    self.game.keys().press(KeyCode::Space);
                }
            }
            (false, true) => {
                let door = Vec2::new(4.8, 7.4);
                self.game.aim(door);
                if me.distance(door) > 0.6 {
                    self.walk_to(door);
                } else {
                    self.game.keys().press(KeyCode::Space);
                }
            }
            _ => {
                self.game.aim(at);
                if me.distance(at) > 1.0 {
                    self.walk_to(at);
                } else {
                    self.game.keys().press(KeyCode::KeyE);
                }
            }
        }
        true
    }

    /// Until so many stops lie behind or it is dead. Says how long that took.
    fn play(&mut self, stops: u32, at_most: f32) -> f32 {
        while self.since < at_most {
            let mut run = self.game.run();
            if run.cars_open <= self.cars.min(run.trips as usize) {
                run.win_car();
            }
            self.think();
            self.game.wait(THINKS);
            let run = self.game.run();
            if run.ending.is_some() || run.trips >= stops && run.is_docked() {
                break;
            }
        }
        let ending = self.game.run().ending;
        let tolls = self.game.run().worst_tolls();
        self.note(&format!("{ending:?} {tolls:?}"));
        self.since
    }
}

/// Several bots in one world. Each of them thinks for itself, they only leave each other's heaps alone
/// and leave a stop together.
struct Band {
    bots: Vec<Bot>,
    /// Which of them has the game.
    holder: usize,
    /// The coal in the stores each time the train left a stop, and the wood and the scrap.
    left_with: Vec<u32>,
    pieces: Vec<u32>,
    /// What the strangers have taken from each. `Person::tolls` forgets what has been warmed up again.
    hurt: [f32; SEATS],
    /// The same for all together: in the snow, aboard at a stop, on the line, and beside the other train.
    where_hurt: [f32; 4],
    docked_for: f32,
    /// Stops that they left with the first call behind them.
    called_at: u32,
    /// For each stop: seconds, kills, what each has lost, guns.
    by_stop: Vec<[f32; 4]>,
}

impl Band {
    fn new(players: usize, seed: u64) -> Self {
        Self::with_legacy(players, seed, Legacy::default())
    }

    fn with_legacy(players: usize, seed: u64, legacy: Legacy) -> Self {
        let mut first = Bot::with_legacy(players, seed, false, legacy);
        // No rule may ask what a picture shows, and nobody looks at these.
        let mut schedules = first.game.0.world_mut().resource_mut::<Schedules>();
        schedules.insert(Schedule::new(crate::steps::Picture));
        schedules.insert(Schedule::new(PostUpdate));
        let mut bots = vec![first];
        // The game goes to whoever thinks.
        bots.extend((1..players).map(|_| Bot::sitting_at(Game(App::empty()), false)));
        Self {
            bots,
            holder: 0,
            left_with: Vec::new(),
            pieces: Vec::new(),
            hurt: [0.0; SEATS],
            where_hurt: [0.0; 4],
            docked_for: 0.0,
            called_at: 0,
            by_stop: vec![[0.0; 4]],
        }
    }

    fn hand_over(&mut self, to: usize) {
        let from = std::mem::replace(&mut self.holder, to);
        if from != to {
            let game = std::mem::replace(&mut self.bots[from].game, Game(App::empty()));
            self.bots[to].game = game;
        }
        self.bots[to].game.sit(to);
    }

    fn play(&mut self, stops: u32, at_most: f32) -> f32 {
        let players = self.bots.len();
        let mut seconds = 0.0;
        while seconds < at_most {
            for who in 0..players {
                self.hand_over(who);
                self.bots[who].claimed = (0..players)
                    .filter(|other| *other != who)
                    .filter_map(|other| self.bots[other].heap)
                    .collect();
                let run = self.bots[who].game.run();
                let stands: Vec<bool> = (0..players)
                    .map(|who| run.person(who).is_some_and(|it| it.fallen.is_none()))
                    .collect();
                self.bots[who].are_ready = (0..players)
                    .all(|other| other == who || !stands[other] || self.bots[other].is_ready);
                let (was_docked, coal, pieces, is_called) = {
                    let run = self.bots[who].game.run();
                    let is_called = run.visitors.near >= Near::Calling;
                    (run.is_docked(), run.coal, run.wood + run.scrap, is_called)
                };
                self.bots[who].think();
                if was_docked && !self.bots[who].game.run().is_docked() {
                    self.left_with.push(coal);
                    self.pieces.push(pieces);
                    self.called_at += u32::from(is_called);
                }
            }
            self.hand_over(0);
            let game = &mut self.bots[0].game;
            let taken = |game: &mut Game| {
                let mut taken = [0.0; SEATS];
                game.run().for_each(|run| {
                    taken[run.turn()] = run.me.tolls[Toll::Strangers as usize];
                });
                taken
            };
            for _ in 0..(THINKS / FRAME) as usize {
                let before = taken(game);
                game.frame();
                let after = taken(game);
                let run = game.run();
                for who in run.taken() {
                    let hurt = (after[who] - before[who]).max(0.0);
                    let is_out = run.person(who).is_some_and(|it| it.is_out);
                    let place = match run.is_docked() {
                        _ if run.rival.is_beside() => 3,
                        true if is_out => 0,
                        true => 1,
                        false => 2,
                    };
                    self.hurt[who] += hurt;
                    self.where_hurt[place] += hurt;
                }
            }
            seconds += THINKS;
            let run = game.run();
            self.by_stop.resize(run.trips as usize + 1, [0.0; 4]);
            let hurt = self.hurt.iter().sum::<f32>() / players as f32;
            let sum = |what: usize| {
                self.by_stop
                    .iter()
                    .rev()
                    .skip(1)
                    .map(|it| it[what])
                    .sum::<f32>()
            };
            let (kills_before, hurt_before) = (sum(1), sum(2));
            let last = self.by_stop.last_mut().unwrap();
            last[0] += if run.is_docked() { THINKS } else { 0.0 };
            last[1] = run.tally.kills as f32 / players as f32 - kills_before;
            last[2] = hurt - hurt_before;
            last[3] = run.me.guns.len() as f32;
            self.docked_for += if run.is_docked() { THINKS } else { 0.0 };
            if run.ending.is_some() || run.trips >= stops && run.is_docked() {
                break;
            }
        }
        seconds
    }
}

/// How far a band gets for each number of players: `cargo test how_the_bands -- --ignored --nocapture`.
/// `BANDS=34` only sends those with three and four, and `ROUNDS=24` more of each. What stands behind ±
/// is how far the mean itself may be off, not how far apart two rounds are.
#[test]
#[ignore = "a report to read, not a check"]
fn how_the_bands_fare() {
    const AT_ONCE: usize = 3;
    const STOPS: u32 = 8;
    const WHAT: [&str; 17] = [
        "stops",
        "died",
        "falls each",
        "hurt each",
        "hurt/stop",
        "kills each",
        "kills/stop",
        "coal left",
        "wood+scrap",
        "s at a stop",
        "seconds",
        "called at",
        "hurt outside",
        "hurt aboard",
        "hurt on the line",
        "hurt by the train",
        "level",
    ];
    let rounds: u64 = std::env::var("ROUNDS").map_or(12, |it| it.parse().unwrap());
    let bands = bands();
    let play = |players: usize, seed: u64| {
        let mut band = Band::new(players, seed);
        let seconds = band.play(STOPS, 1500.0);
        let falls: u32 = band.bots.iter().map(|bot| bot.falls).sum();
        let run = band.bots[0].game.run();
        let (trips, kills, ending, level) =
            (run.trips, run.tally.kills, run.ending, run.top_level());
        println!(
            "{players} players, {seed}: {trips} stops in {seconds:.0} s, {ending:?}, level {level}, falls {falls}, kills {kills}, hurt {:.0?}, in the snow, aboard, on the line, beside the train {:.0?}, called at {}, {:.0} s at stops, left with coal {:?}",
            &band.hurt[..players],
            band.where_hurt,
            band.called_at,
            band.docked_for,
            band.left_with
        );
        let each = players as f32;
        for (stop, it) in band.by_stop.iter().enumerate() {
            println!(
                "@ {players} {seed} {stop} {:.0} {:.2} {:.1} {:.0}",
                it[0], it[1], it[2], it[3]
            );
        }
        // The stops at which it has been, with the last one.
        let stops = trips as f32 + if ending.is_some() { 1.0 } else { 0.0 };
        let hurt = band.hurt.iter().sum::<f32>() / each;
        let mean = |all: &[u32]| all.iter().sum::<u32>() as f32 / all.len().max(1) as f32;
        [
            trips as f32,
            f32::from(u8::from(ending.is_some())),
            falls as f32 / each,
            hurt,
            hurt / stops.max(1.0),
            kills as f32 / each,
            kills as f32 / each / stops.max(1.0),
            mean(&band.left_with),
            mean(&band.pieces),
            band.docked_for / stops.max(1.0),
            seconds,
            band.called_at as f32,
            band.where_hurt[0] / each,
            band.where_hurt[1] / each,
            band.where_hurt[2] / each,
            band.where_hurt[3] / each,
            level as f32,
        ]
    };
    // Those with the most people take the longest, so nobody waits for them at the end.
    let mut to_play: Vec<(usize, u64)> = bands
        .iter()
        .flat_map(|players| (0..rounds).map(|seed| (*players, seed)))
        .collect();
    to_play.sort_by_key(|(players, seed)| (*seed, std::cmp::Reverse(*players)));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let played: Vec<(usize, [f32; WHAT.len()])> = std::thread::scope(|scope| {
        let work = || {
            let mut played = Vec::new();
            while let Some((players, seed)) =
                to_play.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
            {
                played.push((*players, play(*players, *seed)));
            }
            played
        };
        let threads: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(work)).collect();
        let played = threads.into_iter().flat_map(|it| it.join().unwrap());
        played.collect()
    });
    for players in bands {
        let of_them: Vec<_> = played.iter().filter(|it| it.0 == players).collect();
        let count = of_them.len() as f32;
        let line: Vec<String> = (0..WHAT.len())
            .map(|what| {
                let mean = of_them.iter().map(|it| it.1[what]).sum::<f32>() / count;
                let off = of_them
                    .iter()
                    .map(|it| (it.1[what] - mean).powi(2))
                    .sum::<f32>();
                let off = (off / (count - 1.0).max(1.0) / count).sqrt();
                format!("{} {mean:.2} ±{off:.2}", WHAT[what])
            })
            .collect();
        println!("== {players} players: {}", line.join(", "));
    }
}

/// `cargo test how_the_bots -- --ignored --nocapture` shows how rounds go.
#[test]
#[ignore = "a report to read, not a check"]
fn how_the_bots_fare() {
    const CAREFUL: u64 = 28;
    const STAY: u64 = 4;
    let stops = std::env::var("STOPS").map_or(5, |it| it.parse().unwrap());
    // `RACK=3` gives them every upgrade of every weapon, `COLD=5` the deepest cold.
    let cold = std::env::var("COLD").map_or(0, |it| it.parse().unwrap());
    let level = std::env::var("RACK").map_or(0, |it| it.parse().unwrap());
    let mut legacy = Legacy::default();
    legacy.progress.rack = crate::legacy::rack::Rack::with_all(level, cold);
    let careful = (0..CAREFUL).map(|seed| (seed, false));
    let all: Vec<(u64, bool)> = careful.chain((0..STAY).map(|seed| (seed, true))).collect();
    let mut there = 0;
    // The computer has other things to do as well.
    for some in all.chunks(4) {
        let threads: Vec<_> = some
            .iter()
            .map(|&(seed, stays)| {
                std::thread::spawn(move || {
                    let mut bot = Bot::with_legacy(1, seed, stays, legacy);
                    let seconds = bot.play(stops, 180.0 * stops as f32);
                    let run = bot.game.run();
                    let who = if stays { "stays" } else { "careful" };
                    let end = format!(
                        "{} stops, {:?}, {} kills, {} bosses",
                        run.trips,
                        run.ending,
                        run.tally.kills,
                        run.bosses_beaten.len()
                    );
                    let report = bot.report.join("\n");
                    println!("== {who} {seed}: {seconds:4.0} s, {end}\n{report}");
                    !stays && run.trips >= stops
                })
            })
            .collect();
        for thread in threads {
            there += u32::from(thread.join().unwrap());
        }
    }
    println!("== {there} of {CAREFUL} careful ones reached {stops} stops");
}

/// Somebody who thinks a little and has upgraded their weapons gets through five stops, on most seeds.
#[test]
fn a_careful_player_gets_through_five_stops() {
    let rounds = [0, 1, 2, 3, 4].map(|seed| {
        std::thread::spawn(move || {
            let mut legacy = Legacy::default();
            legacy.progress.rack = crate::legacy::rack::Rack::with_all(2, 0);
            let mut bot = Bot::with_legacy(1, seed, false, legacy);
            bot.play(5, 1800.0);
            bot.game.run().trips
        })
    });
    let stops = rounds.map(|round| round.join().unwrap());
    assert!(
        stops.iter().filter(|trips| **trips >= 5).count() >= 3,
        "{stops:?}"
    );
}

/// The bench, the gun and all the coal of the first stop do not help whoever never leaves it.
#[test]
fn nobody_lives_at_the_first_stop_for_long() {
    let mut bot = Bot::new(2, true);
    let seconds = bot.play(5, 780.0);
    assert!(
        bot.game.run().ending.is_some(),
        "still there after {seconds} s"
    );
    assert!(seconds > 240.0, "dead after {seconds} s");
}

/// A full stove on arrival is enough for going out twice and getting warm again after each.
#[test]
fn a_full_stove_lasts_for_two_trips() {
    let mut game = Game::at_the_halt();
    game.clear_the_deck();
    game.run().fire = Fire::burning(50.0);
    game.run().me.warmth = 100.0;
    for _ in 0..2 {
        game.put(Vec2::new(9.0, 7.5), 0.0, false);
        game.wait_until(80.0, |game| game.run().me.warmth < 15.0);
        game.put(Vec2::new(2.0, 2.4), FLOOR, true);
        game.wait_until(30.0, |game| game.run().warmth_share() > 98.0);
    }
    assert!(game.run().is_burning());
}

/// `cargo test cars_eat -- --ignored --nocapture` shows whether there is enough coal for them.
#[test]
#[ignore = "a report to read, not a check"]
fn what_the_cars_eat() {
    for stop in Stop::ALL {
        for trips in [1, 3, 6] {
            let mut game = Game::later_on();
            let mut run = game.run();
            run.rng = fastrand::Rng::with_seed(trips.into());
            run.trips = trips;
            run.fire = Fire::burning(90.0);
            run.journey = Journey::leg(stop, 12.0);
            game.wait_until(30.0, |game| game.run().is_docked());
            let world = game.0.world_mut();
            let mut heaps = world.query::<(&Rich, &Pos)>();
            let mut found = [[0; 2]; 2];
            for (heap, at) in heaps.iter(world).filter(|(_, at)| at.tile.x > TRAIN_WIDTH) {
                let is_near = at.tile.distance(Vec2::new(4.7, 7.5)) < 14.0;
                for (index, loot) in [Loot::Coal, Loot::Wood].into_iter().enumerate() {
                    let there = heap.yields.iter().filter(|it| **it == loot).count();
                    found[index][0] += there;
                    found[index][1] += if is_near { there } else { 0 };
                }
            }
            println!(
                "{stop:?} after {trips} stops: [all, within 14 tiles] coal {:?}, wood {:?}",
                found[0], found[1]
            );
        }
    }
    let mut game = Game::at_the_halt();
    for better in [false, true] {
        for car in 0..CARS {
            let mut run = game.run();
            run.cars_open = car + 1;
            run.fire = Fire::burning(50.0);
            if better && car == 0 {
                run.finish_recipe(Recipe::Stove);
            }
            let ride = run.fuel_to_the_next_stop();
            let seconds = ride_lasts(Notch::Normal.pace());
            let coal = run.fuel_in_a_coal();
            println!(
                "better boiler {better}, {car} cars: a ride {:.1} coal, 100 s at a stop {:.1}, full stove {:.0} s on a ride",
                ride / coal,
                ride / seconds * 0.3 * 100.0 / coal,
                run.most_fuel() / (ride / seconds)
            );
        }
    }
    let threads: Vec<_> = (0..4)
        .map(|cars| {
            std::thread::spawn(move || {
                for seed in 0..6 {
                    let mut bot = Bot::new(seed, false);
                    bot.cars = cars;
                    let seconds = bot.play(6, 900.0);
                    let run = bot.game.run();
                    println!(
                        "bot {seed} with {cars} cars: {seconds:.0} s, {} stops, {:?}, coal {} fuel {:.0}",
                        run.trips, run.ending, run.coal, run.fire.fuel
                    );
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

/// Every row of the pages for trying things out does something, one after the other and in any order.
#[test]
fn everything_can_be_tried_out() {
    let mut game = Game::at_the_halt();
    let take = |game: &mut Game, page: MenuKind, wanted: Try| {
        let rows = page.choices();
        let row = rows.iter().position(|it| *it == Choice::Try(wanted));
        let mut menu = game.0.world_mut().resource_mut::<Menu>();
        menu.open(page);
        menu.cursor = row.unwrap();
        game.tap(KeyCode::Enter);
        game.0.world_mut().resource_mut::<Menu>().kind = None;
        game.wait(0.1);
    };
    use MenuKind::{Try as Page, TryEvent, TryNewStop, TryStop};
    take(&mut game, Page, Try::Unhurt);
    take(&mut game, Page, Try::Supplies);
    take(&mut game, Page, Try::Arms);
    assert_eq!(game.run().me.guns.len(), Gun::ALL.len());
    for won in 2..=CARS {
        take(&mut game, Page, Try::NextCar);
        game.wait(1.0);
        assert_eq!(game.run().cars_open, won);
    }
    take(&mut game, TryEvent, Try::Visitors);
    assert_eq!(game.run().visitors.near, Near::Calling);
    for stop in Stop::ALL.into_iter().filter(|stop| *stop != Stop::Station) {
        // From a stop, from outside, and while the last one comes into sight.
        game.put(Vec2::new(7.0, 7.5), 0.0, false);
        take(&mut game, TryStop, Try::Stop(Stop::Halt));
        game.wait(4.0);
        let is_new = TryNewStop.choices().contains(&Choice::Try(Try::Stop(stop)));
        let page = if is_new { TryNewStop } else { TryStop };
        take(&mut game, page, Try::Stop(stop));
        game.wait_until(20.0, |game| game.run().is_docked());
        assert_eq!(game.run().journey, Journey::Docked(stop));
        let there = game.0.world().resource::<Ground>().stop;
        assert_eq!(there, Some(stop), "the map of that stop");
    }
    take(&mut game, TryNewStop, Try::Beaten);
    assert_eq!(game.run().bosses_beaten.len(), 1);
    // Keep the facility last because the three following debug actions go deeper into it.
    game.put(Vec2::new(7.0, 7.5), 0.0, false);
    take(&mut game, TryStop, Try::Stop(Stop::Halt));
    game.wait(4.0);
    take(&mut game, TryStop, Try::Stop(Stop::Station));
    game.wait_until(20.0, |game| game.run().is_docked());
    for _ in 0..3 {
        take(&mut game, TryEvent, Try::Deeper);
        assert!(!game.player().aboard);
        assert!(game.run().is_docked());
    }
    game.put(Vec2::new(2.0, 5.5), FLOOR, true);
    // Without a fire and without furniture there is nothing it could hide in.
    take(&mut game, Page, Try::Supplies);
    take(&mut game, TryEvent, Try::Haunt);
    take(&mut game, TryEvent, Try::Rider);
    let fires = |game: &mut Game| {
        let world = game.0.world_mut();
        let mut fires = world.query_filtered::<(), With<LyingFire>>();
        fires.iter(world).count()
    };
    let before = fires(&mut game);
    take(&mut game, TryEvent, Try::LyingFire);
    assert_eq!(fires(&mut game), before + 1);
    assert!(game.run().me.rider.is_some());
    let intruder = game.run().intruder;
    assert!(game.run().haunt().is_some(), "{intruder:?}");
    take(&mut game, TryEvent, Try::Fight);
    game.run().depart(Stop::Yard);
    take(&mut game, TryEvent, Try::Window);
    assert!(game.run().is_draughty);
    take(&mut game, TryEvent, Try::Throat);
    game.wait_until(30.0, |game| {
        // The wind blows in, and all cars are warm.
        game.run().fire.fuel = 50.0;
        game.run().throat.is_some()
    });
    take(&mut game, TryEvent, Try::Rival);
    game.wait_until(30.0, |game| game.run().rival.is_beside());
    take(&mut game, TryEvent, Try::Cold);
    take(&mut game, TryEvent, Try::FireOut);
    game.wait(20.0);
    assert_eq!(game.run().ending, None, "nothing hurts");
}

impl Game {
    /// Where one of the parts of the station is.
    fn part(&mut self, wanted: Works) -> Vec2 {
        self.fixture(Action::Works(wanted))
    }

    /// Stands this far from a part of the station and holds the left button on it.
    fn work_in_there(&mut self, wanted: Works, from: Vec2, seconds: f32) {
        let at = self.part(wanted);
        self.put(at + from, 0.0, false);
        self.frame();
        self.work(at, seconds);
    }

    fn can_walk(&mut self, from: Vec2, to: Vec2) -> bool {
        let ground = self.0.world().resource::<Ground>();
        ground.way(from, to, false).is_some()
    }

    /// How many of those who stood around the core are after somebody.
    fn awake(&mut self) -> usize {
        let world = self.0.world_mut();
        let mut strangers = world.query_filtered::<&Stranger, With<Sleeps>>();
        strangers.iter(world).filter(|it| it.is_hunting()).count()
    }
}

/// From the page of routes to a car that is warm without a fire.
#[test]
fn whoever_gets_to_the_bottom_of_the_station_brings_its_warmth_home() {
    let mut game = Game::at_a_hard_stop(Stop::Halt);
    let page = MenuKind::Routes;
    assert_eq!(
        game.run().forks.len(),
        3,
        "the third way, and no boss before the second stop of a land"
    );
    let station = game
        .run()
        .forks
        .iter()
        .position(|fork| fork.stop == Stop::Station)
        .expect("the facility is offered");
    game.0.world_mut().resource_mut::<Menu>().open(page);
    game.0.world_mut().resource_mut::<Menu>().cursor = station;
    game.tap(KeyCode::Enter);
    // It asks once more, because there is no way back.
    game.wait(0.5);
    game.tap(KeyCode::Enter);
    let mut run = game.run();
    run.rival = Rival::new(run.legacy).resting();
    run.intruder = None;
    // No tunnel without an end on the way there.
    run.swallowed_on = Some(run.trips);
    run.coal = 60;
    run.fire = Fire::burning(200.0);
    game.get_to(Stop::Station, 60.0);
    assert_eq!(game.run().forks.len(), 2, "once in a round");
    game.run().tries.is_unhurt = true;
    let door = OUTSIDE_THE_DOOR;
    let engine = game.part(Works::Engine);
    let gate = Works::Door(Door::Gate);
    let outside = Vec2::new(0.0, 1.2);

    game.work_in_there(gate, outside, 3.0);
    assert_eq!(game.awake(), 0);
    let is_shut = |game: &mut Game, works: Works| {
        let world = game.0.world_mut();
        let mut parts = world.query::<(&Action, &Pos)>();
        let tile = parts
            .iter(world)
            .find(|(it, _)| **it == Action::Works(works));
        let cell = tile.unwrap().1.tile.floor().as_ivec2();
        !world.resource::<Ground>().is_open(cell, false)
    };
    assert!(is_shut(&mut game, gate), "without its wheel");
    game.work_in_there(Works::Wheel, Vec2::new(0.9, 0.0), 0.1);
    game.work_in_there(gate, outside, 3.0);
    assert!(!is_shut(&mut game, gate));
    game.work_in_there(Works::Door(Door::Engine), outside, 0.1);
    assert!(game.can_walk(door, engine + Vec2::new(0.0, 1.6)));

    let hall = Works::Door(Door::Hall);
    game.work_in_there(hall, Vec2::new(-1.2, 0.0), 0.1);
    assert!(is_shut(&mut game, hall), "without power");
    let coal = game.run().coal;
    game.run().me.bag = vec![Loot::Coal; 5];
    game.work_in_there(Works::Engine, Vec2::new(0.0, 1.5), 3.0);
    assert_eq!(
        game.run().me.bag,
        [Loot::Coal],
        "four pieces out of the bag"
    );
    assert_eq!(game.run().coal, coal);
    game.work_in_there(Works::Door(Door::Corridor), Vec2::new(-1.2, 0.0), 0.1);
    game.work_in_there(hall, Vec2::new(-1.2, 0.0), 0.1);
    assert!(!is_shut(&mut game, hall));

    game.run().tries.is_unhurt = false;
    assert_eq!(game.awake(), 0, "they do not mind anybody");
    game.work_in_there(Works::Core, Vec2::new(-1.6, 0.5), 3.0);
    assert!(game.run().carries_the_core());
    assert!(game.run().me.dose > 8.0, "it burns: {}", game.run().me.dose);
    let world = game.0.world_mut();
    let mut strangers = world.query::<&Stranger>();
    assert_eq!(
        strangers
            .iter(world)
            .filter(|it| it.breed == Breed::Custodian && it.is_facility_guardian())
            .count(),
        1,
        "the reactor wakes its guardian",
    );
    let whole = game.run().whole_warmth();
    assert!(game.run().max_warmth() < whole);
    game.run().tries.is_unhurt = true;
    game.wait(3.0);
    assert!(game.awake() > 0, "and they wake");
    // The way home on foot, with a door shut behind.
    let beside = game.part(hall) + Vec2::new(-1.2, 0.0);
    game.put(beside, 0.0, false);
    game.frame();
    game.click(beside + Vec2::new(1.2, 0.0));
    assert!(is_shut(&mut game, hall));
    game.wait(5.0);
    assert!(is_shut(&mut game, hall), "it holds for a while");
    game.wait_until(20.0, |game| !is_shut(game, hall));

    // Aboard it goes into the hands like furniture, and warms a car that is won and cold.
    game.clear_the_deck();
    game.win_cars(2);
    game.put(Vec2::new(2.6, 7.4), FLOOR, true);
    game.frame();
    assert_eq!(game.run().unpacked, [Kind::Core]);
    let mut run = game.run();
    run.heating[1] = false;
    run.ice[1] = 0.5;
    run.fire = Fire::dead();
    assert!(!run.is_heated(1));
    game.put(Vec2::new(2.0, 13.5), FLOOR, true);
    game.click(Vec2::new(2.5, 15.5));
    assert_eq!(game.thing(Kind::Core).car(), 1);
    game.wait_until(20.0, |game| game.run().is_heated(1));
    assert!(!game.run().is_burning(), "and no coal");
}

/// Whoever does not see them must have enough coal.
#[test]
fn the_stores_show_only_while_they_matter() {
    use crate::hud::{Panel, moment::Moment, show_panels};

    let mut game = Game::later_on();
    game.0
        .init_resource::<Gaze>()
        .init_resource::<Moment>()
        .init_resource::<crate::route_table::ShownTable>()
        .add_systems(Update, show_panels.after(crate::steps::run_steps));
    let stores = game
        .0
        .world_mut()
        .spawn((Panel::Stores, Node::default()))
        .id();
    let shows = |game: &mut Game| {
        game.wait(0.1);
        game.0.world().get::<Node>(stores).unwrap().display != Display::None
    };
    let stove = game.run().stove().tile;
    game.put(Vec2::new(2.0, 6.5), FLOOR, true);
    game.aim(Vec2::new(2.0, 8.0));
    game.run().coal = 50;
    assert!(shows(&mut game), "they have changed");
    game.wait(7.0);
    assert!(!shows(&mut game), "there is enough, and nothing happens");

    game.put(stove + Vec2::Y, FLOOR, true);
    game.aim(stove);
    assert!(shows(&mut game), "the stove takes coal");
    game.put(Vec2::new(2.0, 6.5), FLOOR, true);
    game.aim(Vec2::new(2.0, 8.0));
    assert!(!shows(&mut game));

    let mut run = game.run();
    (run.coal, run.fire.fuel) = (1, 10.0);
    game.wait(7.0);
    assert!(shows(&mut game), "too little for another ride");
}
