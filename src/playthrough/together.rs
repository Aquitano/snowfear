//! Two computers in one process, and a wire between them on which everything takes a while.

use std::{collections::HashMap, collections::VecDeque, time::Duration};

use bevy::prelude::*;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use super::computer;
use crate::{
    art::{Art, models::FLOOR},
    effects::{Effects, Say},
    fire::Fire,
    furnish::{Placing, What},
    interact::Action,
    intro::Opening,
    iso::{Pos, project},
    journey::Motion,
    learn::Perk,
    legacy::Legacy,
    link::{Link, News, Note},
    lying_fire::LyingFire,
    menu::{Menu, MenuKind},
    mouse::Cursor,
    party::{Party, Table, add_up, use_telephone},
    player::Player,
    rider::OnBack,
    rival::{Phase, Rival},
    run::{Ending, Journey, Loot, Run, SEATS, Screen},
    station::PIT_AT,
    steps::Picture,
    stops::{MAP_CORNER, Stop},
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    train::{Kind, TRAIN_WIDTH, car_start},
    turns::{Away, Others},
    visitors::Near,
    wardrobe::Skin,
};

const SMOOTH: Duration = Duration::from_micros(16_667);

struct Pair {
    computers: [App; 2],
    ends: [(UnboundedReceiver<Note>, UnboundedSender<News>); 2],
    /// Notes on their way to each computer, and the tick at which they get there.
    on_the_way: [VecDeque<(usize, Note)>; 2],
    /// The longest that a note takes, in ticks.
    slowest: usize,
    rng: fastrand::Rng,
    ticks: usize,
}

impl Pair {
    /// Whatever they did before, from here on both have the same world.
    fn meet(seed: u64, slowest: usize, delay: u32, mut computers: [App; 2]) -> Self {
        let ends = [0, 1].map(|who| {
            let (link, notes, tell) = Link::loose();
            let start = Note::Start { seed, delay };
            tell.send(News::Note(start)).unwrap();
            let mut party = computers[who].world_mut().resource_mut::<Party>();
            party.call(who, link);
            (notes, tell)
        });
        Self {
            computers,
            ends,
            on_the_way: default(),
            slowest,
            rng: fastrand::Rng::with_seed(seed),
            ticks: 0,
        }
    }

    /// Two computers side by side that are always in the same step, in a round that has begun.
    fn playing() -> Self {
        let computers = [SMOOTH; 2].map(computer);
        let mut pair = Self::meet(3, 0, 4, computers);
        pair.wait(0.2);
        pair.tap(1, KeyCode::Digit2);
        pair.wait(0.2);
        pair.both(|world| {
            let mut run = world.resource_mut::<Run>();
            run.for_each(|run| run.me.lessons = 0);
        });
        assert_eq!(pair.screen(), Screen::Playing);
        pair
    }

    fn tick(&mut self) {
        self.carry();
        for app in &mut self.computers {
            app.update();
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().clear();
            world.resource_mut::<ButtonInput<MouseButton>>().clear();
        }
    }

    fn wait(&mut self, seconds: f32) {
        (0..(seconds * 60.0) as usize).for_each(|_| self.tick());
    }

