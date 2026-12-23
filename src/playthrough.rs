//! Plays the game without a window. Keys go down and up like they do for a person, and the clock
//! runs in steps of one frame.

use std::{collections::VecDeque, time::Duration};

use bevy::{
    ecs::schedule::SingleThreadedExecutor,
    platform::collections::{HashMap, HashSet},
    prelude::*,
    time::TimeUpdateStrategy,
};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::{
    Playing,
    art::Art,
    blood::Blood,
    cold::{Air, Exposure, STORM_AFTER, Warms},
    controls::Input,
    effects::Say,
    furnish::refusal,
    gear::{BurningCan, Gear},
    ground::Ground,
    haunt::{Disguise, Haunt, Intruder, Stolen},
    hud::{PromptPart, offer_prompts},
    interact::{Action, Prompt, Target, prompts},
    iso::Pos,
    journey::Motion,
    link::{Link, News, Note},
    menu::{Menu, MenuKind, Menus},
    mouse::Mouse,
    own::Own,
    party::{Party, add_up},
    player::{Player, Stance},
    room::Item,
    run::{Destination, Ending, Journey, LEG_SECONDS, Loot, Run, Screen},
    sledge::Sledge,
    steps::Step,
    stops::{AtStop, Container, Stop},
    strangers::{Stranger, new_stranger, spawn_stranger},
    train::{DOOR_Y, Kind, Place, TRAIN_WIDTH},
    view::{Focus, Mood},
};

const FRAME: f32 = 1.0 / 60.0;
const AMBER: usize = 0;
const TEAL: usize = 1;
/// Somebody and a key on their own keyboard.
type Key = (usize, KeyCode);

const fn keys(key: KeyCode) -> [Key; 2] {
    [(AMBER, key), (TEAL, key)]
}

const USE: [Key; 2] = keys(KeyCode::KeyE);
const HIT: [Key; 2] = keys(KeyCode::Space);
const DROP: [Key; 2] = keys(KeyCode::KeyQ);
const FLARE: [Key; 2] = keys(KeyCode::KeyF);
const FIRE_CAN: [Key; 2] = keys(KeyCode::KeyR);
const BUILD: [Key; 2] = keys(KeyCode::KeyB);
/// What somebody can hold in an empty train.
const WARM: f32 = 80.0;

#[derive(Resource, Default)]
struct Heard(Vec<(Option<usize>, String)>);

/// The game as it runs on Amber's computer. Teal is at the other end of a wire.
struct Game {
    app: App,
    teal: Option<Wire>,
}

struct Wire {
    keyboard: ButtonInput<KeyCode>,
    tell: UnboundedSender<News>,
    _notes: UnboundedReceiver<Note>,
}

/// Stands for what the engine does with new pictures.
#[derive(Component)]
struct Drawn;

/// At the end of each frame the engine gives new pictures some more components. That changes the order
/// in which a query gives the entities, and it depends on how many steps a frame has.
fn draw(mut commands: Commands, pictures: Query<Entity, Added<Sprite>>) {
    for picture in &pictures {
        commands.entity(picture).insert(Drawn);
    }
}

/// Without a window.
fn computer(frame: Duration) -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        bevy::state::app::StatesPlugin,
        TransformPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
    .init_resource::<ButtonInput<KeyCode>>()
    .init_resource::<Heard>()
    .insert_resource(Art::blank())
    .add_plugins(crate::rules)
    .add_systems(PostUpdate, draw)
    .add_systems(
        PostUpdate,
        |mut said: MessageReader<Say>, mut heard: ResMut<Heard>| {
            for Say { line, to, .. } in said.read() {
                heard.0.push((*to, line.clone()));
            }
        },
    );
    // The world of a test is so small that handing it to other threads costs more than it saves.
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
    app
}

impl Game {
    /// Begins at the title with the given key.
    fn begin(players: usize, key: KeyCode) -> Self {
        let mut game = Self {
            app: computer(Duration::from_secs_f32(FRAME)),
            teal: None,
        };
        game.wait(0.1);
        if players > 1 {
            let (link, notes, tell) = Link::loose();
            let start = Note::Start { seed: 5, delay: 0 };
            tell.send(News::Note(start)).unwrap();
            let mut party = game.app.world_mut().resource_mut::<Party>();
            party.call(AMBER, link);
            game.teal = Some(Wire {
                keyboard: default(),
                tell,
                _notes: notes,
            });
            game.wait(0.6);
        }
        game.tap((AMBER, key));
        game.wait(0.1);
        let first = match (players, key) {
            (1, KeyCode::KeyE) => Screen::Opening,
            _ => Screen::Playing,
        };
        assert_eq!(*game.res::<State<Screen>>().get(), first);
        assert_eq!(game.run().crew.len(), players);
        game
    }

    /// Without watching the opening.
    fn alone() -> Self {
        let mut game = Self::begin(1, KeyCode::KeyE);
        game.wait(1.0);
        game.tap((AMBER, KeyCode::Escape));
        assert_eq!(*game.res::<State<Screen>>().get(), Screen::Playing);
        assert!(!game.menu(AMBER).is_open());
        game
    }

    /// Amber has the flares and Teal the fire cans.
    fn together() -> Self {
        let mut game = Self::begin(2, KeyCode::KeyE);
        game.run().crew[AMBER].gear = [5, 0];
        game.run().crew[TEAL].gear = [1, 2];
        game
    }

    /// Puts something into the train, and returns its number and where it stands.
    fn settle(&mut self, kind: Kind, x: i32, y: i32, owner: usize) -> (u32, Vec2) {
        let thing = self.run().settle(kind, Place::new(x, y), owner);
        self.wait(0.05);
        (thing.id, thing.tile())
    }

    fn copies(&mut self) -> Vec<Vec2> {
        let world = self.app.world_mut();
        let mut items = world.query::<(&Item, &Pos)>();
        items
            .iter(world)
            .filter(|(item, _)| item.fake)
            .map(|(_, pos)| pos.tile)
            .collect()
    }

    fn menu(&self, who: usize) -> &Menu {
        &self.res::<Menus>().0[who]
    }

    /// Two players at a stop, still aboard, with nobody else around.
    fn together_at(stop: Stop) -> Self {
        let mut game = Self::together();
        game.arrive(stop);
        game
    }

    fn arrive(&mut self, stop: Stop) {
        self.run().depart(Destination::Stop(stop));
        self.wait(45.0);
        assert_eq!(self.run().journey, Journey::Docked(stop));
    }

    fn res<R: Resource>(&self) -> &R {
        self.app.world().resource::<R>()
    }

    fn run(&mut self) -> Mut<'_, Run> {
        self.app.world_mut().resource_mut::<Run>()
    }

    fn keyboard(&mut self, who: usize) -> &mut ButtonInput<KeyCode> {
        match &mut self.teal {
            Some(teal) if who == TEAL => &mut teal.keyboard,
            _ => self
                .app
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .into_inner(),
        }
    }

    fn frame(&mut self) {
        if let Some(teal) = &mut self.teal {
            let input = Input::of(&teal.keyboard);
            let keys = Note::Keys { input, in_store: 0 };
            teal.tell.send(News::Note(keys)).unwrap();
        }
        self.app.update();
        for who in [AMBER, TEAL] {
            self.keyboard(who).clear();
        }
    }

    fn wait(&mut self, seconds: f32) {
        for _ in 0..(seconds / FRAME).ceil() as usize {
            self.frame();
        }
    }

    fn press(&mut self, (who, key): Key) {
        self.keyboard(who).press(key);
    }

    fn release(&mut self, (who, key): Key) {
        self.keyboard(who).release(key);
    }

    fn tap(&mut self, key: Key) {
        self.press(key);
        self.frame();
        self.release(key);
        self.frame();
    }

    fn hold(&mut self, key: Key, seconds: f32) {
        self.press(key);
        self.wait(seconds);
        self.release(key);
        self.frame();
    }

    fn player<T>(&mut self, who: usize, get: impl Fn(&Player, &Pos, &Target) -> T) -> T {
        let world = self.app.world_mut();
        let mut players = world.query::<(&Player, &Pos, &Target)>();
        let (player, pos, target) = players
            .iter(world)
            .find(|(player, ..)| player.who == who)
            .expect("the player is there");
        get(player, pos, target)
    }

    fn aboard(&mut self, who: usize) -> bool {
        self.player(who, |player, _, _| player.aboard)
    }

    fn stance(&mut self, who: usize) -> Stance {
        self.player(who, |player, _, _| player.stance)
    }

    fn place(&mut self, who: usize) -> Vec2 {
        self.player(who, |_, pos, _| pos.tile)
    }

    fn put(&mut self, who: usize, tile: Vec2, facing: Vec2) {
        let world = self.app.world_mut();
        let mut players = world.query::<(&mut Player, &mut Pos)>();
        for (mut player, mut pos) in players.iter_mut(world) {
            if player.who == who {
                pos.tile = tile;
                player.facing = facing;
            }
        }
    }

    /// Walks up to the first thing with this action and stands in front of it.
    fn go_to(&mut self, who: usize, action: Action) -> Entity {
        let world = self.app.world_mut();
        let mut things = world.query::<(Entity, &Pos, &Action)>();
        let (entity, tile) = things
            .iter(world)
            .find(|(.., other)| **other == action)
            .map(|(entity, pos, _)| (entity, pos.tile))
            .expect("there is such a thing");
        self.stand_before(who, tile);
        entity
    }

    fn stand_before(&mut self, who: usize, tile: Vec2) {
        let aboard = self.aboard(who);
        let away = if aboard {
            // The middle of the train.
            (Vec2::new(2.0, tile.y) - tile).normalize_or(Vec2::Y) * 0.8
        } else {
            Vec2::X * 0.8
        };
        self.put(who, tile + away, -away);
        self.frame();
    }

    fn step_out(&mut self, who: usize) {
        self.go_to(who, Action::StepOut);
        self.tap(USE[who]);
        assert!(!self.aboard(who));
    }

    fn board(&mut self, who: usize) {
        self.put(who, Vec2::new(4.8, DOOR_Y), Vec2::NEG_X);
        self.frame();
        self.tap(USE[who]);
        assert!(self.aboard(who));
    }

    fn add_stranger(&mut self, tile: Vec2, stranger: Stranger) {
        let world = self.app.world_mut();
        world.resource_scope(|world, art: Mut<Art>| {
            let mut commands = world.commands();
            spawn_stranger(&mut commands, &art, tile, stranger);
        });
        world.flush();
    }

    fn strangers(&mut self) -> Vec<Option<usize>> {
        let world = self.app.world_mut();
        let mut strangers = world.query::<&Stranger>();
        strangers
            .iter(world)
            .map(|stranger| stranger.coat)
            .collect()
    }

    /// One step away from the first of them and turned towards it.
    fn face_the_stranger(&mut self, who: usize) {
        let world = self.app.world_mut();
        let mut strangers = world.query_filtered::<&Pos, With<Stranger>>();
        let at = strangers.iter(world).next().expect("a stranger").tile;
        let away = (self.place(who) - at).normalize_or(Vec2::NEG_Y);
        self.put(who, at + away, -away);
    }

    fn is_held(&mut self, who: usize) -> bool {
        self.player(who, |player, _, _| player.held)
    }

    /// Puts the only sledge in front of a player, who takes a rope.
    fn take_a_rope(&mut self, who: usize) {
        let start = self.place(who) + Vec2::X;
        let world = self.app.world_mut();
        let mut sledges = world.query_filtered::<&mut Pos, With<Sledge>>();
        sledges.single_mut(world).expect("one sledge").tile = start;
        self.put(who, start - Vec2::X, Vec2::X);
        self.frame();
        self.tap(USE[who]);
        assert!(self.player(who, |player, _, _| player.rope.is_some()));
    }

    fn send_strangers_away(&mut self) {
        let world = self.app.world_mut();
        let mut strangers = world.query_filtered::<Entity, With<Stranger>>();
        for entity in strangers.iter(world).collect::<Vec<_>>() {
            world.despawn(entity);
        }
    }

    fn heard(&self, to: Option<usize>, part: &str) -> bool {
        let heard = &self.res::<Heard>().0;
        heard
            .iter()
            .any(|(who, line)| *who == to && line.contains(part))
    }

    /// The keys on Amber's screen that do more than explain why not.
    fn offers(&self) -> Vec<Prompt> {
        let own = self.res::<Own>();
        let mut offers = prompts(&own.target, self.res::<Run>(), &own.player, own.mate);
        offers.retain(|offer| !offer.is_refused);
        offers
    }

    fn lying_around(&mut self, action: Action) -> usize {
        let world = self.app.world_mut();
        let mut things = world.query::<&Action>();
        things.iter(world).filter(|other| **other == action).count()
    }
}

#[test]
fn a_trip_alone_goes_as_before() {
    let mut game = Game::alone();
    assert_eq!(game.run().crew.len(), 1);
    game.go_to(AMBER, Action::RouteTable);
    game.tap((AMBER, KeyCode::KeyE));
    assert!(game.menu(AMBER).is_open());
    game.tap((AMBER, KeyCode::Digit1));
    assert_eq!(game.run().coal, 3);
    game.wait(43.0);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Halt));

    game.step_out(AMBER);
    game.run().crew[0].bag = vec![Loot::Coal, Loot::Scrap];
    game.wait(2.0);
    assert!(game.run().crew[0].warmth < WARM - 1.0);
    game.board(AMBER);
    assert_eq!(game.run().journey, Journey::Rolling);
    assert_eq!((game.run().coal, game.run().scrap), (5, 2));
    assert_eq!(game.run().trips, 1);
    assert!(game.run().crew[0].bag.is_empty());
}

/// Somebody who walks past everything and presses a key the moment it shows, at the edge of their reach
/// as well.
#[test]
fn a_key_does_what_its_prompt_says() {
    let walking = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    let mut used: HashMap<String, usize> = HashMap::default();
    for seed in 0..4 {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut game = Game::alone();
        game.run().trips = 1;
        game.run().has_bar = true;
        game.settle(Kind::Stool, 2, 4, AMBER);
        game.settle(Kind::Bunk, 0, 3, AMBER);
        game.settle(Kind::Cactus, 0, 6, AMBER);
        game.arrive(Stop::ALL[seed as usize % 3]);
        game.send_strangers_away();
        if seed > 0 {
            game.step_out(AMBER);
        }
        for round in 0..150 {
            game.run().crew[AMBER].warmth = 100.0;
            game.run().crew[AMBER].bag.clear();
            let aboard = game.aboard(AMBER);
            let world = game.app.world_mut();
            let mut things = world.query::<(&Action, &Pos)>();
            let near: Vec<Vec2> = things
                .iter(world)
                .filter(|(_, at)| (at.tile.x < TRAIN_WIDTH) == aboard)
                .map(|(_, at)| at.tile)
                .collect();
            let around = |rng: &mut fastrand::Rng| Vec2::from_angle(rng.f32() * 6.3);
            let to = near[rng.usize(0..near.len())] + around(&mut rng) * (0.8 + rng.f32());
            if (to.x < TRAIN_WIDTH) != aboard {
                continue;
            }
            game.put(AMBER, to, around(&mut rng));
            let way = (AMBER, walking[rng.usize(0..4)]);
            game.press(way);
            for _ in 0..rng.usize(1..20) {
                game.frame();
            }
            let offers = game.offers();
            if offers.is_empty() {
                game.release(way);
                continue;
            }
            let offer = &offers[rng.usize(0..offers.len())];
            let (thing, action) = game.player(AMBER, |_, _, target| (target.entity, target.action));
            let (Some(thing), Some(action)) = (thing, action) else {
                assert_eq!(offer.label, "Build");
                game.release(way);
                game.tap(BUILD[AMBER]);
                assert_eq!(game.menu(AMBER).kind, Some(MenuKind::Build));
                game.tap((AMBER, KeyCode::Escape));
                continue;
            };
            let heard = game.res::<Heard>().0.len();
            let key = (AMBER, offer.button.key());
            game.press(key);
            game.frame();
            // Walking on lets go of what a key only starts.
            let takes_time = offer.is_held || action == Action::Search;
            let has_begun = game.player(AMBER, |_, _, target| {
                target.held > 0.0 || takes_time && target.entity != Some(thing)
            });
            game.release(key);
            game.release(way);
            game.frame();
            let lifts = game.player(AMBER, |player, _, _| player.placing.is_some());
            let has_happened = has_begun
                || lifts
                || game.res::<Heard>().0.len() > heard
                || game.menu(AMBER).is_open()
                || game.aboard(AMBER) != aboard
                || game.app.world().get::<Action>(thing).is_none();
            assert!(has_happened, "seed {seed}, round {round}: {}", offer.label);
            *used.entry(format!("{action:?}")).or_default() += 1;
            if game.menu(AMBER).is_open() {
                game.tap((AMBER, KeyCode::Escape));
            }
            if lifts {
                game.tap(DROP[AMBER]);
            }
            if game.aboard(AMBER) != aboard {
                break;
            }
            game.wait(0.2);
        }
    }
    for action in ["Search", "Smash", "Belonging", "Stove"] {
        assert!(used.contains_key(action), "nobody tried {action}");
    }
}

#[test]
fn a_thing_out_of_reach_offers_no_key() {
    let mut game = Game::alone();
    game.app.add_systems(PostUpdate, offer_prompts);
    let prompt = (PromptPart::Whole(0), Node::default());
    let prompt = game.app.world_mut().spawn(prompt).id();
    let is_shown = |game: &Game| {
        let node = game.app.world().get::<Node>(prompt).unwrap();
        node.display != Display::None
    };
    // Something hunts aboard, so nobody can build either.
    game.add_stranger(Vec2::new(2.0, 8.5), new_stranger(true));
    let stove = game.go_to(AMBER, Action::Stove);
    assert!(is_shown(&game));
    let mut mouse = game.app.world_mut().resource_mut::<Mouse>();
    (mouse.pick, mouse.far) = (Some(stove), Some(stove));
    game.put(AMBER, Vec2::new(2.0, 8.0), Vec2::Y);
    game.frame();
    assert!(!is_shown(&game));
}

#[test]
fn someone_who_is_held_gets_no_prompt() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.go_to(AMBER, Action::Search);
    assert!(!game.offers().is_empty());
    let at = game.place(AMBER);
    game.add_stranger(at + Vec2::X, new_stranger(false));
    game.wait(0.9);
    assert!(game.is_held(AMBER));
    assert!(game.offers().is_empty());
}

#[test]
fn the_picture_starts_at_the_player() {
    for players in [1, 2] {
        let mut game = Game::begin(players, KeyCode::Digit2);
        let at = game.place(AMBER);
        let away = game.res::<Focus>().0.distance(at);
        assert!(away < 0.1, "{away} tiles away with {players}");
    }
}

#[test]
fn the_opening_ends_at_the_frozen_door_watched_or_skipped() {
    let mut watched = Game::begin(1, KeyCode::KeyE);
    watched.wait(28.0);
    assert_eq!(
        *watched.res::<State<Screen>>().get(),
        Screen::Opening,
        "it is over too early"
    );
    watched.wait(2.0);
    let mut skipped = Game::alone();
    for game in [&mut watched, &mut skipped] {
        assert_eq!(*game.res::<State<Screen>>().get(), Screen::Playing);
        assert!(game.heard(None, "I'd like to see it"));
        let at = game.place(AMBER);
        assert!(at.distance(Vec2::new(2.4, 7.47)) < 0.01, "{at}");
        game.hold((AMBER, KeyCode::KeyW), 0.3);
        assert_ne!(game.place(AMBER), at);
    }

    // It plays once. The second run begins at once.
    skipped.tap((AMBER, KeyCode::Escape));
    skipped.tap((AMBER, KeyCode::Digit2));
    skipped.wait(0.1);
    skipped.tap((AMBER, KeyCode::KeyE));
    skipped.wait(0.1);
    assert_eq!(*skipped.res::<State<Screen>>().get(), Screen::Playing);
}

#[test]
fn a_passenger_comes_along_with_someone_alone() {
    let mut game = Game::alone();
    for stop in [Stop::Post, Stop::Halt] {
        game.arrive(stop);
        game.step_out(AMBER);
        if stop == Stop::Post {
            assert_eq!(game.lying_around(Action::Guest), 0);
            game.board(AMBER);
        }
    }
    game.go_to(AMBER, Action::Guest);
    game.tap(USE[AMBER]);
    assert!(game.heard(None, "I'm Hanne Voss"));
    game.hold(USE[AMBER], 1.0);
    assert!(game.heard(None, "I don't need much room"));
    game.board(AMBER);
    game.wait(0.1);
    assert!(game.run().guest.is_aboard());

    // At the next stop she stands beside the door, and the key still belongs to the door.
    game.arrive(Stop::Halt);
    let mut target_at = |tile: (f32, f32)| {
        game.put(AMBER, tile.into(), Vec2::Y);
        game.frame();
        game.player(AMBER, |_, _, target| target.action)
    };
    assert_eq!(target_at((3.4, 6.9)), Some(Action::StepOut));
    assert_ne!(target_at((2.7, 6.6)), Some(Action::Guest));
}

#[test]
fn nobody_waits_for_a_ride_with_two() {
    let mut game = Game::together_at(Stop::Post);
    game.run().trips = 1;
    for who in [AMBER, TEAL] {
        game.step_out(who);
    }
    for who in [AMBER, TEAL] {
        game.board(who);
    }
    game.arrive(Stop::Halt);
    assert_eq!(game.lying_around(Action::Guest), 0);
}