    fn keys(&mut self, who: usize) -> Mut<'_, ButtonInput<KeyCode>> {
        self.computers[who].world_mut().resource_mut()
    }

    fn tap(&mut self, who: usize, key: KeyCode) {
        self.keys(who).press(key);
        self.wait(0.05);
        self.keys(who).release(key);
        self.wait(0.2);
    }

    /// Holds the left button of one of them on a tile of the floor.
    fn work(&mut self, who: usize, at: Vec2, height: f32, seconds: f32) {
        let world = self.computers[who].world_mut();
        world.insert_resource(Cursor::at(project(at, height + 9.0)));
        self.wait(0.1);
        let world = self.computers[who].world_mut();
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        self.wait(seconds);
        let world = self.computers[who].world_mut();
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        self.wait(0.1);
    }

    /// Changes something in the world of both.
    fn both(&mut self, mut change: impl FnMut(&mut World)) {
        for app in &mut self.computers {
            change(app.world_mut());
        }
    }

    fn put(&mut self, who: usize, tile: Vec2, height: f32, aboard: bool) {
        self.both(|world| {
            let mut players = world.query::<(&mut Player, &mut Pos)>();
            for (mut player, mut pos) in players.iter_mut(world) {
                if player.who == who {
                    player.aboard = aboard;
                    *pos = Pos { tile, height };
                }
            }
        });
    }

    fn clear_the_deck(&mut self) {
        self.both(|world| {
            let mut strangers = world.query_filtered::<Entity, With<Stranger>>();
            let all: Vec<Entity> = strangers.iter(world).collect();
            all.into_iter().for_each(|it| assert!(world.despawn(it)));
        });
    }

    fn run(&self, who: usize) -> &Run {
        self.computers[who].world().resource::<Run>()
    }

    fn page(&self, who: usize) -> Option<MenuKind> {
        self.computers[who].world().resource::<Menu>().kind
    }

    fn screen(&self) -> Screen {
        let [here, there] = self
            .computers
            .each_ref()
            .map(|app| *app.world().resource::<State<Screen>>().get());
        assert_eq!(here, there);
        here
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
                let takes = self.rng.usize(0..=self.slowest);
                self.on_the_way[to].push_back((self.ticks + takes, note));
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

/// Steps in this place of the journey.
#[derive(Resource, Default)]
struct Stays(u32);

/// Sends the two through a tunnel to a stop and out into the snow, home again, and past the other
/// train. It goes by nothing but the state of the run, or the two computers would not do it in the
/// same step.
fn hurry(
    screen: Res<State<Screen>>,
    mut stays: ResMut<Stays>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    (mut menu, mut others): (ResMut<Menu>, ResMut<Others>),
    mut players: Query<(&mut Player, &mut Pos)>,
    fires: Query<&Pos, (With<LyingFire>, Without<Player>)>,
) {
    let was_docked = run.is_docked();
    // On each ride both sit down for a while, until one of them moves.
    if let Journey::Leg { left, .. } = run.journey
        && (11.0..14.0).contains(&left)
    {
        // Whoever plays at random has neglected everything that speaks against it.
        run.fire.fuel = run.fire.fuel.max(30.0);
        run.is_draughty = false;
        run.for_each(|run| run.me.is_wounded = false);
        for (mut player, _) in &mut players {
            player.is_resting = true;
        }
        // Nobody sits down with a page in front of them, and the more there are, the more of them read.
        menu.kind = None;
        others.all().for_each(|place| place.menu.kind = None);
    }
    // Somebody makes enough noise for all of the visitors to come within one stop.
    if was_docked && stays.0 % 60 == 59 {
        run.visitors.noise += if stays.0 < 60 { 70 } else { 6 };
    }
    if *screen.get() != Screen::Playing || run.players() == 1 {
        stays.0 = 0;
        return;
    }
    // Neither the fire nor the first coal is what this is about.
    run.fire.fuel = run.fire.fuel.max(40.0);
    match (run.journey, run.rival.phase) {
        (_, Some(Phase::Beside(left))) if left > 22.0 => {
            run.rival.phase = Some(Phase::Beside(22.0));
        }
        (Journey::Leg { to, left }, None) if left > 45.0 => {
            run.journey = Journey::Leg { to, left: 45.0 };
        }
        (Journey::Docked(_), _) if stays.0 == 1 => {
            run.win_car();
            for (mut player, mut pos) in &mut players {
                player.aboard = false;
                *pos = Pos::new(7.0 + 1.5 * player.who as f32, 7.5, 0.0);
            }
        }
        // One of them warms their hands for a while.
        (Journey::Docked(_), _) if stays.0 == 60 * 5 => {
            let first = players.iter_mut().find(|(player, _)| player.who == 0);
            if let Some(((_, mut pos), fire)) = first.zip(fires.iter().next()) {
                pos.tile = fire.tile + Vec2::X * 1.2;
            }
        }
        (Journey::Docked(_), _) if stays.0 > 60 * 14 => {
            for (mut player, mut pos) in &mut players {
                (player.aboard, player.leap) = (true, None);
                // In the newest car, which still thaws.
                let along = car_start(run.cars_open - 1) + 1.0;
                let place = UVec2::new(player.who as u32 % 2, player.who as u32 / 2).as_vec2();
                *pos = Pos::new(1.5 + place.x, along + place.y, FLOOR);
            }
            run.for_each(|run| run.me.fallen = None);
            let to = run.forks[0].stop;
            run.tries.wants_fire = true;
            run.depart(to);
            // Nobody rests with one of these around, so not on every ride.
            if run.trips % 2 == 1 {
                run.tries.wants_throat = true;
                motion.meet_a_tunnel();
                // The first of the two, whoever sits at this computer.
                let turn = run.turn();
                run.turn_to(0);
                run.saddle();
                run.turn_to(turn);
            } else {
                // Every other ride is one with the other train.
                run.rival.is_called = true;
            }
        }
        _ => {}
    }
    stays.0 = if was_docked { stays.0 + 1 } else { 0 };
}

fn press_at_random(app: &mut App, rng: &mut fastrand::Rng) {
    use KeyCode::*;
    const KEYS: [KeyCode; 22] = [
        KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyE, Enter, Space,
        KeyF, Tab, KeyR, Digit1, Digit2, Digit3, Escape,
    ];
    const BUTTONS: [MouseButton; 4] = [
        MouseButton::Left,
        MouseButton::Left,
        MouseButton::Left,
        MouseButton::Right,
    ];
    let world = app.world_mut();
    // Whoever rests keeps still long enough for the other one, and so does whoever is about to sit down.
    let sits_down = matches!(world.resource::<Run>().journey,
        Journey::Leg { left, .. } if (13.0..15.0).contains(&left));
    if sits_down || world.resource::<crate::own::Own>().player.is_resting {
        world.resource_mut::<ButtonInput<KeyCode>>().release_all();
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .release_all();
        if sits_down || rng.usize(..240) > 0 {
            return;
        }
    }
    if rng.usize(..6) == 0 {
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        let key = KEYS[rng.usize(..KEYS.len())];
        match rng.bool() {
            true => keys.press(key),
            false => keys.release(key),
        }
    }
    if rng.usize(..20) == 0 {
        let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
        let button = BUTTONS[rng.usize(..BUTTONS.len())];
        match rng.usize(..3) > 0 {
            true => buttons.press(button),
            false => buttons.release(button),
        }
    }
    if rng.usize(..12) == 0 {
        // Around the player at this computer, where there is something to use.
        let own = world.resource::<crate::own::Own>().tile;
        let at = own + Vec2::new(rng.f32() * 8.0 - 4.0, rng.f32() * 8.0 - 4.0);
        world.insert_resource(Cursor::at(project(at, FLOOR)));
    }
}

/// The second computer shows fewer pictures, and somebody has pressed everything on it.
fn one_has_played_alone<const COUNT: usize>(seed: u64) -> [App; COUNT] {
    const FRAMES: [u64; 4] = [16_667, 23_000, 14_000, 33_000];
    let mut computers = std::array::from_fn(|who| {
        let mut app = computer(Duration::from_micros(FRAMES[who]));
        app.init_resource::<Stays>()
            .add_systems(Picture, hurry)
            .add_systems(PostUpdate, draw);
        app
    });
    let mut rng = fastrand::Rng::with_seed(seed);
    for app in &mut computers {
        (0..rng.usize(3..40)).for_each(|_| app.update());
    }
    let second = &mut computers[1];
    for _ in 0..900 {
        press_at_random(second, &mut rng);
        second.update();
    }
    second.insert_resource(ButtonInput::<KeyCode>::default());
    second.insert_resource(ButtonInput::<MouseButton>::default());
    let world = second.world_mut();
    world.resource_mut::<NextState<Screen>>().set(Screen::Title);
    second.update();
    computers
}

/// What has happened while the two played.
#[derive(Default, Debug)]
struct Seen {
    falls: usize,
    rescues: usize,
    tunnels: usize,
    stops: usize,
    meetings: usize,
    rests: usize,
    visits: usize,
    rounds: usize,
    swallowed: usize,
    ridden: usize,
}

/// What can be seen of it at one moment.
fn look(world: &World) -> [usize; 9] {
    let run = world.resource::<Run>();
    let lying = run.people().filter(|person| person.fallen.is_some());
    [
        lying.count(),
        usize::from(world.resource::<Motion>().is_in_a_tunnel()),
        usize::from(run.is_docked()),
        usize::from(run.rival.is_beside()),
        usize::from(*world.resource::<State<Screen>>().get() == Screen::Playing),
        usize::from(run.is_resting),
        usize::from(run.visitors.near == Near::Inside),
        usize::from(run.throat.is_some()),
        usize::from(run.is_anybody_ridden()),
    ]
}

impl Seen {
    fn count(&mut self, before: [usize; 9], now: [usize; 9]) {
        let begins = |what: usize| usize::from(now[what] > before[what]);
        self.falls += begins(0);
        self.rescues += usize::from(now[0] < before[0] && now[4] == 1 && now[2] == before[2]);
        self.tunnels += begins(1);
        self.stops += begins(2);
        self.meetings += begins(3);
        self.rounds += begins(4);
        self.rests += begins(5);
        self.visits += begins(6);
        self.swallowed += begins(7);
        self.ridden += begins(8);
    }
}

fn play_at_random(seed: u64) -> Seen {
    // The line of every other pair has become slower than it was when they met.
    let is_late = seed % 2 == 1;
    let delay = if is_late { 4 } else { 10 };
    let mut pair = Pair::meet(seed, 6, delay, one_has_played_alone(seed));
    let mut sums: [HashMap<u32, u64>; 2] = default();
    let mut seen = Seen::default();
    let mut before = [0; 9];
    for tick in 0..60 * 170 {
        pair.carry();
        for (who, sums) in sums.iter_mut().enumerate() {
            let app = &mut pair.computers[who];
            press_at_random(app, &mut pair.rng);
            app.update();
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().clear();
            world.resource_mut::<ButtonInput<MouseButton>>().clear();
            if !world.resource::<Party>().is_together() {
                assert!(tick < 5, "seed {seed}: they lost each other after {tick}");
                continue;
            }
            let steps = world.resource::<Party>().steps();
            // They compare the rest themselves, once a second.
            if steps.is_multiple_of(4) {
                sums.insert(steps, add_up(world));
            }
        }
        let now = look(pair.computers[0].world());
        seen.count(before, now);
        before = now;
        let [here, there] = &sums;
        let steps = pair.computers[1].world().resource::<Party>().steps();
        if let (Some(here), Some(there)) = (here.get(&steps), there.get(&steps)) {
            assert_eq!(here, there, "seed {seed}, step {steps}, {now:?}");
        }
    }
    let [here, there] = sums;
    // What a Windows and a Mac have to agree on: `.github/workflows/desktop.yml` compares these.
    for step in (600..)
        .step_by(600)
        .map_while(|step| here.get_key_value(&step))
    {
        println!("world {seed} {} {:016x}", step.0, step.1);
    }
    let both = here.iter().filter(|(step, _)| there.contains_key(step));
    let mut compared = 0;
    for (step, sum) in both {
        assert_eq!(*sum, there[step], "seed {seed}, step {step}");
        compared += 1;
    }
    // Nobody may notice the line unless it is late, and even then the game goes on.
    let steps = pair.computers[0].world().resource::<Party>().steps();
    let seconds = if is_late { 110 } else { 160 };
    assert!(
        steps > 60 * seconds && compared > 600,
        "seed {seed}: {steps} steps, {compared} compared"
    );
    seen
}

/// The heart of playing together. Each computer knows only its own keys and mouse, they draw at
/// different speeds, the notes are late, and one of them has played alone before.
#[test]
fn two_computers_stay_in_the_same_world() {
    let players: Vec<_> = (0..6)
        .map(|seed| std::thread::spawn(move || play_at_random(seed)))
        .collect();
    let seen: Vec<Seen> = players.into_iter().map(|it| it.join().unwrap()).collect();
    let sum = |of: fn(&Seen) -> usize| seen.iter().map(of).sum::<usize>();
    let all = [
        sum(|it| it.falls),
        sum(|it| it.tunnels),
        sum(|it| it.stops),
        sum(|it| it.meetings),
        sum(|it| it.rests),
        sum(|it| it.visits),
        sum(|it| it.swallowed),
        sum(|it| it.ridden),
        // The first one is no new one.
        sum(|it| it.rounds.saturating_sub(1)),
    ];
    assert!(all.iter().all(|times| *times > 0), "{seen:#?}");
}

/// Any number of computers with the keys of everybody on one table. Each sits at another seat, draws at
/// its own speed, and presses its own keys.
fn play_at_a_table<const COUNT: usize>(seed: u64) -> Seen {
    let table = Table::set_for(COUNT, 5);
    let mut computers = one_has_played_alone::<COUNT>(seed);
    for (who, app) in computers.iter_mut().enumerate() {
        let mut party = app.world_mut().resource_mut::<Party>();
        party.sit_at(table.clone(), who, seed);
    }
    let mut rng = fastrand::Rng::with_seed(seed);
    let mut sums = HashMap::<u32, (u64, usize)>::new();
    let (mut seen, mut before) = (Seen::default(), [0; 9]);
    for _ in 0..60 * 170 {
        for app in &mut computers {
            press_at_random(app, &mut rng);
            app.update();
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().clear();
            world.resource_mut::<ButtonInput<MouseButton>>().clear();
            assert_eq!(world.resource::<Run>().players(), COUNT);
            let steps = world.resource::<Party>().steps();
            if steps.is_multiple_of(4) {
                let sum = add_up(world);
                let (first, times) = sums.entry(steps).or_insert((sum, 0));
                *times += 1;
                let now = look(world);
                assert_eq!(
                    *first, sum,
                    "seed {seed}, {COUNT} of them, step {steps}, {now:?}"
                );
            }
        }
        let now = look(computers[0].world());
        seen.count(before, now);
        before = now;
    }
    let compared = sums.values().filter(|(_, times)| *times >= COUNT).count();
    assert!(compared > 600, "seed {seed}: {compared} compared");
    seen
}

#[test]
fn three_and_four_stay_in_the_same_world_as_well() {
    let players: Vec<_> = (0..4)
        .map(|seed| {
            std::thread::spawn(move || match seed % 2 {
                0 => play_at_a_table::<3>(seed),
                _ => play_at_a_table::<4>(seed),
            })
        })
        .collect();
    let seen: Vec<Seen> = players.into_iter().map(|it| it.join().unwrap()).collect();
    let sum = |of: fn(&Seen) -> usize| seen.iter().map(of).sum::<usize>();
    let all = [
        sum(|it| it.falls),
        sum(|it| it.tunnels),
        sum(|it| it.stops),
        sum(|it| it.meetings),
        sum(|it| it.rests),
        sum(|it| it.swallowed),
        sum(|it| it.ridden),
    ];
    assert!(all.iter().all(|times| *times > 0), "{seen:#?}");
}

/// A round that has begun, in which only the first one presses anything.
fn among(players: usize) -> App {
    let mut app = computer(SMOOTH);
    let table = Table::set_for(players, 2).with_nobody_else();
    let mut party = app.world_mut().resource_mut::<Party>();
    party.sit_at(table, 0, 5);
    (0..20).for_each(|_| app.update());
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Enter);
    (0..60).for_each(|_| app.update());
    let screen = app.world().resource::<State<Screen>>().get();
    assert_eq!(*screen, Screen::Playing);
    app
}

#[test]
fn the_one_under_the_pointer_is_pulled_up() {
    let mut app = among(4);
    let world = app.world_mut();
    let places = [(1.5, 5.0), (1.5, 6.2), (2.7, 5.0), (2.7, 6.2)];
    let mut players = world.query::<(&Player, &mut Pos)>();
    for (player, mut pos) in players.iter_mut(world) {
        let (x, y) = places[player.who];
        *pos = Pos::new(x, y, FLOOR);
    }
    let mut run = world.resource_mut::<Run>();
    // Before the first coal there is nothing else to do.
    run.fire = Fire::burning(50.0);
    run.tally.coal_burnt = 1;
    for who in 1..4 {
        run.turn_to(who);
        run.fall(Ending::Frozen);
    }
    run.turn_to(0);
    assert_eq!(run.ending, None, "one still stands");
    let at = Vec2::new(places[2].0, places[2].1);
    world.insert_resource(Cursor::at(project(at, FLOOR + 9.0)));
    (0..6).for_each(|_| app.update());
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.press(MouseButton::Left);
    (0..120).for_each(|_| app.update());
    let run = app.world().resource::<Run>();
    let lie = [1, 2, 3].map(|who| run.person(who).unwrap().fallen.is_some());
    assert_eq!(lie, [true, false, true]);
}