#[test]
fn alone_the_cold_ends_the_run() {
    let mut game = Game::alone();
    game.arrive(Stop::Post);
    game.step_out(AMBER);
    game.run().crew[0].warmth = 0.5;
    game.wait(2.0);
    assert_eq!(game.run().ending, Some(Ending::Frozen));
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Over);
}

#[test]
fn a_grab_leaves_a_wound_that_only_fire_closes() {
    let mut game = Game::alone();
    game.arrive(Stop::Post);
    game.step_out(AMBER);
    let at = game.place(AMBER);
    game.add_stranger(at + Vec2::X, new_stranger(false));
    game.wait(1.0);
    let warmth = game.run().crew[0].warmth;
    assert!((56.0..61.0).contains(&warmth), "{warmth}");
    assert!(game.run().crew[0].is_wounded);
    game.send_strangers_away();
    game.wait(1.0);
    let world = game.app.world_mut();
    assert!(world.query::<&Blood>().iter(world).count() > 0);

    game.board(AMBER);
    let before = game.run().crew[0].warmth;
    game.wait(2.0);
    assert!(game.run().crew[0].warmth < before, "it does not get warm");
    game.go_to(AMBER, Action::Stove);
    game.hold(USE[AMBER], 1.2);
    assert!(!game.run().crew[0].is_wounded);
    game.wait(6.0);
    assert_eq!(game.run().crew[0].warmth, WARM);
}

/// Hitting without looking does not help. Waiting for the moment it draws back does.
#[test]
fn only_a_well_timed_blow_throws_a_stranger_off() {
    let wounds = |waits: bool| {
        let mut game = Game::alone();
        game.arrive(Stop::Post);
        game.step_out(AMBER);
        game.put(AMBER, Vec2::new(8.0, 7.5), Vec2::X);
        game.add_stranger(Vec2::new(9.0, 7.5), new_stranger(false));
        let (mut grabbed, mut seconds) = (0, 0.0);
        while !game.strangers().is_empty() && seconds < 30.0 {
            game.face_the_stranger(AMBER);
            let world = game.app.world_mut();
            let mut strangers = world.query::<&Stranger>();
            let draws_back = strangers.iter(world).any(Stranger::is_open_to_a_blow);
            if draws_back || !waits {
                game.tap(HIT[AMBER]);
            } else {
                game.frame();
            }
            grabbed += usize::from(game.run().crew[0].is_wounded);
            game.run().crew[0].is_wounded = false;
            game.run().crew[0].warmth = WARM;
            seconds += FRAME;
        }
        (grabbed, seconds)
    };
    let (blind, with_care) = (wounds(false), wounds(true));
    assert_eq!(with_care.0, 0, "{with_care:?}");
    assert!(blind.0 > 0, "{blind:?}");
    assert!(with_care.1 < 20.0, "{with_care:?}");
}

#[test]
fn blood_leads_them_to_whoever_bleeds() {
    let distance = |bleeds: bool| {
        let mut game = Game::alone();
        game.arrive(Stop::Post);
        game.step_out(AMBER);
        game.send_strangers_away();
        game.run().crew[0].is_wounded = bleeds;
        for step in 0..12 {
            game.put(AMBER, Vec2::new(6.0 + step as f32, 10.5), Vec2::X);
            game.wait(0.6);
        }
        game.add_stranger(Vec2::new(6.0, 10.5), new_stranger(false));
        game.wait(5.0);
        let at = game.place(AMBER);
        let world = game.app.world_mut();
        let mut strangers = world.query_filtered::<&Pos, With<Stranger>>();
        strangers.single(world).unwrap().tile.distance(at)
    };
    let (bleeding, whole) = (distance(true), distance(false));
    assert!(bleeding < whole, "{bleeding} bleeding, {whole} not");
}

#[test]
fn somebody_builds_a_bunk_and_moves_it() {
    let mut game = Game::alone();
    (game.run().wood, game.run().scrap) = (5, 0);
    game.put(AMBER, Vec2::new(2.0, 5.0), Vec2::NEG_X);
    game.frame();
    game.tap(BUILD[AMBER]);
    assert_eq!(game.menu(AMBER).kind, Some(MenuKind::Build));
    game.tap((AMBER, KeyCode::Digit2));
    assert!(game.player(AMBER, |player, _, _| player.placing.is_some()));
    assert_eq!(game.run().wood, 5, "nothing is paid yet");
    game.tap(USE[AMBER]);
    assert_eq!(game.run().wood, 1);
    let bunk = *game.run().belongings.last().unwrap();
    assert_eq!(bunk.kind, Kind::Bunk);
    assert_eq!(game.run().max_warmth(AMBER), WARM + 5.0);

    // Up again, turned, and down somewhere else.
    game.go_to(AMBER, Action::Bunk);
    game.tap(BUILD[AMBER]);
    assert_eq!(game.lying_around(Action::Bunk), 0);
    game.put(AMBER, Vec2::new(2.5, 7.4), Vec2::NEG_Y);
    game.tap((AMBER, KeyCode::KeyR));
    game.tap(USE[AMBER]);
    let moved = *game.run().belongings.last().unwrap();
    assert!(
        moved.place.turned && moved.place.cell != bunk.place.cell,
        "{moved:?}"
    );
    assert_eq!((moved.id, game.run().wood), (bunk.id, 1));
    assert_eq!(game.lying_around(Action::Bunk), 1);
}

#[test]
fn whoever_falls_with_a_stove_in_their_hands_puts_it_back() {
    let mut game = Game::together();
    game.go_to(TEAL, Action::Stove);
    game.tap(BUILD[TEAL]);
    assert!(!game.run().is_heated(0));
    game.run().crew[TEAL].warmth = 0.5;
    game.wait(1.0);
    assert!(game.run().is_heated(0));
}

#[test]
fn the_build_page_survives_that_the_other_one_uses_a_find() {
    let mut game = Game::together();
    game.run().unpacked = vec![Kind::Cactus];
    game.run().wood = 4;
    for who in [AMBER, TEAL] {
        game.put(who, Vec2::new(2.0, 4.5 + who as f32), Vec2::NEG_X);
    }
    game.frame();
    game.tap(BUILD[AMBER]);
    game.tap((AMBER, KeyCode::KeyW));
    game.run().unpacked.clear();
    game.tap(USE[AMBER]);
    assert!(game.player(AMBER, |player, _, _| player.placing.is_some()));
    game.tap(DROP[AMBER]);
    game.tap(BUILD[AMBER]);
    game.tap(BUILD[AMBER]);
    assert_eq!(game.menu(AMBER).kind, None);
}

#[test]
fn nobody_builds_a_stove_that_the_train_cannot_feed() {
    let mut run = Run::new(1, 1);
    (run.cars_open, run.scrap) = (2, 6);
    let place = Place::new(0, 10);
    assert_eq!(refusal(&run, Kind::Stove, place, None, &[]), None);
    run.coal = run.least_coal();
    assert!(refusal(&run, Kind::Stove, place, None, &[]).is_some());
}

#[test]
fn furniture_leaves_the_next_door_free() {
    let mut run = Run::new(1, 1);
    let across = Place {
        turned: true,
        ..Place::new(1, 8)
    };
    assert!(refusal(&run, Kind::Bunk, across, None, &[]).is_some());

    // A picture over a whole row of furniture is still in reach.
    run.settle(Kind::Bunk, Place::new(0, 3), 0);
    run.settle(Kind::Stool, Place::new(0, 5), 0);
    let above = Place::on_the_wall_near(4.5);
    assert_eq!(refusal(&run, Kind::Lake, above, None, &[]), None);
    run.settle(Kind::Lake, above, 0);
    assert_eq!(
        refusal(&run, Kind::Stool, Place::new(0, 6), None, &[]),
        None
    );
}

#[test]
fn without_coal_the_train_waits_until_the_storm() {
    let mut game = Game::alone();
    game.arrive(Stop::Post);
    game.run().coal = 0;
    game.step_out(AMBER);
    game.board(AMBER);
    game.wait(1.0);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Post));
    game.step_out(AMBER);
    game.run().crew[0].bag.push(Loot::Coal);
    game.board(AMBER);
    game.wait(0.1);
    assert_eq!(game.run().journey, Journey::Rolling);

    game.arrive(Stop::Halt);
    game.run().coal = 0;
    game.step_out(AMBER);
    game.board(AMBER);
    game.wait(STORM_AFTER);
    assert_eq!(game.run().ending, Some(Ending::OutOfCoal));
}

#[test]
fn a_car_without_a_stove_is_too_cold_to_stay() {
    let mut game = Game::alone();
    game.run().cars_open = 2;
    game.wait(0.1);
    let in_the_next_car = Vec2::new(2.0, 14.0);
    game.put(AMBER, in_the_next_car, Vec2::Y);
    game.wait(5.0);
    assert!(game.run().crew[0].warmth < WARM - 5.0);
    game.settle(Kind::Stove, 0, 10, AMBER);
    game.wait(3.0);
    let run = game.run();
    assert_eq!(run.crew[0].warmth, run.max_warmth(0));
}

#[test]
fn a_find_comes_home_and_goes_on_the_wall() {
    let mut game = Game::alone();
    game.arrive(Stop::Post);
    game.step_out(AMBER);
    game.run().crew[0].bag = vec![Loot::Find(Kind::Lake)];
    game.board(AMBER);
    assert_eq!(game.run().unpacked, [Kind::Lake]);
    game.put(AMBER, Vec2::new(1.5, 4.5), Vec2::NEG_X);
    game.frame();
    game.tap(BUILD[AMBER]);
    // The finds come first.
    game.tap((AMBER, KeyCode::Digit1));
    game.tap(USE[AMBER]);
    assert!(game.run().unpacked.is_empty());
    assert_eq!(game.run().belongings.last().unwrap().kind, Kind::Lake);
    assert!(game.heard(Some(AMBER), "A summer lake. One boat"));
}