/// With more than two it is not enough to say that somebody rests.
#[test]
fn everybody_who_sits_down_is_heard_of_and_whom_time_waits_for() {
    let mut app = among(4);
    app.insert_resource(Opening::default());
    let mut run = app.world_mut().resource_mut::<Run>();
    run.for_each(|run| run.me.lessons = 0);
    run.fire.fuel = 50.0;
    run.fire.awake = 60.0;
    run.journey = Journey::Leg {
        to: Stop::Halt,
        left: 33.0,
    };
    let names = [0, 1, 2, 3].map(|who| run.name(who));
    (0..10).for_each(|_| app.update());
    let mut sits_down = |who: usize| {
        let world = app.world_mut();
        world.resource_mut::<Messages<Say>>().clear();
        let mut players = world.query::<&mut Player>();
        let mut player = players.iter_mut(world).find(|it| it.who == who);
        player.as_mut().unwrap().is_resting = true;
        app.update();
        let said = app.world().resource::<Messages<Say>>();
        let mut said = said.iter_current_update_messages();
        said.next().map(|say| say.line.clone())
    };
    let first = format!("The {} rests. Sit down at the route table too.", names[1]);
    assert_eq!(sits_down(1), Some(first));
    let second = "Two of four rest. Sit down at the route table too.";
    assert_eq!(sits_down(2).as_deref(), Some(second));
    let third = format!("Time runs faster once the {} rests too.", names[3]);
    assert_eq!(sits_down(0), Some(third));
    assert_eq!(sits_down(3), None);
    assert!(app.world().resource::<Run>().is_resting);
}

#[test]
fn a_round_begins_with_as_many_as_there_are() {
    for players in 1..=SEATS {
        let mut app = among(players);
        let world = app.world_mut();
        let mut people = world.query::<(&Player, &Pos)>();
        let mut people: Vec<_> = people
            .iter(world)
            .map(|(it, at)| (it.who, at.tile))
            .collect();
        people.sort_by_key(|(who, _)| *who);
        let run = world.resource::<Run>();
        let seats: Vec<usize> = run.taken().collect();
        assert_eq!(seats, (0..players).collect::<Vec<_>>());
        assert_eq!(
            people.iter().map(|(who, _)| *who).collect::<Vec<_>>(),
            seats
        );
        for (index, (_, at)) in people.iter().enumerate() {
            assert!(
                people[..index]
                    .iter()
                    .all(|(_, other)| other.distance(*at) > 0.8)
            );
        }
        let mut skins: Vec<Skin> = run.skins().into_iter().flatten().collect();
        skins.push(run.driver);
        for (index, skin) in skins.iter().enumerate() {
            assert!(!skins[..index].contains(skin), "five different people");
        }
    }
}

/// The one who carries it has no way of seeing it, and the other one strikes it off.
#[test]
fn a_friend_strikes_off_what_sits_on_somebodys_back() {
    let mut pair = Pair::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.2), FLOOR, true);
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        let turn = run.turn();
        run.turn_to(0);
        run.saddle();
        run.turn_to(turn);
    });
    pair.wait(4.5);
    let mut is_seen = pair.computers.iter_mut().map(|app| {
        let world = app.world_mut();
        let mut backs = world.query_filtered::<&Visibility, With<OnBack>>();
        *backs.single(world).unwrap() != Visibility::Hidden
    });
    let is_seen = [is_seen.next().unwrap(), is_seen.next().unwrap()];
    assert_eq!(is_seen, [false, true]);
    let world = pair.computers[1].world_mut();
    let to = project(Vec2::new(1.5, 5.0), FLOOR + 9.0);
    world.insert_resource(Cursor::at(to));
    pair.wait(0.1);
    let world = pair.computers[1].world_mut();
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    pair.wait(0.3);
    assert!(pair.run(0).me.rider.is_none());
    assert!(pair.are_together());
}

#[test]
fn a_blow_is_only_felt_by_the_one_it_hits() {
    let mut pair = Pair::playing();
    pair.put(0, Vec2::new(1.5, 2.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.5), FLOOR, true);
    pair.both(|world| {
        let other = new_stranger(Breed::Walker, true).hunt_at_once();
        let at = Vec2::new(1.5, 7.5);
        spawn_stranger(&mut world.commands(), &Art::blank(), at, FLOOR, other);
        world.flush();
    });
    let mut felt = [false; 2];
    for _ in 0..90 {
        pair.tick();
        for (felt, app) in felt.iter_mut().zip(&pair.computers) {
            *felt |= app.world().resource::<Effects>().blow != Vec2::ZERO;
        }
    }
    assert_eq!(felt, [false, true]);
}

#[test]
fn whoever_falls_is_pulled_up_by_the_other_one() {
    let mut pair = Pair::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.2), FLOOR, true);
    let fall = |world: &mut World, who: usize| {
        let mut run = world.resource_mut::<Run>();
        let turn = run.turn();
        run.turn_to(who);
        run.fall(Ending::Frozen);
        run.turn_to(turn);
    };
    pair.both(|world| fall(world, 0));
    pair.wait(1.0);
    assert!(pair.run(0).me.fallen.is_some() && pair.run(0).ending.is_none());
    assert!(!pair.run(1).waits_for_mate());
    let whole = pair.run(1).me.warmth;
    pair.work(1, Vec2::new(1.5, 5.0), FLOOR, 2.0);
    assert!(pair.run(0).me.fallen.is_none(), "on their feet again");
    assert!(pair.run(0).me.warmth > 20.0);
    assert!(pair.run(1).me.warmth < whole, "it costs something");
    // With nobody left it is over for both.
    pair.both(|world| fall(world, 0));
    pair.wait(0.5);
    pair.both(|world| fall(world, 1));
    pair.wait(2.5);
    assert_eq!(pair.screen(), Screen::Over);
    pair.tap(0, KeyCode::Enter);
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Playing);
    assert!(pair.are_together());
}

#[test]
fn whoever_wakes_on_the_sickbed_is_still_the_same_one_and_can_do_it_once_a_stop() {
    let mut pair = Pair::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(8.0, 7.5), 0.0, false);
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        while run.win_car().is_some() {}
        run.for_each(|run| run.me.got_up = true);
        let mut players = world.query::<&mut Player>();
        let falls = players.iter_mut(world).find(|player| player.who == 1);
        falls.unwrap().wakes = true;
    });
    pair.tick();
    let mut things = pair.run(0).belongings.iter();
    let bed = things.find(|thing| thing.kind == Kind::Sickbed);
    let bed = bed.unwrap().tile();
    pair.both(|world| {
        let mut players = world.query::<(&Player, &Pos)>();
        for (player, at) in players.iter(world) {
            let is_there = player.aboard && at.tile.distance(bed) < 3.0;
            assert_eq!(is_there, player.who == 1);
        }
        assert_eq!(players.iter(world).map(|it| it.0.who).sum::<usize>(), 1);
        let mut run = world.resource_mut::<Run>();
        let to = run.forks[0].stop;
        run.depart(to);
        run.for_each(|run| assert!(!run.me.got_up));
    });
}