/// Every way to be rid of what is aboard, played with the keys.
#[test]
fn everything_aboard_can_be_stopped() {
    let haunted = |haunt: Haunt| {
        let mut game = Game::alone();
        game.run().trips = 2;
        game.settle(Kind::Cactus, 3, 5, AMBER);
        game.run().intruder = Some(Intruder::Posing {
            haunt,
            tunnels: 0,
            stolen: Stolen { coal: 2, wood: 0 },
        });
        game.wait(0.1);
        game
    };

    let mut game = haunted(Haunt::Fire { stove: 0 });
    let coal = game.run().coal;
    game.run().depart(Destination::Stop(Stop::Halt));
    game.wait(16.0);
    assert!(game.run().coal < coal - 1, "it eats on the way");
    game.go_to(AMBER, Action::Stove);
    game.hold(USE[AMBER], 1.2);
    assert_eq!(game.run().intruder, None);

    let mut game = haunted(Haunt::Cold { thing: 1 });
    game.put(AMBER, Vec2::new(2.2, 5.5), Vec2::X);
    game.wait(2.0);
    assert!(game.run().crew[0].warmth < WARM);
    game.tap(BUILD[AMBER]);
    game.put(AMBER, Vec2::new(2.0, 2.5), Vec2::NEG_X);
    game.tap(USE[AMBER]);
    assert_eq!(game.run().intruder, None);
    assert!(game.heard(None, "The ice runs off it"));

    let cell = IVec2::new(0, 5);
    let mut game = haunted(Haunt::Wall { cell });
    game.stand_before(AMBER, cell.as_vec2() + 0.5);
    game.hold(HIT[AMBER], 1.0);
    assert!(matches!(game.run().intruder, Some(Intruder::Loose { .. })));
    assert_eq!(game.strangers().len(), 1);

    let place = Place::new(1, 4);
    let double = Disguise::Double(place);
    let mut game = haunted(Haunt::Copy {
        of: 1,
        disguise: double,
    });
    assert_eq!(game.copies(), [place.pos(Kind::Cactus).tile]);
    game.run().crew[0].gear = [1, 0];
    let coal = game.run().coal;
    game.put(AMBER, Vec2::new(1.5, 5.6), Vec2::NEG_Y);
    game.frame();
    game.hold(FLARE[AMBER], 1.0);
    assert_eq!((game.run().intruder, game.run().coal), (None, coal + 3));
    assert!(game.copies().is_empty());
}

#[test]
fn alone_there_is_no_sledge() {
    let mut game = Game::alone();
    for stop in Stop::ALL {
        game.arrive(stop);
        assert_eq!(game.lying_around(Action::Sledge), 0);
        game.run().coal = 20;
        game.step_out(AMBER);
        game.board(AMBER);
    }
}

#[test]
fn each_computer_moves_one_player() {
    let mut game = Game::together();
    let (amber, teal) = (game.place(AMBER), game.place(TEAL));
    game.hold((TEAL, KeyCode::KeyS), 0.3);
    assert_eq!(game.place(AMBER), amber);
    assert_ne!(game.place(TEAL), teal);
    let teal = game.place(TEAL);
    game.hold((AMBER, KeyCode::KeyS), 0.3);
    assert_ne!(game.place(AMBER), amber);
    assert_eq!(game.place(TEAL), teal);
}

#[test]
fn each_has_their_own_page() {
    let mut game = Game::together();
    game.go_to(AMBER, Action::RouteTable);
    game.tap(USE[AMBER]);
    assert!(game.menu(AMBER).is_open() && !game.menu(TEAL).is_open());
    let (amber, teal) = (game.place(AMBER), game.place(TEAL));
    game.hold((AMBER, KeyCode::KeyW), 0.3);
    game.hold((TEAL, KeyCode::KeyS), 0.3);
    assert_eq!(game.place(AMBER), amber);
    assert_ne!(game.place(TEAL), teal);

    // Both can read the route table. When one of them has chosen, it closes for the other one.
    game.go_to(TEAL, Action::RouteTable);
    game.tap(USE[TEAL]);
    assert!(game.menu(AMBER).is_open() && game.menu(TEAL).is_open());
    let coal = game.run().coal;
    for who in [AMBER, TEAL] {
        game.press((who, KeyCode::Digit1));
    }
    game.wait(0.1);
    assert!(matches!(game.run().journey, Journey::Leg { .. }));
    assert_eq!(game.run().coal, coal - 2);
    assert!(!game.menu(AMBER).is_open() && !game.menu(TEAL).is_open());
}

#[test]
fn time_stands_still_when_both_pause() {
    let mut game = Game::together();
    game.run().depart(Destination::Stop(Stop::Post));
    game.wait(0.5);
    game.tap((AMBER, KeyCode::Escape));
    assert_eq!(game.menu(AMBER).kind, Some(MenuKind::Pause));
    let before = game.run().hour;
    game.wait(1.0);
    assert!(game.run().hour > before);
    game.tap((TEAL, KeyCode::Escape));
    let before = game.run().hour;
    game.wait(1.0);
    assert_eq!(game.run().hour, before);
    game.tap((TEAL, KeyCode::Escape));
    game.wait(1.0);
    assert!(game.run().hour > before);
}

#[test]
fn alone_the_pause_is_a_pause() {
    let mut game = Game::alone();
    let pictures = |game: &Game| game.res::<Time<Virtual>>().elapsed();
    game.run().depart(Destination::Stop(Stop::Post));
    game.wait(1.0);
    game.tap((AMBER, KeyCode::Escape));
    game.wait(0.1);
    let before = (game.run().hour, pictures(&game));
    game.wait(1.0);
    assert_eq!((game.run().hour, pictures(&game)), before);
    let (before, _) = before;
    game.tap((AMBER, KeyCode::Digit1));
    game.wait(1.0);
    assert!(game.run().hour > before);
}

#[test]
fn the_train_waits_for_both() {
    let mut game = Game::together_at(Stop::Halt);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.run().crew[AMBER].bag = vec![Loot::Coal];
    let coal = game.run().coal;
    game.board(AMBER);
    assert_eq!(game.run().coal, coal + 2);
    game.wait(3.0);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Halt));
    assert!(game.heard(Some(AMBER), "Waiting for Teal"));

    // The first one can go out again.
    game.step_out(AMBER);
    game.board(TEAL);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Halt));
    game.board(AMBER);
    assert_eq!(game.run().journey, Journey::Rolling);
    assert_eq!(game.run().trips, 1);
}

#[test]
fn going_back_in_does_not_stop_the_storm() {
    let mut game = Game::together_at(Stop::Halt);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.wait(5.0);
    game.board(AMBER);
    game.wait(5.0);
    assert!(game.res::<Motion>().outside_for > 9.0);
}

#[test]
fn the_storm_brings_company() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.app.world_mut().resource_mut::<Motion>().outside_for = 99.0;
    game.wait(2.0);
    assert!(game.heard(None, "The storm is here. Get back"));
    assert_eq!(game.strangers().len(), 1);
}

#[test]
fn two_people_keep_each_other_warm() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(TEAL, Vec2::new(5.5, 8.0), Vec2::X);
    game.wait(4.0);
    let close = WARM - game.run().crew[AMBER].warmth;
    game.put(TEAL, Vec2::new(5.5, 1.0), Vec2::X);
    let before = game.run().crew[AMBER].warmth;
    game.wait(4.0);
    let apart = before - game.run().crew[AMBER].warmth;
    assert!(close < apart * 0.75, "{close} close, {apart} apart");
}

#[test]
fn someone_in_the_snow_can_be_pulled_up() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.run().crew[TEAL].bag = vec![Loot::Coal, Loot::Scrap];
    game.run().crew[TEAL].warmth = 0.01;
    game.wait(0.2);
    assert!(matches!(game.stance(TEAL), Stance::Down { .. }));
    assert!(game.run().crew[TEAL].bag.is_empty());
    assert_eq!(game.lying_around(Action::PickUp), 2);
    assert!(game.heard(Some(AMBER), "Teal is down"));

    let fallen = game.place(TEAL);
    game.put(AMBER, fallen + Vec2::X * 1.2, Vec2::NEG_X);
    game.frame();
    let action = game.player(AMBER, |_, _, target| target.action);
    assert_eq!(action, Some(Action::HelpUp), "over the things lying around");
    let before = game.run().crew[AMBER].warmth;
    game.hold(USE[AMBER], 1.6);
    assert_eq!(game.stance(TEAL), Stance::Up);
    let crew = game.run().crew.clone();
    assert!((25.0..=30.0).contains(&crew[TEAL].warmth));
    assert!(before - crew[AMBER].warmth > 11.0);
    assert_eq!((crew[TEAL].tally.fell, crew[AMBER].tally.helped), (1, 1));
    assert_eq!(game.lying_around(Action::HelpUp), 0);
}

#[test]
fn someone_in_the_snow_can_crawl_home() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.run().crew[TEAL].warmth = 0.01;
    game.put(TEAL, Vec2::new(6.4, DOOR_Y), Vec2::X);
    game.wait(0.2);
    // Up and left on the screen is towards the train.
    game.press((TEAL, KeyCode::KeyW));
    game.press((TEAL, KeyCode::KeyA));
    game.wait(2.0);
    game.release((TEAL, KeyCode::KeyW));
    game.release((TEAL, KeyCode::KeyA));
    game.tap(USE[TEAL]);
    assert!(game.aboard(TEAL));
    game.wait(3.0);
    assert_eq!(game.stance(TEAL), Stance::Up);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Post));
}

#[test]
fn someone_left_behind_is_back_after_the_next_tunnel() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(TEAL, Vec2::new(12.0, 6.0), Vec2::X);
    game.run().crew[TEAL].warmth = 0.01;
    game.wait(1.0);
    game.board(AMBER);
    game.wait(2.0);
    assert_eq!(game.run().journey, Journey::Docked(Stop::Post));
    game.wait(35.0);
    assert_eq!(game.run().journey, Journey::Rolling);
    assert!(game.heard(None, "The train leaves without Teal"));
    assert_eq!(game.stance(TEAL), Stance::Lost);
    game.wait(5.0);
    assert_eq!(game.stance(TEAL), Stance::Lost, "not before the tunnel");
    game.run().coal = 9;
    game.run().depart(Destination::Stop(Stop::Halt));
    game.wait(20.0);
    assert_eq!(game.stance(TEAL), Stance::Up);
    assert!(game.heard(None, "Nobody opened it"));
}

#[test]
fn when_both_are_lost_the_run_is_over() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    for who in [AMBER, TEAL] {
        game.run().crew[who].warmth = 0.01;
    }
    game.wait(1.0);
    assert!(!game.heard(Some(AMBER), "Pull Teal up"));
    assert_eq!(game.run().ending, Some(Ending::Frozen));
}

#[test]
fn a_call_for_help_closes_the_page() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.go_to(TEAL, Action::RouteTable);
    game.tap(USE[TEAL]);
    game.wait(1.0);
    assert!(game.menu(TEAL).is_open());
    game.run().crew[AMBER].warmth = 0.01;
    game.wait(0.2);
    assert!(game.heard(Some(TEAL), "Pull Amber up"));
    assert!(!game.menu(TEAL).is_open());
    // It is one call. Whoever wants to read all the same can.
    game.tap(USE[TEAL]);
    game.wait(0.5);
    assert!(game.menu(TEAL).is_open());
}