/// One second of the line is one second of the clock, and the ride has to get much shorter all the same.
#[test]
fn a_ride_passes_fast_only_while_both_rest_also_on_a_slow_line() {
    let mut pair = Pair::meet(3, 4, 8, [SMOOTH; 2].map(computer));
    pair.wait(0.5);
    pair.tap(1, KeyCode::Digit2);
    pair.wait(0.5);
    let sit_down = |pair: &mut Pair, who: &[usize]| {
        // The notes of the two are not in the same step here.
        while pair
            .computers
            .each_ref()
            .map(|app| app.world().resource::<Party>().steps())
            .windows(2)
            .any(|steps| steps[0] != steps[1])
        {
            pair.tick();
        }
        pair.both(|world| {
            let mut players = world.query::<&mut Player>();
            for mut player in players.iter_mut(world) {
                player.is_resting = who.contains(&player.who);
            }
            let mut run = world.resource_mut::<Run>();
            run.for_each(|run| run.me.lessons = 0);
            run.fire.fuel = 50.0;
            run.fire.awake = 60.0;
            run.journey = Journey::Leg {
                to: crate::stops::Stop::Post,
                left: 33.0,
            };
        });
    };
    let passes = |pair: &mut Pair| {
        let left = |pair: &Pair| match pair.run(0).journey {
            Journey::Leg { left, .. } => left,
            _ => 0.0,
        };
        let before = left(pair);
        pair.wait(1.0);
        before - left(pair)
    };
    sit_down(&mut pair, &[1]);
    let alone = passes(&mut pair);
    assert!((0.5..1.5).contains(&alone), "{alone}");
    sit_down(&mut pair, &[0, 1]);
    let both = passes(&mut pair);
    assert!(both > 6.0, "{both}");
    pair.tap(0, KeyCode::KeyW);
    pair.wait(0.3);
    assert!(!pair.run(1).is_resting, "one who gets up is enough");
    assert!(pair.are_together());
}

/// The one who sits down last still has the button down when time begins to run.
#[test]
fn both_sit_down_with_a_click_and_stay_there() {
    let mut pair = Pair::playing();
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire = crate::fire::Fire::burning(50.0);
        run.journey = Journey::Leg {
            to: crate::stops::Stop::Post,
            left: 33.0,
        };
    });
    pair.put(0, Vec2::new(2.6, 1.6), FLOOR, true);
    pair.put(1, Vec2::new(2.6, 2.4), FLOOR, true);
    pair.wait(1.0);
    let table = crate::train::FIXTURES.iter();
    let table = table
        .filter(|it| it.action == Some(crate::interact::Action::RouteTable))
        .map(|it| it.at.tile)
        .next();
    for who in [1, 0] {
        pair.work(who, table.unwrap(), FLOOR, 0.4);
    }
    assert!(pair.run(0).is_resting && pair.run(1).is_resting);
}

#[test]
fn the_lever_waits_for_the_other_one_and_coal_in_either_bag_is_coal() {
    let mut pair = Pair::playing();
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        run.journey = Journey::Docked(crate::stops::Stop::Post);
        (run.coal, run.wood) = (0, 0);
        run.fire.fuel = 30.0;
        run.for_each(|run| {
            if run.turn() == 1 {
                run.me.bag = vec![Loot::Coal; 4];
            }
        });
    });
    let lever = Vec2::new(3.6, 1.5);
    pair.put(0, Vec2::new(2.5, 2.5), FLOOR, true);
    pair.put(1, Vec2::new(8.0, 7.5), 0.0, false);
    pair.clear_the_deck();
    pair.wait(0.2);
    assert!(!pair.run(0).is_out_of_coal, "the other one has some");
    pair.work(0, lever, FLOOR, 1.5);
    assert!(pair.run(0).is_docked(), "nobody is left behind");
    pair.put(1, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.wait(0.2);
    pair.work(0, lever, FLOOR, 1.5);
    assert!(!pair.run(0).is_docked() && !pair.run(1).is_docked());
    assert_eq!(pair.run(1).me.bag.len(), 4, "it is not taken from a friend");
    assert!(pair.are_together());
}

#[test]
fn each_has_their_own_warmth_and_bag_and_both_have_the_same_stores() {
    let mut pair = Pair::playing();
    pair.both(|world| {
        world.resource_mut::<Run>().journey = Journey::Docked(crate::stops::Stop::Post)
    });
    pair.put(0, Vec2::new(8.0, 7.5), 0.0, false);
    pair.put(1, Vec2::new(2.0, 4.0), FLOOR, true);
    pair.clear_the_deck();
    pair.wait(3.0);
    let [cold, warm] = [0, 1].map(|who| pair.run(who).me.warmth);
    assert!(cold < warm - 2.0, "{cold} {warm}");
    let mate = pair.run(1).person(0).unwrap().warmth;
    assert_eq!(cold, mate, "and each computer knows about both");
    assert!(pair.run(1).waits_for_mate());
    let coal = pair.run(1).coal;
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        run.for_each(|run| {
            if run.turn() == 0 {
                run.me.bag = vec![Loot::Coal; 3];
            }
        });
    });
    pair.wait(0.5);
    assert_eq!((pair.run(0).me.bag.len(), pair.run(1).me.bag.len()), (3, 0));
    assert_eq!(pair.run(1).coal, coal);
    pair.put(0, Vec2::new(TRAIN_WIDTH - 0.6, 7.4), FLOOR, true);
    pair.wait(0.2);
    assert_eq!(pair.run(1).coal, coal, "a bag does not empty itself");
    pair.work(0, Vec2::new(3.5, 8.5), FLOOR, 0.8);
    pair.wait(0.3);
    assert_eq!((pair.run(0).coal, pair.run(1).coal), (coal + 3, coal + 3));
}

#[test]
fn a_lesson_waits_until_both_have_their_hands_free() {
    let mut pair = Pair::playing();
    pair.clear_the_deck();
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire.fuel = 50.0;
        run.trips = 1;
        run.rival = Rival::new(run.legacy).resting();
        run.win_lesson();
        run.journey = Journey::Leg {
            to: Stop::Post,
            left: 40.0,
        };
        let mut players = world.query_filtered::<&mut Player, Allow<Away>>();
        for mut player in players.iter_mut(world) {
            player.leap = None;
            player.placing = (player.who == 1).then(|| Placing::new(What::Plan(Kind::Workbench)));
        }
    });
    pair.wait(3.0);
    assert_eq!([pair.page(0), pair.page(1)], [None; 2]);
    pair.both(|world| {
        let mut players = world.query_filtered::<&mut Player, Allow<Away>>();
        for mut player in players.iter_mut(world) {
            player.placing = None;
        }
    });
    pair.wait(2.0);
    assert_eq!([pair.page(0), pair.page(1)], [Some(MenuKind::Learn); 2]);
}

#[test]
fn a_page_is_for_one_and_the_world_waits_for_both() {
    let mut pair = Pair::playing();
    let hour = |pair: &Pair| match pair.run(0).journey {
        Journey::Leg { left, .. } => left,
        _ => 0.0,
    };
    pair.tap(0, KeyCode::Escape);
    assert_eq!(
        [0, 1].map(|who| pair.page(who)),
        [Some(MenuKind::Pause), None]
    );
    let before = hour(&pair);
    pair.wait(1.0);
    assert!(hour(&pair) < before, "the other one goes on");
    pair.tap(1, KeyCode::Escape);
    let before = hour(&pair);
    pair.wait(1.0);
    assert_eq!(hour(&pair), before);
    pair.tap(0, KeyCode::Escape);
    pair.wait(1.0);
    assert!(hour(&pair) < before);
}

/// The one who reads on is not disturbed by the one who has chosen, and the world waits only for both.
#[test]
fn each_takes_a_card_of_their_own() {
    let mut pair = Pair::playing();
    pair.clear_the_deck();
    pair.both(|world| world.resource_mut::<Run>().win_lesson());
    for _ in 0..60 * 20 {
        pair.tick();
        if [0, 1].map(|who| pair.page(who)) == [Some(MenuKind::Learn); 2] {
            break;
        }
    }
    let left = |pair: &Pair| match pair.run(0).journey {
        Journey::Leg { left, .. } => left,
        _ => 0.0,
    };
    let before = left(&pair);
    pair.wait(1.0);
    assert_eq!(left(&pair), before, "both read");
    let cards = pair.run(1).me.cards.clone();
    pair.tap(0, KeyCode::Digit1);
    pair.wait(0.5);
    assert_eq!(
        [0, 1].map(|who| pair.page(who)),
        [None, Some(MenuKind::Learn)]
    );
    assert!(left(&pair) < before, "one of them goes on");
    assert_eq!([0, 1].map(|who| pair.run(who).me.lessons), [0, 1]);
    assert!(pair.run(1).me.cards.len() == 3 && cards.len() == 3);
    pair.tap(1, KeyCode::Digit1);
    pair.wait(1.5);
    assert_eq!([0, 1].map(|who| pair.run(who).me.lessons), [0, 0]);
    assert_eq!(pair.page(1), None);
    assert!(pair.are_together());
}

/// A skill is only good for whoever has learnt it, also when both computers know about it.
#[test]
fn a_kill_warms_the_one_who_did_it_and_knows_how() {
    for (killer, gets_warm) in [(0, true), (1, false)] {
        let mut pair = Pair::playing();
        pair.clear_the_deck();
        pair.both(|world| {
            let mut run = world.resource_mut::<Run>();
            run.for_each(|run| run.me.warmth = 50.0);
            run.turn_to(0);
            run.me.perks.push(Perk::Blood);
            let other = new_stranger(Breed::Crawler, true).hunt_at_once();
            let at = Vec2::new(1.5, 5.0);
            spawn_stranger(&mut world.commands(), &Art::blank(), at, FLOOR, other);
            world.flush();
            let mut strangers = world.query::<&mut Stranger>();
            let mut other = strangers.single_mut(world).unwrap();
            other.hurt(100.0, Vec2::X, true, Some(killer));
        });
        pair.wait(1.0);
        // The car warms both of them alike.
        let [first, second] = [0, 1].map(|who| pair.run(who).me.warmth);
        let more = if gets_warm { 6.0 } else { 0.0 };
        assert!((first - second - more).abs() < 0.1, "{first} {second}");
        assert!(pair.are_together());
    }
}

/// Somebody is over there when the tracks split, and the other one at home.
#[test]
fn the_other_train_takes_nobody_whose_friend_is_at_home() {
    let mut pair = Pair::playing();
    pair.both(|world| world.resource_mut::<Run>().rival.is_called = true);
    pair.wait(6.0);
    assert!(pair.run(0).rival.is_beside());
    pair.clear_the_deck();
    pair.put(1, Vec2::new(8.0, 4.5), FLOOR, false);
    pair.both(|world| world.resource_mut::<Run>().rival.phase = Some(Phase::Beside(0.2)));
    pair.wait(1.0);
    assert_eq!(pair.run(0).ending, None);
    assert_eq!(pair.run(1).me.fallen, Some(Ending::CarriedOff));
    assert!(!pair.run(0).waits_for_mate(), "at the door");
}

#[test]
fn whoever_joins_can_hang_up_as_long_as_nobody_answers() {
    let mut guest = computer(SMOOTH);
    guest.add_systems(Update, use_telephone.before(crate::party::keep_in_touch));
    (0..5).for_each(|_| guest.update());
    let (link, _notes, _tell) = Link::loose();
    let world = guest.world_mut();
    world.resource_mut::<Party>().call(1, link);
    world.resource_mut::<Menu>().open(MenuKind::Call);
    (0..20).for_each(|_| guest.update());
    assert_eq!(
        guest.world().resource::<Menu>().kind,
        Some(MenuKind::Call),
        "the page stays"
    );
    let mut keys = guest.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.press(KeyCode::Enter);
    (0..5).for_each(|_| guest.update());
    assert!(guest.world().resource::<Party>().is_alone());
}