#[test]
fn nobody_asks_someone_in_the_snow_for_help() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    let amber = Vec2::new(7.0, 7.5);
    game.put(AMBER, amber, Vec2::X);
    game.put(TEAL, amber + Vec2::new(1.0, 3.5), Vec2::NEG_Y);
    game.run().crew[TEAL].warmth = 0.01;
    game.wait(0.2);
    assert!(game.heard(Some(AMBER), "Pull Teal up"));
    game.add_stranger(amber + Vec2::X, new_stranger(false));
    game.wait(0.9);
    assert!(game.player(AMBER, |player, _, _| player.held));
    assert!(!game.heard(Some(TEAL), "Amber is caught"));
}

#[test]
fn a_partner_can_hit_what_holds_you() {
    let cost = |helped: bool| {
        let mut game = Game::together_at(Stop::Post);
        game.step_out(AMBER);
        game.step_out(TEAL);
        let amber = Vec2::new(7.0, 7.5);
        game.put(AMBER, amber, Vec2::X);
        game.put(TEAL, amber + Vec2::new(1.0, 3.5), Vec2::NEG_Y);
        game.add_stranger(amber + Vec2::X, new_stranger(false));
        game.wait(0.9);
        assert!(game.player(AMBER, |player, _, _| player.held));
        assert!(game.heard(Some(TEAL), "Amber is caught"));
        game.put(TEAL, amber + Vec2::new(1.0, 1.2), Vec2::NEG_Y);
        game.frame();
        if helped {
            game.tap(HIT[TEAL]);
            game.wait(0.1);
            assert!(!game.player(AMBER, |player, _, _| player.held));
        } else {
            game.wait(0.8);
        }
        game.wait(1.6);
        WARM - game.run().crew[AMBER].warmth
    };
    let (helped, left_alone) = (cost(true), cost(false));
    assert!(helped < 12.0, "{helped}");
    assert!((24.0..36.0).contains(&left_alone), "{left_alone}");
}

#[test]
fn hitting_a_friend_only_makes_them_stagger() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(AMBER, Vec2::new(7.0, 7.5), Vec2::X);
    game.put(TEAL, Vec2::new(8.0, 7.5), Vec2::X);
    game.frame();
    let before = game.run().crew[TEAL].warmth;
    game.tap(HIT[AMBER]);
    assert!(game.player(TEAL, |player, _, _| player.dazed) > 0.0);
    assert!(before - game.run().crew[TEAL].warmth < 0.5);
    assert!(game.heard(Some(AMBER), "You hit Teal"));
}

#[test]
fn things_go_from_hand_to_hand() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.run().crew[AMBER].bag = vec![Loot::Scrap, Loot::Coal];
    game.run().crew[TEAL].bag = vec![Loot::Scrap; 3];
    game.tap(DROP[AMBER]);
    assert_eq!(game.run().crew[TEAL].bag.last(), Some(&Loot::Coal));
    // Now that bag is full, so the next one lands in the snow.
    game.tap(DROP[AMBER]);
    assert_eq!(game.run().crew[TEAL].bag.len(), 4);
    assert_eq!(game.lying_around(Action::PickUp), 1);
}

#[test]
fn two_pull_the_sledge_to_the_door() {
    let seconds = |hands: usize| {
        let mut game = Game::together_at(Stop::Post);
        game.step_out(AMBER);
        game.step_out(TEAL);
        let start = Vec2::new(13.5, 6.5);
        let world = game.app.world_mut();
        let mut sledges = world.query_filtered::<&mut Pos, With<Sledge>>();
        sledges.single_mut(world).expect("one sledge").tile = start;
        for (who, use_key) in USE.into_iter().enumerate().take(hands) {
            game.put(who, start + Vec2::new(-1.0, who as f32 * 0.6), Vec2::X);
            game.frame();
            game.tap(use_key);
            assert!(game.player(who, |player, _, _| player.rope.is_some()));
        }
        // Up and left on the screen is towards the train.
        for key in [
            (AMBER, KeyCode::KeyW),
            (AMBER, KeyCode::KeyA),
            (TEAL, KeyCode::KeyW),
            (TEAL, KeyCode::KeyA),
        ] {
            game.press(key);
        }
        let wood = game.run().wood;
        let mut seconds = 0.0;
        while game.run().wood == wood {
            game.frame();
            for who in 0..2 {
                game.run().crew[who].warmth = 100.0;
            }
            seconds += FRAME;
            assert!(seconds < 30.0, "the sledge never arrives");
        }
        assert_eq!(game.run().wood, wood + 6);
        assert!(game.player(AMBER, |player, _, _| player.rope.is_none()));
        seconds
    };
    let (alone, together) = (seconds(1), seconds(2));
    assert!(together < 5.0, "{together}");
    assert!(alone > 2.0 * together, "{alone} against {together}");
}

/// Every sledge has to be able to reach the door, with room for the people in front of it.
#[test]
fn there_is_a_way_home_for_every_sledge() {
    for stop in Stop::ALL {
        let mut game = Game::together_at(stop);
        let world = game.app.world_mut();
        let mut sledges = world.query_filtered::<&Pos, With<Sledge>>();
        let from = sledges.single(world).expect("one sledge").tile;
        let door = Vec2::new(5.5, DOOR_Y + 0.5);
        let ground = game.res::<Ground>();
        let mut at = from;
        let mut seen = HashSet::new();
        while at.distance(door) > 1.2 {
            assert!(
                seen.insert(at.floor().as_ivec2()),
                "{stop:?} goes in circles"
            );
            at = ground.next_step(at, door, false).expect("a way");
        }
    }
}

#[test]
fn only_the_owner_knows_a_thing() {
    let mut game = Game::together();
    let (_, chair) = game.settle(Kind::Chair, 0, 5, AMBER);
    game.stand_before(TEAL, chair);
    game.tap(USE[TEAL]);
    assert!(game.heard(Some(TEAL), "Amber's"));
    game.put(TEAL, Vec2::new(2.0, 8.0), Vec2::X);
    game.stand_before(AMBER, chair);
    game.tap(USE[AMBER]);
    assert!(game.heard(Some(AMBER), "One leg is short"));

    let things = game.run().belongings.len();
    game.hold(HIT[AMBER], 1.0);
    assert_eq!(game.run().belongings.len(), things, "not before a trip");
    game.run().trips = 1;
    game.hold(HIT[AMBER], 1.0);
    assert_eq!(game.run().belongings.len(), things - 1);
    assert_eq!(game.run().max_warmth(TEAL), WARM);
}

#[test]
fn sleep_takes_two() {
    let mut game = Game::together();
    game.settle(Kind::Bunk, 0, 3, AMBER);
    game.run().depart(Destination::Stop(Stop::Halt));
    game.wait(2.0);
    game.go_to(AMBER, Action::Bunk);
    game.tap(USE[AMBER]);
    game.wait(4.0);
    assert!(matches!(game.run().journey, Journey::Leg { left, .. } if left > 30.0));
    assert!(game.heard(Some(TEAL), "Amber is waiting"));
    game.go_to(TEAL, Action::Bunk);
    game.tap(USE[TEAL]);
    game.wait(3.2);
    assert!(matches!(game.run().journey, Journey::Leg { left, .. } if left < 12.0));
}

#[test]
fn it_wears_a_coat_until_it_is_hit() {
    let mut game = Game::together();
    let (stool, _) = game.settle(Kind::Stool, 0, 5, AMBER);
    game.run().intruder = Some(Intruder::Posing {
        haunt: Haunt::Copy {
            of: stool,
            disguise: Disguise::Double(Place::new(3, 5)),
        },
        tunnels: 1,
        stolen: Stolen { coal: 3, wood: 0 },
    });
    game.run().trips = 3;
    game.wait(0.1);
    for who in [AMBER, TEAL] {
        game.put(who, Vec2::new(2.0, 1.5 + who as f32), Vec2::Y);
    }
    game.run().depart(Destination::Stop(Stop::Halt));
    game.wait(17.5);
    assert!(game.heard(None, "Count heads"));
    let coats = game.strangers();
    assert!(matches!(coats[..], [Some(_)]), "{coats:?}");
    game.face_the_stranger(AMBER);
    game.tap(HIT[AMBER]);
    assert_eq!(game.strangers(), [None]);

    let coal = game.run().coal;
    game.run().has_bar = true;
    for _ in 0..200 {
        // Face it, whoever it goes for.
        let world = game.app.world_mut();
        let mut strangers = world.query_filtered::<&Pos, With<Stranger>>();
        let Some(at) = strangers.iter(world).next().map(|pos| pos.tile) else {
            break;
        };
        for (who, hit) in HIT.into_iter().enumerate() {
            let away = (game.place(who) - at).normalize_or(Vec2::NEG_Y);
            game.put(who, at + away, -away);
            game.run().crew[who].warmth = WARM;
            game.press(hit);
        }
        game.frame();
        for hit in HIT {
            game.release(hit);
        }
        game.wait(0.1);
    }
    assert!(game.strangers().is_empty());
    assert_eq!(game.run().intruder, None);
    assert_eq!(game.run().coal, coal + 4);
}

#[test]
fn both_down_aboard_with_it_ends_the_run() {
    let mut game = Game::together();
    game.run().intruder = Some(Intruder::Loose {
        stolen: Stolen::default(),
        in_a_coat: false,
        from: IVec2::new(2, 8),
    });
    game.wait(0.1);
    game.run().crew[AMBER].warmth = 0.0;
    game.wait(0.1);
    assert_eq!(game.run().ending, None);
    assert!(matches!(game.stance(AMBER), Stance::Down { .. }));
    game.run().crew[TEAL].warmth = 0.0;
    game.wait(0.1);
    assert_eq!(game.run().ending, Some(Ending::Taken));
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Over);
}

#[test]
fn gear_goes_from_belt_to_belt() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    let cans = |game: &mut Game| [AMBER, TEAL].map(|who| game.run().crew[who].count(Gear::FireCan));
    assert_eq!(cans(&mut game), [0, 2]);
    game.put(AMBER, Vec2::new(6.0, 9.0), Vec2::X);
    game.put(TEAL, Vec2::new(6.0, 2.0), Vec2::X);
    game.tap(FIRE_CAN[AMBER]);
    assert_eq!(cans(&mut game), [0, 2], "too far away");
    game.put(TEAL, Vec2::new(6.0, 8.0), Vec2::X);
    game.tap(FIRE_CAN[AMBER]);
    assert_eq!(cans(&mut game), [1, 1]);
    assert!(game.heard(Some(AMBER), "Teal gives you a fire can"));
    game.tap(FIRE_CAN[AMBER]);
    assert_eq!(cans(&mut game), [0, 1]);
}

#[test]
fn a_fire_can_warms_both() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(AMBER, Vec2::new(8.0, 7.0), Vec2::X);
    game.put(TEAL, Vec2::new(8.0, 8.0), Vec2::X);
    for who in [AMBER, TEAL] {
        game.run().crew[who].warmth = 50.0;
    }
    game.tap(FIRE_CAN[TEAL]);
    game.wait(3.0);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&BurningCan>().iter(world).count(), 1);
    for who in [AMBER, TEAL] {
        let warmth = game.run().crew[who].warmth;
        assert!(warmth > 52.0, "{warmth}");
    }
}

#[test]
fn each_has_their_own_frostbite() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(AMBER, Vec2::new(6.0, 2.0), Vec2::X);
    game.put(TEAL, Vec2::new(6.0, 9.0), Vec2::X);
    game.run().crew[TEAL].warmth = 12.0;
    game.wait(4.0);
    let limits = [game.run().max_warmth(AMBER), game.run().max_warmth(TEAL)];
    assert_eq!(limits, [WARM, WARM - 4.0]);
    assert!(game.heard(Some(TEAL), "Two fingers have gone white"));
    let world = game.app.world_mut();
    let mut exposures = world.query::<&Exposure>();
    assert!(
        exposures
            .iter(world)
            .all(|exposure| exposure.air == Air::Open)
    );
    // The ice on this screen is Amber's, and Amber is warm.
    assert_eq!(game.res::<Mood>().cold, 0.0);

    game.settle(Kind::Bunk, 0, 3, AMBER);
    game.board(TEAL);
    game.board(AMBER);
    game.run().depart(Destination::Stop(Stop::Halt));
    game.wait(2.0);
    for who in [AMBER, TEAL] {
        game.go_to(who, Action::Bunk);
        game.tap(USE[who]);
    }
    game.wait(5.0);
    assert_eq!(game.run().crew[TEAL].frostbite, 0.0);
}

/// Someone who has fallen lives longer by a fire, so the other one can go for help.
#[test]
fn a_fire_keeps_someone_who_fell() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(AMBER, Vec2::new(8.0, 7.0), Vec2::X);
    game.put(TEAL, Vec2::new(8.0, 8.0), Vec2::X);
    game.tap(FIRE_CAN[TEAL]);
    game.run().crew[AMBER].warmth = -5.0;
    game.wait(0.1);
    let left = |game: &mut Game| match game.stance(AMBER) {
        Stance::Down { left } => left,
        other => panic!("{other:?}"),
    };
    let before = left(&mut game);
    game.wait(3.0);
    assert_eq!(left(&mut game), before);
}

#[test]
fn starting_over_leaves_nobody_behind() {
    let mut game = Game::together_at(Stop::Halt);
    game.step_out(TEAL);
    game.tap((AMBER, KeyCode::Escape));
    game.tap((AMBER, KeyCode::Digit2));
    game.wait(0.2);
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Title);
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Player>().iter(world).count(), 1);
    assert_eq!(world.query::<&AtStop>().iter(world).count(), 0);
    assert_eq!(world.query::<&Container>().iter(world).count(), 0);
    game.wait(0.5);
    game.tap((AMBER, KeyCode::KeyE));
    game.wait(0.2);
    // Whoever is still connected begins again together.
    assert_eq!(game.run().crew.len(), 2);
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Playing);
}

/// Two people who press everything for some minutes. Nothing may break, whatever they do.
#[test]
fn two_people_press_everything() {
    let keys = [
        (AMBER, KeyCode::KeyW),
        (AMBER, KeyCode::KeyA),
        (AMBER, KeyCode::KeyS),
        (AMBER, KeyCode::KeyD),
        (TEAL, KeyCode::KeyW),
        (TEAL, KeyCode::KeyS),
        (TEAL, KeyCode::KeyA),
        (TEAL, KeyCode::KeyD),
        USE[0],
        USE[1],
        USE[0],
        USE[1],
        HIT[0],
        HIT[1],
        FLARE[0],
        FLARE[1],
        FIRE_CAN[0],
        FIRE_CAN[1],
        DROP[0],
        DROP[1],
        BUILD[0],
        BUILD[1],
        (AMBER, KeyCode::Digit1),
        (TEAL, KeyCode::Digit2),
    ];
    let (mut trips, mut fell) = (0, 0);
    for seed in 0..6 {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut game = Game::begin(2, KeyCode::Digit2);
        for round in 0..400 {
            let stop = Stop::ALL[round % 3];
            // Every second time nobody freezes, or no trip would ever end.
            if seed % 2 == 0 {
                game.run()
                    .crew
                    .iter_mut()
                    .for_each(|person| person.warmth = WARM);
            }
            if game.run().journey == Journey::Rolling && round % 10 == 0 {
                game.run().coal = 20;
                game.run().depart(Destination::Stop(stop));
            }
            // Nobody finds the way to the route table by chance.
            if round % 10 == 5 && game.aboard(AMBER) && game.aboard(TEAL) {
                game.go_to(AMBER, Action::RouteTable);
                game.tap(USE[AMBER]);
                game.tap((AMBER, KeyCode::Digit1));
            }
            for _ in 0..4 {
                let key = keys[rng.usize(0..keys.len())];
                if rng.bool() {
                    game.press(key);
                } else {
                    game.release(key);
                }
            }
            game.wait(rng.f32());
            if *game.res::<State<Screen>>().get() != Screen::Playing {
                break;
            }
            let run = game.run();
            for (who, person) in run.crew.iter().enumerate() {
                assert!(person.bag.len() <= person.bag_size());
                assert!(person.warmth <= run.max_warmth(who) + 0.01);
            }
            for who in 0..2 {
                assert!(game.place(who).is_finite());
            }
        }
        game.send_strangers_away();
        let run = game.run();
        trips += run.trips - 2.min(run.trips);
        fell += run.crew.iter().map(|person| person.tally.fell).sum::<u32>();
    }
    assert!(trips > 0 && fell > 0, "{trips} trips, {fell} falls");
}

#[test]
fn nobody_sets_the_points_while_the_other_one_is_out() {
    let mut game = Game::together_at(Stop::Post);
    game.go_to(TEAL, Action::RouteTable);
    game.tap(USE[TEAL]);
    // The page is open already when Amber leaves.
    game.step_out(AMBER);
    let coal = game.run().coal;
    game.tap((TEAL, KeyCode::Digit1));
    assert_eq!(game.run().journey, Journey::Docked(Stop::Post));
    assert_eq!(game.run().coal, coal);
    let note = game.menu(TEAL).note(game.res::<Run>());
    assert_eq!(note, "Waiting for Amber.");
    game.board(AMBER);
    assert_eq!(game.run().journey, Journey::Rolling);
    game.tap((TEAL, KeyCode::Digit1));
    assert!(matches!(game.run().journey, Journey::Leg { .. }));
}

#[test]
fn only_the_owner_can_tell_a_copy() {
    let mut game = Game::together();
    let (chair, _) = game.settle(Kind::Chair, 0, 5, AMBER);
    game.run().trips = 3;
    game.run().intruder = Some(Intruder::Posing {
        haunt: Haunt::Copy {
            of: chair,
            disguise: Disguise::Swap,
        },
        tunnels: 1,
        stolen: Stolen::default(),
    });
    game.wait(0.1);
    let [chair] = game.copies()[..] else {
        panic!("one copy, not {:?}", game.copies());
    };
    game.stand_before(TEAL, chair);
    game.tap(USE[TEAL]);
    assert!(game.heard(Some(TEAL), "Amber's"));
    game.put(TEAL, Vec2::new(2.0, 8.0), Vec2::X);
    game.stand_before(AMBER, chair);
    game.tap(USE[AMBER]);
    assert!(game.heard(Some(AMBER), "Nothing props it up"));
    assert!(!game.heard(Some(TEAL), "Nothing props it up"));
}

#[test]
fn a_door_is_paid_for_once() {
    let mut game = Game::together();
    (game.run().wood, game.run().scrap) = (30, 30);
    let cost = game.run().door_cost();
    // Both have to stand there before either key goes down, or they would not press together.
    for who in [AMBER, TEAL] {
        game.go_to(who, Action::CarDoor(1));
    }
    for key in USE {
        game.press(key);
    }
    game.frame();
    assert_eq!(game.run().cars_open, 2);
    let left = (game.run().wood, game.run().scrap);
    assert_eq!(left, (30 - cost.wood, 30 - cost.scrap));
}

#[test]
fn someone_who_has_lost_a_lot_still_gets_up_in_the_warm() {
    let mut game = Game::together_at(Stop::Post);
    game.run().crew[AMBER].frostbite = 24.0;
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(AMBER, Vec2::new(4.8, DOOR_Y), Vec2::NEG_X);
    game.run().crew[AMBER].warmth = 0.01;
    game.wait(0.2);
    game.tap(USE[AMBER]);
    assert!(game.aboard(AMBER));
    game.wait(20.0);
    assert_eq!(game.stance(AMBER), Stance::Up);
}

#[test]
fn two_strangers_take_turns() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    game.put(TEAL, Vec2::new(5.0, 16.5), Vec2::X);
    let amber = Vec2::new(8.0, 7.5);
    game.put(AMBER, amber, Vec2::X);
    game.add_stranger(amber + Vec2::X, new_stranger(false));
    game.add_stranger(amber + Vec2::NEG_X * 1.6, new_stranger(false));
    let (mut holds, mut since) = (Vec::new(), 0.0);
    let mut was_held = false;
    for _ in 0..(7.0 / FRAME) as usize {
        game.frame();
        let held = game.is_held(AMBER);
        if held != was_held {
            holds.push((was_held, since));
            (was_held, since) = (held, 0.0);
        }
        since += FRAME;
    }
    // Free, held, free and held again.
    let [_, (true, first), (false, pause), ..] = holds[..] else {
        panic!("{holds:?}");
    };
    assert!(first < 2.6 && pause > 1.4, "{holds:?}");
}

#[test]
fn a_flare_makes_it_let_go() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    let amber = Vec2::new(8.0, 7.5);
    game.put(AMBER, amber, Vec2::X);
    game.add_stranger(amber + Vec2::X, new_stranger(false));
    game.wait(0.9);
    assert!(game.is_held(AMBER));
    game.tap(FLARE[AMBER]);
    game.wait(0.2);
    assert!(!game.is_held(AMBER));
}

#[test]
fn a_swing_lets_go_of_the_rope() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.put(AMBER, Vec2::new(8.0, 7.5), Vec2::X);
    game.take_a_rope(AMBER);
    game.tap(HIT[AMBER]);
    assert!(game.player(AMBER, |player, _, _| player.rope.is_none()));
}

#[test]
fn alone_the_storm_brings_nobody() {
    let mut game = Game::alone();
    game.arrive(Stop::Post);
    game.step_out(AMBER);
    game.app.world_mut().resource_mut::<Motion>().outside_for = 99.0;
    game.wait(2.0);
    assert!(game.heard(None, "The storm is here. Get back"));
    assert!(game.strangers().is_empty());
}