#[test]
fn nobody_goes_on_with_somebody_who_says_what_the_game_never_says() {
    let mut pair = Pair::playing();
    pair.ends[0].1.send(News::Note(Note::Ping)).unwrap();
    pair.tick();
    assert!(!pair.computers[0].world().resource::<Party>().is_together());
}

#[test]
fn nobody_drives_off_in_the_step_in_which_the_other_one_goes_out() {
    let mut pair = Pair::playing();
    pair.both(|world| {
        world.resource_mut::<Run>().journey = Journey::Docked(crate::stops::Stop::Post);
    });
    pair.clear_the_deck();
    pair.put(0, Vec2::new(TRAIN_WIDTH - 0.8, 7.2), FLOOR, true);
    pair.wait(0.5);
    let is_aboard = |pair: &mut Pair| {
        let world = pair.computers[1].world_mut();
        let mut players = world.query::<&Player>();
        players.iter(world).all(|player| player.aboard)
    };
    let door = Vec2::new(TRAIN_WIDTH, crate::train::DOOR_Y);
    let world = pair.computers[0].world_mut();
    world.insert_resource(Cursor::at(project(door, FLOOR + 9.0)));
    pair.wait(0.1);
    let mut buttons = pair.computers[0]
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>();
    buttons.press(MouseButton::Left);
    let mut ticks = 0;
    while is_aboard(&mut pair) {
        pair.tick();
        ticks += 1;
        assert!(ticks < 60, "nobody went out");
    }
    assert!(pair.run(1).waits_for_mate());
}

#[test]
fn two_different_worlds_do_not_go_on() {
    let mut pair = Pair::playing();
    pair.wait(3.0);
    assert!(pair.are_together());
    pair.computers[1].world_mut().resource_mut::<Run>().coal += 1;
    pair.wait(3.0);
    for app in &pair.computers {
        let party = app.world().resource::<Party>();
        assert!(!party.is_together());
        assert!(
            party.news().contains("no longer the same"),
            "{}",
            party.news()
        );
    }
}

#[test]
fn when_the_other_one_leaves_one_goes_on_alone_with_what_one_had() {
    let mut computers = [SMOOTH; 2].map(computer);
    let own = Legacy {
        rounds: 4,
        ..default()
    };
    let world = computers[1].world_mut();
    world.resource_mut::<Run>().legacy = own;
    world.resource_mut::<Opening>().seen = false;
    let mut pair = Pair::meet(9, 0, 4, computers);
    pair.wait(0.2);
    pair.tap(0, KeyCode::Enter);
    pair.wait(1.5);
    assert_eq!(pair.screen(), Screen::Playing);
    assert_eq!(pair.run(1).legacy, Legacy::default());
    let gone = format!("The {} has left.", pair.run(1).name(0));
    pair.ends[1].1.send(News::Gone(None)).unwrap();
    let app = &mut pair.computers[1];
    (0..20).for_each(|_| app.update());
    let world = app.world_mut();
    assert_eq!(*world.resource::<State<Screen>>().get(), Screen::Title);
    assert_eq!(world.resource::<Party>().news(), gone);
    let run = world.resource::<Run>();
    assert_eq!((run.players(), run.legacy), (1, own));
    assert!(!world.resource::<Opening>().seen);
    assert_eq!(world.query::<&Player>().iter(world).count(), 1);
}

/// Both do something at the places that only one stop has, with whoever lives there around them.
#[test]
fn what_single_stops_have_happens_on_both_computers() {
    for stop in [Stop::Signals, Stop::Lake, Stop::Express, Stop::Village] {
        let mut pair = Pair::playing();
        pair.both(|world| {
            let mut run = world.resource_mut::<Run>();
            run.trips = 5;
            run.for_each(|run| run.me.lessons = 0);
            run.tries.is_unhurt = true;
            run.journey = Journey::Leg {
                to: stop,
                left: 9.0,
            };
            run.for_each(|run| run.me.bag = vec![Loot::Coal; 10]);
        });
        pair.wait(14.0);
        let mut at = Vec2::new(16.5, 7.5);
        pair.both(|world| {
            let mut options = world.query::<(&Action, &Pos)>();
            let mut options = options.iter(world);
            let found = options.find(|(it, _)| matches!(it, Action::Mains | Action::Bell));
            at = found.map_or(at, |(_, there)| there.tile);
        });
        pair.put(0, at + Vec2::new(0.0, 1.0), 0.0, false);
        pair.put(1, at + Vec2::new(-3.0, 1.0), 0.0, false);
        pair.work(0, at, 0.0, 1.5);
        pair.wait(12.0);
        assert!(pair.are_together(), "{stop:?}");
    }
}

/// One stands in the dark under the roof and takes the core, while the other one sees it from the train.
#[test]
fn one_takes_the_core_and_the_other_one_sees_the_same_world() {
    let mut pair = Pair::playing();
    pair.both(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.0);
        run.journey = Journey::Leg {
            to: Stop::Station,
            left: 12.0,
        };
    });
    pair.wait(14.0);
    assert_eq!(pair.run(0).journey, Journey::Docked(Stop::Station));
    let core = MAP_CORNER.as_vec2() + PIT_AT;
    pair.put(1, Vec2::new(2.0, 5.0), FLOOR, true);
    pair.put(0, core + Vec2::new(-1.6, 0.5), 0.0, false);
    pair.work(0, core, 0.0, 3.0);
    for who in [0, 1] {
        assert!(format!("{:?}", pair.run(who).station).contains("Carried(0)"));
    }
    pair.keys(0).press(KeyCode::KeyA);
    pair.wait(4.0);
    assert!(pair.are_together(), "they turn round");
    pair.wait(8.0);
    assert!(pair.are_together(), "and more of them come");
}