#[test]
fn two_people_meet_one_stranger_more() {
    let met = |mut game: Game| {
        game.run().trips = 2;
        game.arrive(Stop::Post);
        game.strangers().len()
    };
    assert_eq!((met(Game::alone()), met(Game::together())), (2, 3));
}

#[test]
fn two_people_open_a_stuck_door_twice_as_fast() {
    let seconds = |hands: usize| {
        let mut game = Game::together_at(Stop::Halt);
        game.run().has_bar = true;
        for (who, use_key) in USE.into_iter().enumerate().take(hands) {
            game.step_out(who);
            game.go_to(who, Action::StuckDoor);
            game.press(use_key);
        }
        let mut seconds = 0.0;
        while !game.run().storeroom_open {
            game.frame();
            seconds += FRAME;
            assert!(seconds < 20.0, "the door never opens");
        }
        seconds
    };
    let (alone, together) = (seconds(1), seconds(2));
    assert!(
        (1.7..2.5).contains(&(alone / together)),
        "{alone} against {together}"
    );
}

/// The way of each sledge from where it stands to the door, with the wind blowing.
#[test]
fn one_person_pays_for_the_sledge_with_warmth() {
    for stop in Stop::ALL {
        for (hands, costs) in [(1, 10.0..45.0), (2, 1.0..10.0)] {
            let mut game = Game::together_at(stop);
            game.step_out(AMBER);
            let world = game.app.world_mut();
            let mut sledges = world.query_filtered::<(Entity, &Pos), With<Sledge>>();
            let (sledge, from) = sledges
                .single(world)
                .map(|(entity, pos)| (entity, pos.tile))
                .expect("one sledge");
            let mut players = world.query::<(&mut Player, &mut Pos)>();
            for (mut player, mut pos) in players.iter_mut(world) {
                if player.who == AMBER {
                    pos.tile = from;
                    player.rope = Some(sledge);
                }
            }
            let door = Vec2::new(4.5, DOOR_Y + 0.5);
            let pace = crate::sledge::pace(hands) * FRAME;
            let mut seconds = 0.0;
            while game.lying_around(Action::Sledge) > 0 {
                let at = game.place(AMBER);
                let ground = game.res::<Ground>();
                let next = ground.next_step(at, door, false).unwrap_or(door);
                // Through the middle of the tiles, so that nothing gets caught at a corner.
                let middle = at.floor() + 0.5;
                let (way, off) = (next - middle, middle - at);
                let step = if way.x.abs() > way.y.abs() && off.y.abs() > 0.05 {
                    Vec2::new(0.0, off.y)
                } else if way.y.abs() >= way.x.abs() && off.x.abs() > 0.05 {
                    Vec2::new(off.x, 0.0)
                } else {
                    next - at
                };
                let to = ground.slide(at, step.clamp_length_max(pace), false);
                game.put(AMBER, to, step);
                game.frame();
                seconds += FRAME;
                assert!(seconds < 60.0, "{stop:?}: stuck at {to}");
            }
            let cost = WARM - game.run().crew[AMBER].warmth;
            assert!(
                costs.contains(&cost),
                "{stop:?}, {hands}: {cost} in {seconds} s"
            );
        }
    }
}

fn press_and_release(app: &mut App, key: KeyCode, is_down: bool) {
    let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keyboard.clear();
    match is_down {
        true => keyboard.press(key),
        false => keyboard.release(key),
    }
}

/// Two computers, and a wire between them on which everything takes a while.
struct Pair {
    computers: [App; 2],
    ends: [(UnboundedReceiver<Note>, UnboundedSender<News>); 2],
    /// Notes on their way to each computer, and the tick at which they get there.
    on_the_way: [VecDeque<(usize, Note)>; 2],
    rng: fastrand::Rng,
    ticks: usize,
}

impl Pair {
    /// Whatever they did before, from here on both have the same world.
    fn meet(seed: u64, mut computers: [App; 2]) -> Self {
        let ends = [AMBER, TEAL].map(|who| {
            let (link, notes, tell) = Link::loose();
            let start = Note::Start { seed, delay: 4 };
            tell.send(News::Note(start)).unwrap();
            let mut party = computers[who].world_mut().resource_mut::<Party>();
            party.call(who, link);
            (notes, tell)
        });
        Self {
            computers,
            ends,
            on_the_way: default(),
            rng: fastrand::Rng::with_seed(seed),
            ticks: 0,
        }
    }

    fn tick(&mut self) {
        self.carry();
        self.computers.iter_mut().for_each(App::update);
    }

    fn tap(&mut self, who: usize, key: KeyCode) {
        press_and_release(&mut self.computers[who], key, true);
        self.tick();
        press_and_release(&mut self.computers[who], key, false);
        (0..3).for_each(|_| self.tick());
    }

    fn are_together(&self) -> bool {
        let mut parties = self.computers.iter();
        parties.all(|app| app.world().resource::<Party>().is_together())
    }

    /// Carries the notes from one to the other. They stay in order but not in time.
    fn carry(&mut self) {
        self.ticks += 1;
        for from in 0..2 {
            let to = 1 - from;
            while let Ok(note) = self.ends[from].0.try_recv() {
                let arrives = self.ticks + self.rng.usize(1..6);
                self.on_the_way[to].push_back((arrives, note));
            }
            while let Some((arrives, note)) = self.on_the_way[to].front()
                && *arrives <= self.ticks
            {
                let _ = self.ends[to].1.send(News::Note(*note));
                self.on_the_way[to].pop_front();
            }
        }
    }
}

const ANY_KEY: [KeyCode; 14] = [
    KeyCode::KeyW,
    KeyCode::KeyA,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyE,
    KeyCode::KeyE,
    KeyCode::Space,
    KeyCode::KeyF,
    KeyCode::KeyR,
    KeyCode::KeyB,
    KeyCode::KeyQ,
    KeyCode::Digit1,
    KeyCode::Digit2,
];

fn press_at_random(app: &mut App, rng: &mut fastrand::Rng, frames: usize, keys: &[KeyCode]) {
    for frame in 0..frames {
        let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keyboard.clear();
        if frame % 8 == 0 {
            let key = keys[rng.usize(0..keys.len())];
            if rng.bool() {
                keyboard.press(key);
            } else {
                keyboard.release(key);
            }
        }
        app.update();
    }
}

/// Sends the two from stop to stop and out into the snow. It goes by nothing but the state of the
/// run, or the two computers would not do it in the same step.
fn hurry(
    screen: Res<State<Screen>>,
    mut motion: ResMut<Motion>,
    mut run: ResMut<Run>,
    mut players: Query<(&mut Player, &mut Pos)>,
) {
    if *screen.get() != Screen::Playing || !run.is_together() {
        return;
    }
    match run.journey {
        Journey::Rolling => {
            let stop = Stop::ALL[run.trips as usize % 3];
            run.coal = 20;
            run.depart(Destination::Stop(stop));
        }
        Journey::Leg { to, left } if left > 3.0 => run.journey = Journey::Leg { to, left: 3.0 },
        Journey::Leg { .. } => {}
        Journey::Docked(_) if motion.outside_for == 0.0 => {
            for (mut player, mut pos) in &mut players {
                player.aboard = false;
                pos.tile = Vec2::new(7.0 + 3.0 * player.who as f32, 7.5);
            }
        }
        // The storm comes at once on every other trip.
        Journey::Docked(_) if run.trips.is_multiple_of(2) => {
            motion.outside_for = motion.outside_for.max(98.0);
        }
        Journey::Docked(_) => {}
    }
}

/// From one tunnel to the next, without ever getting out.
fn stay_aboard(screen: Res<State<Screen>>, mut run: ResMut<Run>) {
    if *screen.get() != Screen::Playing || !run.is_together() {
        return;
    }
    let before_the_tunnel = LEG_SECONDS * 0.6 + 3.0;
    match run.journey {
        Journey::Leg { to, left } if left > before_the_tunnel => {
            let left = before_the_tunnel;
            run.journey = Journey::Leg { to, left };
        }
        Journey::Leg { .. } => {}
        Journey::Rolling | Journey::Docked(_) => {
            run.coal = 20;
            run.depart(Destination::Stop(Stop::Halt));
        }
    }
}

/// The second computer shows fewer pictures, and somebody has pressed everything on it.
fn one_has_played_alone(seed: u64) -> [App; 2] {
    let mut computers = [16_667, 23_000].map(|frame| computer(Duration::from_micros(frame)));
    let mut rng = fastrand::Rng::with_seed(seed);
    for app in &mut computers {
        app.add_systems(Step, hurry);
        for _ in 0..rng.usize(3..40) {
            app.update();
        }
    }
    let [_, second] = &mut computers;
    press_at_random(second, &mut rng, 400, &ANY_KEY);
    back_to_the_title(second);
    computers
}

fn back_to_the_title(app: &mut App) {
    app.insert_resource(ButtonInput::<KeyCode>::default());
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    app.update();
}

/// The heart of playing together. Each computer knows only its own keyboard, they draw at different
/// speeds, the notes are late, and one of them has played alone before.
#[test]
fn two_computers_stay_in_the_same_world() {
    let (mut trips, mut fell) = (0, 0);
    for seed in 0..8 {
        let mut pair = Pair::meet(seed, one_has_played_alone(seed));
        let mut sums: [HashMap<u32, u64>; 2] = default();
        for tick in 0..60 * 90 {
            pair.carry();
            for (who, sums) in sums.iter_mut().enumerate() {
                let app = &mut pair.computers[who];
                press_at_random(app, &mut pair.rng, 1, &ANY_KEY);
                if !app.world().resource::<Party>().is_together() {
                    assert!(tick < 5, "seed {seed}: they lost each other after {tick}");
                    continue;
                }
                let steps = app.world().resource::<Party>().steps();
                sums.insert(steps, add_up(app.world_mut()));
            }
        }
        let run = pair.computers[0].world().resource::<Run>();
        trips += run.trips;
        fell += run.crew.iter().map(|person| person.tally.fell).sum::<u32>();
        let [here, there] = sums;
        let both: Vec<u32> = here
            .keys()
            .copied()
            .filter(|step| there.contains_key(step))
            .collect();
        assert!(both.len() > 2000, "seed {seed}: only {} steps", both.len());
        for step in both {
            assert_eq!(here[&step], there[&step], "seed {seed}, step {step}");
        }
    }
    assert!(trips >= 5 && fell > 0, "{trips} trips, {fell} falls");
}

/// Through tunnels with something aboard, with pauses, endings and new runs over the same line.
#[test]
fn two_computers_stay_in_the_same_world_in_the_dark() {
    let with_pauses = [&ANY_KEY[..], &[KeyCode::Escape, KeyCode::Enter]].concat();
    let (mut loose, mut begun) = (0, 0);
    for seed in 0..4 {
        let computers = [16_667, 23_000].map(|frame| {
            let mut app = computer(Duration::from_micros(frame));
            app.add_systems(Step, stay_aboard);
            app.update();
            app
        });
        let mut pair = Pair::meet(seed, computers);
        (0..45).for_each(|_| pair.tick());
        pair.tap(AMBER, KeyCode::Digit2);
        let (mut was_loose, mut was_title) = (false, false);
        for tick in 0..60 * 210 {
            // Somebody who can pause also starts over all the time, so first without.
            let keys = if tick < 60 * 150 {
                &ANY_KEY[..]
            } else {
                &with_pauses
            };
            pair.carry();
            for app in &mut pair.computers {
                press_at_random(app, &mut pair.rng, 1, keys);
            }
            // The two compare their worlds once a second and part if they differ.
            assert!(pair.are_together(), "seed {seed}: apart after {tick}");
            let world = pair.computers[0].world();
            let is_loose = matches!(
                world.resource::<Run>().intruder,
                Some(Intruder::Loose { .. })
            );
            let is_title = *world.resource::<State<Screen>>().get() == Screen::Title;
            loose += usize::from(is_loose && !was_loose);
            begun += usize::from(was_title && !is_title);
            (was_loose, was_title) = (is_loose, is_title);
        }
    }
    assert!(loose > 0 && begun > 0, "{loose} loose, {begun} new runs");
}

/// Whatever the screen does, a second in the game is a second.
#[test]
fn the_clock_keeps_time_on_every_screen() {
    #[derive(Resource, Default)]
    struct Taken(u32);
    for pictures in [50.0, 59.94, 60.0, 62.0, 70.0, 75.0, 90.0, 120.0, 144.0] {
        let frame = |number: usize| {
            let uneven = if number.is_multiple_of(2) {
                0.0005
            } else {
                -0.0005
            };
            TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / pictures + uneven))
        };
        let mut app = computer(Duration::ZERO);
        app.update();
        app.init_resource::<Taken>()
            .add_systems(Step, |mut taken: ResMut<Taken>| taken.0 += 1);
        for number in 0..(pictures * 10.0) as usize {
            app.insert_resource(frame(number));
            app.update();
            // On most screens every picture shows one step, even if it comes a little late.
            let taken = app.world().resource::<Taken>().0;
            assert!(pictures != 60.0 || taken as usize == number + 1);
        }
        let taken = app.world().resource::<Taken>().0;
        assert!(
            (595..=605).contains(&taken),
            "{taken} steps in 10 s at {pictures}"
        );
    }
}

#[test]
fn two_different_worlds_do_not_go_on() {
    let mut pair = Pair::meet(3, one_has_played_alone(3));
    let wait = |pair: &mut Pair, seconds: usize| {
        for _ in 0..60 * seconds {
            pair.tick();
        }
        let parties = pair
            .computers
            .each_ref()
            .map(|app| app.world().resource::<Party>());
        parties.map(|party| (party.is_together(), party.title_line()))
    };
    assert!(wait(&mut pair, 5).iter().all(|(together, _)| *together));
    pair.computers[1].world_mut().resource_mut::<Run>().coal += 1;
    for (together, line) in wait(&mut pair, 5) {
        assert!(!together);
        assert!(line.contains("out of sync"), "{line}");
    }
}

#[test]
fn when_the_other_one_leaves_the_title_says_so() {
    let mut game = Game::together_at(Stop::Post);
    let teal = game.teal.take().unwrap();
    teal.tell.send(News::Gone(None)).unwrap();
    game.wait(0.2);
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Title);
    assert_eq!(game.res::<Party>().title_line(), "Teal left.");
    game.tap((AMBER, KeyCode::KeyE));
    game.wait(0.1);
    assert_eq!(game.run().crew.len(), 1);
}

#[test]
fn only_one_of_two_hands_gets_a_thing() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    let sack = Vec2::new(8.0, 7.5);
    game.put(AMBER, sack, Vec2::X);
    game.run().crew[AMBER].bag = vec![Loot::Coal];
    game.put(TEAL, Vec2::new(12.0, 7.5), Vec2::X);
    game.tap(DROP[AMBER]);
    game.put(AMBER, sack + Vec2::new(-0.4, 0.5), Vec2::NEG_Y);
    game.put(TEAL, sack + Vec2::new(-0.6, -0.5), Vec2::Y);
    game.frame();
    for who in [AMBER, TEAL] {
        assert_eq!(
            game.player(who, |_, _, target| target.action),
            Some(Action::PickUp)
        );
        game.press(USE[who]);
    }
    game.wait(0.1);
    let bags: usize = game.run().crew.iter().map(|person| person.bag.len()).sum();
    assert_eq!(bags, 1);
}

#[test]
fn helping_never_brings_the_helper_down() {
    let mut game = Game::together_at(Stop::Post);
    game.step_out(AMBER);
    game.step_out(TEAL);
    let teal = Vec2::new(8.0, 7.5);
    game.put(TEAL, teal, Vec2::X);
    game.put(AMBER, teal + Vec2::X, Vec2::NEG_X);
    game.run().crew[TEAL].warmth = 0.01;
    game.wait(0.2);
    game.run().crew[AMBER].warmth = 9.0;
    game.hold(USE[AMBER], 1.6);
    assert_eq!(game.stance(TEAL), Stance::Up);
    assert_eq!(game.stance(AMBER), Stance::Up);
}

/// The world is in its place in every picture, also before the first step.
#[test]
fn nothing_lies_at_the_origin_on_the_title() {
    // More pictures than steps, so that some come between two steps.
    let mut app = computer(Duration::from_secs_f32(1.0 / 144.0));
    let check = |app: &mut App, pictures: usize| {
        for _ in 0..pictures {
            app.update();
            let world = app.world_mut();
            let mut sprites = world.query_filtered::<(&Transform, &Pos), With<Sprite>>();
            let unplaced = sprites
                .iter(world)
                .filter(|(place, pos)| place.translation == Vec3::ZERO && pos.tile != Vec2::ZERO)
                .count();
            assert_eq!(unplaced, 0);
        }
    };
    check(&mut app, 20);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyE);
    check(&mut app, 200);
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    check(&mut app, 20);
}

/// Sharing what they have found, with both hands in the same heap. Things on the same spot must not be
/// told apart by the order in which they come.
#[test]
fn two_at_one_heap_stay_in_the_same_world() {
    fn share(
        motion: Res<Motion>,
        mut run: ResMut<Run>,
        mut players: Query<(&mut Player, &mut Pos)>,
    ) {
        if !run.is_together() || !matches!(run.journey, Journey::Docked(_)) {
            return;
        }
        if motion.outside_for == 0.0 {
            for (mut player, mut pos) in &mut players {
                player.aboard = false;
                // Too far away to hand things over, and near enough to reach the same ones.
                pos.tile = Vec2::new(7.0 + 1.7 * player.who as f32, 7.5);
                player.facing = if player.who == 0 {
                    Vec2::NEG_X
                } else {
                    Vec2::X
                };
            }
            run.crew[0].bag = vec![Loot::Coal, Loot::Scrap, Loot::Coal, Loot::Scrap];
            run.crew[1].bag = vec![Loot::Scrap, Loot::Coal];
        }
        for person in &mut run.crew {
            person.warmth = 100.0;
        }
    }
    for seed in 0..6 {
        let computers = [16_667, 33_334].map(|frame| {
            let mut app = computer(Duration::from_micros(frame));
            app.add_systems(Step, (share, hurry).chain().before(Playing));
            app.update();
            app
        });
        let mut pair = Pair::meet(seed, computers);
        (0..45).for_each(|_| pair.tick());
        pair.tap(AMBER, KeyCode::KeyE);
        for who in [AMBER, TEAL] {
            pair.tap(who, KeyCode::Digit1);
        }
        for _ in 0..180 {
            for who in [AMBER, TEAL] {
                let key = match pair.rng.bool() {
                    true => KeyCode::KeyQ,
                    false => KeyCode::KeyE,
                };
                press_and_release(&mut pair.computers[who], key, true);
            }
            let ticks = pair.rng.usize(6..12);
            (0..ticks).for_each(|_| pair.tick());
            for app in &mut pair.computers {
                app.insert_resource(ButtonInput::<KeyCode>::default());
            }
            let ticks = pair.rng.usize(4..12);
            (0..ticks).for_each(|_| pair.tick());
            assert!(pair.are_together(), "seed {seed}");
        }
    }
}

/// A flare and a fire can do not warm alike. Which of them counts must not depend on what somebody has
/// lit in another run.
#[test]
fn an_earlier_run_does_not_change_the_fires() {
    let tap = |app: &mut App, key: KeyCode| {
        for is_down in [true, false] {
            press_and_release(app, key, is_down);
            app.update();
        }
    };
    let mut computers = [(); 2].map(|()| {
        let mut app = computer(Duration::from_micros(16_667));
        app.update();
        app
    });
    // Alone, somebody lit the fire can first.
    let [_, second] = &mut computers;
    tap(second, KeyCode::Digit2);
    second.update();
    let world = second.world_mut();
    let docked = Journey::Docked(Stop::Halt);
    world.resource_mut::<Run>().journey = docked;
    let mut players = world.query::<&mut Player>();
    players.single_mut(world).unwrap().aboard = false;
    for key in [KeyCode::KeyR, KeyCode::KeyF] {
        tap(second, key);
    }
    let world = second.world_mut();
    assert_eq!(world.query::<&Warms>().iter(world).count(), 2);
    back_to_the_title(second);

    // Somebody who is warm already would not notice which fire it is.
    let chill = |motion: Res<Motion>, mut run: ResMut<Run>| {
        if motion.outside_for == 0.0 {
            run.crew.iter_mut().for_each(|person| person.warmth = 50.0);
        }
    };
    for app in &mut computers {
        app.add_systems(Step, (chill, hurry).chain());
    }
    let mut pair = Pair::meet(11, computers);
    (0..10).for_each(|_| pair.tick());
    pair.tap(AMBER, KeyCode::Digit2);
    let is_out = |pair: &Pair| pair.computers[0].world().resource::<Motion>().outside_for > 0.1;
    while !is_out(&pair) {
        pair.tick();
    }
    // Now Teal does it the other way round.
    for key in [KeyCode::KeyF, KeyCode::KeyR] {
        pair.tap(TEAL, key);
    }
    (0..200).for_each(|_| pair.tick());
    assert!(pair.are_together());
}

#[test]
fn a_second_start_changes_nothing() {
    let mut game = Game::together();
    let start = Note::Start {
        seed: 9,
        delay: u32::MAX,
    };
    game.teal
        .as_ref()
        .unwrap()
        .tell
        .send(News::Note(start))
        .unwrap();
    game.wait(0.2);
    assert!(game.res::<Party>().is_together());
    assert_eq!(*game.res::<State<Screen>>().get(), Screen::Playing);
}
