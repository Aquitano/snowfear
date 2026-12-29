//! Several computers in one process, and lines between them on which everything takes a while.

use std::{collections::HashMap, collections::VecDeque, time::Duration};

use bevy::prelude::*;
use tokio::sync::mpsc::{Sender, UnboundedReceiver, error::TryRecvError};

use super::computer;
use crate::{
    art::{Art, models::FLOOR, trim::Trim},
    choices::Choice,
    controls::Deeds,
    effects::{Banner, Effects, Say},
    feed::{Flying, Lands},
    fire::Fire,
    furnish::{Placing, What},
    ground::Ground,
    hud::routes::Words,
    interact::Action,
    intro::Opening,
    iso::{Pos, project},
    journey::Motion,
    learn::{Card, Perk, Recipe},
    legacy::Legacy,
    link::{Link, News, Note, Why},
    lying_fire::LyingFire,
    menu::{Menu, MenuKind, Mouse},
    mouse::Cursor,
    own::Own,
    party::{Party, add_up, use_telephone},
    player::Player,
    rider::OnBack,
    rival::{Phase, Rival},
    route_table::{self, ShownTable, Way},
    run::{Ending, Journey, Loot, Person, Run, SEATS, Screen, Socket},
    station::{PIT_AT, Works},
    steps::Picture,
    stops::{BossKind, Land, MAP_CORNER, Stop},
    strangers::{Breed, Stranger, new_stranger, spawn_stranger},
    train::{DOOR_Y, Kind, Place, TRAIN_WIDTH, car_start},
    trophies::{Achievement, Outfit, Trophies, Wear},
    turns::{self, Away, Others},
    upgrades::Upgrade,
    visitors::Near,
    wardrobe::Skin,
};

const SMOOTH: Duration = Duration::from_micros(16_667);

/// Computers in one process with a line from each guest to the host. The first one is the host.
struct Group {
    computers: Vec<App>,
    ends: Vec<End>,
    rng: fastrand::Rng,
    ticks: usize,
    lines: usize,
}

type Ticks = usize;

/// The other side of what a computer has for its line, or its lines.
struct End {
    notes: UnboundedReceiver<(usize, Note)>,
    tell: Sender<News>,
    /// The number that the host gives the line of this guest, and nothing if it has none.
    line: Option<usize>,
    /// Notes on their way to this guest and from them, and the tick at which they get there.
    down: VecDeque<(Ticks, Note)>,
    up: VecDeque<(Ticks, Note)>,
    /// The longest that a note takes.
    slowest: Ticks,
}

impl End {
    fn new(link: (UnboundedReceiver<(usize, Note)>, Sender<News>)) -> Self {
        Self {
            notes: link.0,
            tell: link.1,
            line: None,
            down: default(),
            up: default(),
            slowest: 0,
        }
    }

    fn says(&self, news: News) {
        // Whoever has hung up hears nothing any more.
        let _ = self.tell.try_send(news);
    }
}

/// The time there and back for which the host counts so many steps with one guest.
fn way_for(delay: u32) -> Duration {
    Duration::from_secs_f32((delay as f32 - 2.5) / 30.0)
}

impl Group {
    /// Nobody has called anybody yet.
    fn apart(seed: u64, mut computers: Vec<App>) -> Self {
        let ends = computers.iter_mut().enumerate().map(|(who, app)| {
            let (link, notes, tell) = Link::loose();
            let mut party = app.world_mut().resource_mut::<Party>();
            if who == 0 {
                party.open(link, seed);
            }
            End::new((notes, tell))
        });
        Self {
            ends: ends.collect(),
            computers,
            rng: fastrand::Rng::with_seed(seed),
            ticks: 0,
            lines: 0,
        }
    }

    /// Two are playing when a third one calls.
    fn with_one_at_the_door() -> Self {
        let mut group = Self::apart(7, [SMOOTH; 3].map(computer).into());
        group.join(1, 0, way_for(4));
        group.wait(0.5);
        group.set_off();
        group.wait(1.0);
        group.join(2, 0, way_for(4));
        group
    }

    /// Whatever they did before, from here on all have the same world.
    fn meet(
        seed: u64,
        slowest: usize,
        delay: u32,
        computers: impl IntoIterator<Item = App>,
    ) -> Self {
        let mut group = Self::apart(seed, computers.into_iter().collect());
        for who in 1..group.computers.len() {
            group.join(who, slowest, way_for(delay));
        }
        group
    }

    /// This one calls the host, who has measured this way.
    fn join(&mut self, who: usize, slowest: usize, way: Duration) {
        let (link, notes, tell) = Link::loose();
        // The page to call from is behind the title, and it stays until somebody answers.
        let app = &mut self.computers[who];
        let mut screen = app.world_mut().resource_mut::<NextState<Screen>>();
        screen.set(Screen::Title);
        app.update();
        app.world_mut().resource_mut::<Menu>().open(MenuKind::Call);
        app.world_mut().resource_mut::<Party>().call(link);
        self.lines += 1;
        self.ends[who] = End {
            line: Some(self.lines),
            slowest,
            ..End::new((notes, tell))
        };
        let progress = app.world().resource::<Run>().legacy.progress;
        self.ends[0].says(News::Here(self.lines, way, progress));
    }

    /// This one closes the window, or hangs up.
    fn hang_up(&mut self, who: usize) {
        let mut party = self.computers[who].world_mut().resource_mut::<Party>();
        party.leave("");
    }

    /// Two computers side by side that are always in the same step, in a round that has begun.
    fn playing() -> Self {
        let mut pair = Self::meet(3, 0, 4, [SMOOTH; 2].map(computer));
        pair.wait(0.2);
        pair.tap(1, KeyCode::Digit2);
        pair.wait(0.2);
        pair.on_all(|world| {
            let mut run = world.resource_mut::<Run>();
            run.for_each(|run| run.me.lessons = 0);
        });
        assert_eq!(pair.screen(), Screen::Playing);
        pair
    }

    fn tick(&mut self) {
        self.tick_those(|_| true);
    }

    fn tick_those(&mut self, is_on: impl Fn(&Party) -> bool) {
        self.carry();
        for app in &mut self.computers {
            if !is_on(app.world().resource()) {
                continue;
            }
            app.update();
            let world = app.world_mut();
            world.resource_mut::<ButtonInput<KeyCode>>().clear();
            world.resource_mut::<ButtonInput<MouseButton>>().clear();
        }
    }

    /// Lets those catch up who are some steps behind, so that all of them are in the same one.
    fn level(&mut self) {
        let at = |party: &Party| party.is_together().then(|| (party.number(), party.steps()));
        for _ in 0..200 {
            let all = (0..self.computers.len()).filter_map(|who| at(self.party(who)));
            let first = all.clone().max();
            if all.min() == first {
                return;
            }
            self.tick_those(|party| at(party).is_some_and(|it| Some(it) < first));
        }
        panic!("they do not get to the same step");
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

    /// One of them points at a tile of the floor and holds the key.
    fn work(&mut self, who: usize, at: Vec2, height: f32, seconds: f32) {
        let world = self.computers[who].world_mut();
        world.insert_resource(Cursor::at(project(at, height + 9.0)));
        self.wait(0.1);
        self.keys(who).press(KeyCode::KeyE);
        self.wait(seconds);
        self.keys(who).release(KeyCode::KeyE);
        self.wait(0.1);
    }

    /// Changes something in the world of all of them, in the same step.
    fn on_all(&mut self, mut change: impl FnMut(&mut World)) {
        self.level();
        for app in &mut self.computers {
            change(app.world_mut());
        }
    }

    fn put(&mut self, who: usize, tile: Vec2, height: f32, aboard: bool) {
        self.on_all(|world| {
            let mut players = world.query::<(&mut Player, &mut Pos)>();
            for (mut player, mut pos) in players.iter_mut(world) {
                if player.who == who {
                    player.aboard = aboard;
                    *pos = Pos::at(tile, height);
                }
            }
        });
    }

    fn clear_the_deck(&mut self) {
        self.on_all(|world| {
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

    /// The page in front of this one, on their own computer.
    fn own_page(&mut self, who: usize) -> Option<MenuKind> {
        let world = self.computers[who].world_mut();
        let before = world.resource::<Run>().turn();
        turns::sit_down(world, who);
        let kind = world.resource::<Menu>().kind;
        turns::sit_down(world, before);
        kind
    }

    fn party(&self, who: usize) -> &Party {
        self.computers[who].world().resource()
    }

    fn steps(&self, who: usize) -> u32 {
        self.party(who).steps()
    }

    fn screen(&self) -> Screen {
        let first = self.screen_of(0);
        assert!((0..self.computers.len()).all(|who| self.screen_of(who) == first));
        first
    }

    /// The host clicks on a row of the page.
    fn click(&mut self, row: usize) {
        self.click_as(0, row);
    }

    fn click_as(&mut self, who: usize, row: usize) {
        self.computers[who].insert_resource(Mouse {
            row: Some(row),
            clicked: true,
            ..default()
        });
        self.tick();
        self.computers[who].insert_resource(Mouse::default());
        self.wait(0.6);
    }

    fn release_everything(&mut self) {
        for app in &mut self.computers {
            app.insert_resource(ButtonInput::<KeyCode>::default());
            app.insert_resource(ButtonInput::<MouseButton>::default());
        }
    }

    /// Everybody else keeps still until the host has a round running.
    fn wait_until_playing(&mut self) {
        self.release_everything();
        for _ in 0..60 {
            let has_ended = self.run(0).ending.is_some();
            match self.screen_of(0) {
                Screen::Playing if !has_ended => return,
                Screen::Playing => self.wait(0.5),
                Screen::Title => match self.page(0) {
                    Some(MenuKind::Title | MenuKind::Lands) => self.click(0),
                    _ => self.tap(0, KeyCode::Escape),
                },
                Screen::Over => self.tap(0, KeyCode::Enter),
            }
        }
        panic!("no round has begun");
    }

    /// The host gives up for all.
    fn give_up(&mut self) {
        self.give_up_as(0);
    }

    /// The host begins from the title page.
    fn set_off(&mut self) {
        self.tap(0, KeyCode::Enter);
        self.pick_a_land();
    }

    /// The host has wanted another round, takes the first land, and it begins.
    fn pick_a_land(&mut self) {
        for _ in 0..20 {
            if self.page(0) == Some(MenuKind::Lands) {
                return self.tap(0, KeyCode::Enter);
            }
            self.wait(0.1);
        }
        panic!("nobody asks for a land");
    }

    /// For a guest it is the same as leaving.
    fn give_up_as(&mut self, who: usize) {
        self.release_everything();
        for _ in 0..60 {
            if self.screen_of(who) == Screen::Over || who != 0 && self.party(who).is_alone() {
                // Nobody gets past that page before they have seen it.
                return self.wait(0.8);
            }
            match self.own_page(who) {
                Some(kind @ MenuKind::Pause) => {
                    let rows = kind.choices().iter();
                    let row = rows.clone().position(|it| *it == Choice::GiveUp);
                    self.click_as(who, row.unwrap());
                }
                Some(MenuKind::Learn) => self.click_as(who, 0),
                _ => {
                    self.tap(who, KeyCode::Escape);
                    self.wait(0.4);
                }
            }
        }
        panic!("the round goes on with {:?}", self.own_page(who));
    }

    fn screen_of(&self, who: usize) -> Screen {
        *self.computers[who]
            .world()
            .resource::<State<Screen>>()
            .get()
    }

    fn shows_the_opening(&self, who: usize) -> bool {
        self.computers[who].world().resource::<Opening>().is_on()
    }

    fn are_together(&self) -> bool {
        let mut parties = self.computers.iter();
        parties.all(|app| app.world().resource::<Party>().is_together())
    }

    /// Carries the notes from one to the other. On each line they stay in order but not in time.
    fn carry(&mut self) {
        self.ticks += 1;
        let (hosts, guests) = self.ends.split_at_mut(1);
        let host = &mut hosts[0];
        let has_hung_up = loop {
            match host.notes.try_recv() {
                Ok((line, note)) => {
                    let to = guests.iter_mut().find(|guest| guest.line == Some(line));
                    if let Some(to) = to {
                        let takes = self.rng.usize(0..=to.slowest);
                        to.down.push_back((self.ticks + takes, note));
                    }
                }
                Err(error) => break error == TryRecvError::Disconnected,
            }
        };
        for guest in guests {
            let Some(line) = guest.line else { continue };
            let mut is_over = false;
            loop {
                match guest.notes.try_recv() {
                    Ok((_, note)) => {
                        let takes = self.rng.usize(0..=guest.slowest);
                        guest.up.push_back((self.ticks + takes, note));
                    }
                    Err(error) => {
                        is_over |= error == TryRecvError::Disconnected;
                        break;
                    }
                }
            }
            while let Some((_, note)) = guest.up.pop_front_if(|(at, _)| *at <= self.ticks) {
                host.says(News::Note(line, note));
            }
            // What was said before the end still arrives.
            if is_over && guest.up.is_empty() {
                host.says(News::Lost(line, None));
                guest.line = None;
            }
            while let Some((_, note)) = guest.down.pop_front_if(|(at, _)| *at <= self.ticks) {
                if note == Note::Bye {
                    guest.says(News::Gone(None));
                    guest.line = None;
                } else {
                    guest.says(News::Note(0, note));
                }
            }
            if has_hung_up && guest.down.is_empty() && guest.line.take().is_some() {
                guest.says(News::Gone(None));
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

/// They go to no other stop.
#[derive(Resource)]
struct Always(Stop);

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
    always: Option<Res<Always>>,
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
    // The first one goes to whoever lies there, if there are more than two. `press_at_random` helps.
    if let Some(who) = run
        .taken()
        .find(|who| lies(&run, *who) && !run.is_gone(*who))
        .filter(|_| helps(&run))
    {
        let lying = players.iter().find(|(player, _)| player.who == who);
        let lying = lying.map(|(player, pos)| (player.aboard, *pos));
        let first = players.iter_mut().find(|(player, _)| player.who == 0);
        if let Some(((mut helper, mut pos), (aboard, at))) = first.zip(lying)
            && (helper.aboard != aboard || pos.tile.distance(at.tile) > 1.5)
        {
            (helper.aboard, helper.leap, helper.placing) = (aboard, None, None);
            *pos = Pos {
                tile: at.tile + Vec2::Y * 0.9,
                ..at
            };
            menu.kind = None;
            others.all().for_each(|place| place.menu.kind = None);
        }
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
        // Two of them build better wheels, with what suddenly lies in the stores.
        (Journey::Docked(_), _) if stays.0 == 60 * 8 => {
            (run.wood, run.scrap) = (run.wood.max(40), run.scrap.max(40));
            for (mut player, mut pos) in &mut players {
                if player.who < 2 {
                    (player.aboard, player.leap, player.placing) = (false, None, None);
                    let offset = Vec2::new(1.25, player.who as f32 - 0.5);
                    *pos = Pos::at(Upgrade::Wheels.place(1).tile + offset, 0.0);
                }
            }
            menu.kind = None;
            others.all().for_each(|place| place.menu.kind = None);
        }
        (Journey::Docked(_), _) if stays.0 > 60 * 14 => {
            for (mut player, mut pos) in &mut players {
                (player.aboard, player.leap) = (true, None);
                // In the newest car, which still thaws.
                let along = car_start(run.cars_open - 1) + 1.0;
                let place = UVec2::new(player.who as u32 % 2, player.who as u32 / 2).as_vec2();
                *pos = Pos::new(1.5 + place.x, along + place.y, FLOOR);
            }
            run.for_each(|run| (run.me.fallen, run.me.is_gone) = (None, false));
            let to = always.map_or(run.forks[0].stop, |it| it.0);
            run.tries.wants_fire = true;
            run.depart(to);
            // Nobody rests with one of these around, so not on every ride.
            if run.trips % 2 == 1 {
                run.tries.wants_throat = true;
                motion.meet_a_tunnel();
                // The first of the two, whoever sits at this computer.
                run.on_turn_of(0, Run::saddle);
            } else {
                // Every other ride is one with the other train.
                run.rival.is_called = true;
            }
        }
        _ => {}
    }
    stays.0 = if was_docked { stays.0 + 1 } else { 0 };
}

/// Who has thrown something into the upgrade that is being built.
#[derive(Resource, Default)]
struct Payers {
    who: Vec<usize>,
    /// How far everything is built.
    levels: u8,
    /// Upgrades that more than one of them has paid for.
    shared: usize,
}

fn count_payers(run: Res<Run>, flying: Query<&Flying>, mut payers: ResMut<Payers>) {
    let levels = run.upgrade_level.iter().sum();
    let before = std::mem::replace(&mut payers.levels, levels);
    if levels > before && payers.who.len() > 1 {
        payers.shared += 1;
    }
    if levels != before {
        payers.who.clear();
    }
    for piece in &flying {
        if let Lands::In(Socket::Upgrade(..)) = piece.lands
            && let Some(who) = piece.by.filter(|who| !payers.who.contains(who))
        {
            payers.who.push(who);
        }
    }
}

fn lies(run: &Run, who: usize) -> bool {
    run.person(who).is_some_and(|it| it.fallen.is_some())
}

/// Whether the first one is there for the others.
fn helps(run: &Run) -> bool {
    run.players() > 2 && !lies(run, 0) && run.ending.is_none()
}

fn press_at_random(app: &mut App, rng: &mut fastrand::Rng) {
    use KeyCode::*;
    const KEYS: [KeyCode; 27] = [
        KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyW, KeyA, KeyS, KeyD, KeyE, KeyE, KeyE,
        KeyE, KeyQ, Enter, Space, KeyF, Tab, KeyR, KeyH, Digit1, Digit2, Digit3, Escape,
    ];
    const BUTTONS: [MouseButton; 4] = [
        MouseButton::Left,
        MouseButton::Left,
        MouseButton::Left,
        MouseButton::Right,
    ];
    let world = app.world_mut();
    let run = world.resource::<Run>();
    let own = world.resource::<crate::own::Own>();
    let mut others = own.others.iter();
    let lying = others.find(|(who, _)| lies(run, *who) && !run.is_gone(*who));
    let lying = lying.filter(|_| helps(run) && own.player.who == 0);
    if let Some((_, at)) = lying.copied() {
        world.insert_resource(Cursor::at(project(at.tile, at.height + 9.0)));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        // Holds it for long enough most of the time.
        match rng.usize(..200) {
            0 => keys.release_all(),
            _ => keys.press(KeyCode::KeyE),
        }
        return;
    }
    // Whoever stands at the wheels works on them most of the time.
    let run = world.resource::<Run>();
    let wheels = Upgrade::Wheels.place(1);
    let is_there = !own.player.aboard && own.tile.distance(wheels.tile) < 1.6;
    if is_there && run.can_reach_the_wheels() && run.next_level(Upgrade::Wheels).is_some() {
        world.insert_resource(Cursor::at(project(wheels.tile, 9.0)));
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        match rng.usize(..60) {
            0 => keys.release_all(),
            1..30 => {
                keys.press(KeyCode::KeyE);
            }
            _ => {}
        }
        return;
    }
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

fn random_computer(frame: u64) -> App {
    let mut app = computer(Duration::from_micros(frame));
    app.init_resource::<Stays>()
        .init_resource::<Payers>()
        .add_systems(Picture, (hurry, count_payers))
        .add_systems(PostUpdate, draw);
    app
}

/// The second computer shows fewer pictures, and somebody has pressed everything on it.
fn one_has_played_alone(count: usize, seed: u64) -> Vec<App> {
    const FRAMES: [u64; 4] = [16_667, 23_000, 14_000, 33_000];
    let mut computers: Vec<App> = (0..count).map(|who| random_computer(FRAMES[who])).collect();
    let mut rng = fastrand::Rng::with_seed(seed);
    for app in &mut computers {
        (0..rng.usize(3..40)).for_each(|_| app.update());
    }
    let second = &mut computers[1];
    // It has earned everything already, and the others nothing.
    second.insert_resource(Trophies::with(&BossKind::ALL));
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
    /// Upgrades that more than one of them has paid for.
    shared: usize,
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

/// To look for differences in other games than the usual ones: `SNOWFEAR_SEED=100 cargo test same_world`.
fn first_seed() -> u64 {
    let seed = std::env::var("SNOWFEAR_SEED").ok();
    seed.and_then(|seed| seed.parse().ok()).unwrap_or(0)
}

/// Everybody presses their own keys for this many ticks, and as often as two of them have been in the
/// same step their worlds have to be the same.
struct Random {
    group: Group,
    seen: Seen,
    before: [usize; 9],
    /// Of each session and step the first sum, and how many had the same. Somebody can leave between
    /// two steps, so there may be one with them and one without.
    sums: HashMap<(u8, u32, usize), (u64, usize)>,
}

impl Random {
    fn new(group: Group) -> Self {
        Self {
            group,
            seen: default(),
            before: [0; 9],
            sums: default(),
        }
    }

    fn play(&mut self, seconds: usize) {
        for _ in 0..60 * seconds {
            self.group.carry();
            for app in &mut self.group.computers {
                press_at_random(app, &mut self.group.rng);
                app.update();
                let world = app.world_mut();
                world.resource_mut::<ButtonInput<KeyCode>>().clear();
                world.resource_mut::<ButtonInput<MouseButton>>().clear();
                let party = world.resource::<Party>();
                let (session, steps) = (party.number(), party.steps());
                // They compare the rest themselves, once a second.
                if !party.is_together() || !steps.is_multiple_of(4) {
                    continue;
                }
                let sum = add_up(world);
                let players = world.resource::<Run>().players();
                let step = (session, steps, players);
                let first = self.sums.entry(step).or_insert((sum, 0));
                first.1 += 1;
                let now = look(world);
                assert_eq!(first.0, sum, "session {session}, step {steps}, {now:?}");
            }
            let now = look(self.group.computers[0].world());
            self.seen.count(self.before, now);
            self.before = now;
        }
        self.seen.shared = self.group.computers[0].world().resource::<Payers>().shared;
    }

    /// How many steps all of so many have compared.
    fn compared(&self, players: usize) -> usize {
        let all = self.sums.values();
        all.filter(|(_, times)| *times >= players).count()
    }

    fn players(&self) -> Vec<usize> {
        let count = self.group.computers.len();
        (0..count)
            .map(|who| self.group.run(who).players())
            .collect()
    }
}

/// Each in a thread of its own.
fn play_games(count: u64, play: fn(u64) -> Seen) -> Vec<Seen> {
    let games: Vec<_> = (0..count)
        .map(|game| std::thread::spawn(move || play(first_seed() + game)))
        .collect();
    games.into_iter().map(|it| it.join().unwrap()).collect()
}

/// Other games than the usual ones need not have everything in them.
fn assert_all_seen(seen: &[Seen], things: &[fn(&Seen) -> usize]) {
    let has = |of: &fn(&Seen) -> usize| seen.iter().map(of).sum::<usize>() > 0;
    assert!(first_seed() != 0 || things.iter().all(has), "{seen:#?}");
}

fn play_at_random(seed: u64) -> Seen {
    // The line of every other pair has become slower than it was when they met.
    let is_late = seed % 2 == 1;
    let delay = if is_late { 4 } else { 10 };
    let group = Group::meet(seed, 6, delay, one_has_played_alone(2, seed));
    let mut random = Random::new(group);
    random.play(170);
    assert_eq!(random.players(), [2, 2], "seed {seed}");
    // What a Windows and a Mac have to agree on: `.github/workflows/desktop.yml` compares these.
    for step in (600..).step_by(600) {
        let Some((sum, _)) = random.sums.get(&(1, step, 2)) else {
            break;
        };
        println!("world {seed} {step} {sum:016x}");
    }
    // Nobody may notice the line unless it is late, and even then the game goes on.
    let steps = random.group.steps(0);
    let compared = random.compared(2);
    let seconds = if is_late { 110 } else { 160 };
    assert!(
        steps > 60 * seconds && compared > 600,
        "seed {seed}: {steps} steps, {compared} compared"
    );
    random.seen
}

/// Its title page has a row that the others know nothing of, and they count the same rows as it does.
#[test]
fn a_newer_version_for_one_of_them_keeps_nobody_from_beginning() {
    let mut pair = Group::apart(5, [SMOOTH; 2].map(computer).into());
    pair.computers[0].insert_resource(crate::update::Updater::offering("9.0.0"));
    pair.wait(0.2);
    pair.join(1, 0, way_for(4));
    pair.wait(0.5);
    assert!(pair.are_together());
    // Up from the first row is the last one, on both computers.
    pair.tap(0, KeyCode::KeyW);
    pair.tap(0, KeyCode::Enter);
    assert_eq!(
        pair.page(0),
        Some(MenuKind::Legacy),
        "the update row is gone"
    );
    pair.tap(0, KeyCode::Escape);
    assert_eq!(pair.page(0), Some(MenuKind::Title));
    pair.tap(0, KeyCode::KeyS);
    pair.set_off();
    pair.wait(0.2);
    assert_eq!(pair.screen(), Screen::Playing);
}

/// The heart of playing together. Each computer knows only its own keys and mouse, they draw at
/// different speeds, the notes are late, and one of them has played alone before.
#[test]
fn two_computers_stay_in_the_same_world() {
    let seen = play_games(6, play_at_random);
    assert_all_seen(
        &seen,
        &[
            |it| it.falls,
            |it| it.tunnels,
            |it| it.stops,
            |it| it.meetings,
            |it| it.rests,
            |it| it.visits,
            |it| it.swallowed,
            |it| it.ridden,
            |it| it.shared,
            // The first one is no new one.
            |it| it.rounds.saturating_sub(1),
        ],
    );
}

/// Three or four of them, each with a line of its own to the host, and the last one with a slow one.
/// Somebody leaves in the middle of it, waits at the door, and is there again in the next round.
fn play_with_many(count: usize, seed: u64) -> Seen {
    let mut group = Group::apart(seed, one_has_played_alone(count, seed));
    for who in 1..count {
        let slowest = if who + 1 == count { 7 } else { 3 };
        group.join(who, slowest, way_for(3 + slowest as u32));
    }
    let mut random = Random::new(group);
    random.play(130);
    assert_eq!(random.players(), vec![count; count], "seed {seed}");
    let steps = random.group.steps(0);
    assert!(steps > 60 * 90, "seed {seed}: {steps} steps");
    assert!(random.compared(count) > 600, "seed {seed}");
    // The second one drops out, and the others go on with the same world.
    random.group.wait_until_playing();
    random.group.hang_up(1);
    random.play(25);
    let left = random.players();
    assert_eq!((left[0], left[count - 1]), (count - 1, count - 1));
    assert_eq!(left[1], 1, "alone again");
    assert!(random.group.steps(0) > steps, "seed {seed}");
    // They come back while the round is running, and get in when it is over.
    random.group.wait_until_playing();
    random.group.join(1, 3, way_for(5));
    random.play(2);
    assert!(random.group.party(1).news().contains("A round is running"));
    random.group.give_up();
    random.group.tap(0, KeyCode::Enter);
    random.play(45);
    let state = |who: usize| {
        let party = random.group.party(who);
        let news = party.news();
        (random.group.screen_of(who), random.group.page(who), news)
    };
    let states: Vec<_> = (0..count).map(state).collect();
    assert_eq!(
        random.players(),
        vec![count; count],
        "seed {seed}: {states:?}"
    );
    random.seen
}

#[test]
fn three_and_four_stay_in_the_same_world_as_well() {
    let seen = play_games(4, |seed| match seed % 2 {
        0 => play_with_many(3, seed),
        _ => play_with_many(4, seed),
    });
    assert_all_seen(
        &seen,
        &[
            |it| it.falls,
            |it| it.rescues,
            |it| it.tunnels,
            |it| it.stops,
            |it| it.meetings,
            |it| it.rests,
            |it| it.swallowed,
            |it| it.ridden,
        ],
    );
}

/// A round with so many that has begun.
fn among(players: usize) -> Group {
    let mut group = Group::meet(5, 0, 4, (0..players).map(|_| computer(SMOOTH)));
    group.wait(0.3);
    group.set_off();
    group.wait(0.7);
    assert_eq!(group.screen(), Screen::Playing);
    for who in 0..players {
        assert_eq!(group.run(who).players(), players);
    }
    // Any of them can skip the opening for all.
    group.tap(players - 1, KeyCode::Escape);
    group.wait(1.2);
    assert!(!group.shows_the_opening(0));
    group
}

/// Takes the feet away from somebody, on all computers.
fn let_fall(world: &mut World, who: usize) {
    let mut run = world.resource_mut::<Run>();
    run.on_turn_of(who, |run| run.fall(Ending::Frozen));
}

#[test]
fn the_one_under_the_pointer_is_pulled_up() {
    let mut group = among(4);
    let places = [(1.5, 5.0), (1.5, 6.2), (2.7, 5.0), (2.7, 6.2)];
    group.on_all(|world| {
        let mut players = world.query::<(&Player, &mut Pos)>();
        for (player, mut pos) in players.iter_mut(world) {
            let (x, y) = places[player.who];
            *pos = Pos::new(x, y, FLOOR);
        }
        let mut run = world.resource_mut::<Run>();
        // Before the first coal there is nothing else to do.
        run.fire = Fire::burning(50.0);
        run.tally.coal_burnt = 1;
        (1..4).for_each(|who| let_fall(world, who));
        let run = world.resource::<Run>();
        assert_eq!(run.ending, None, "one still stands");
    });
    group.work(0, Vec2::new(places[2].0, places[2].1), FLOOR, 2.0);
    for who in 0..4 {
        let lie = [1, 2, 3].map(|it| group.run(who).person(it).unwrap().fallen.is_some());
        assert_eq!(lie, [true, false, true]);
    }
    assert!(group.are_together());
}

/// With more than two it is not enough to say that somebody rests.
#[test]
fn everybody_who_sits_down_is_heard_of_and_whom_time_waits_for() {
    let mut group = among(4);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.for_each(|run| run.me.lessons = 0);
        run.fire.fuel = 50.0;
        run.fire.awake = 60.0;
        run.journey = Journey::leg(Stop::Halt, 33.0);
    });
    let names = [0, 1, 2, 3].map(|who| group.run(0).name(who));
    group.wait(0.2);
    let mut sits_down = |who: usize| {
        group.on_all(|world| {
            world.resource_mut::<Messages<Say>>().clear();
            let mut players = world.query::<&mut Player>();
            let mut player = players.iter_mut(world).find(|it| it.who == who);
            player.as_mut().unwrap().is_resting = true;
        });
        for _ in 0..4 {
            group.tick();
            let said = group.computers[0].world().resource::<Messages<Say>>();
            let mut said = said.iter_current_update_messages();
            if let Some(say) = said.next() {
                return Some(say.line.clone());
            }
        }
        None
    };
    let first = format!("The {} rests. Sit down at the route table too.", names[1]);
    assert_eq!(sits_down(1), Some(first));
    let second = "Two of four rest. Sit down at the route table too.";
    assert_eq!(sits_down(2).as_deref(), Some(second));
    let third = format!("Time runs faster once the {} rests too.", names[3]);
    assert_eq!(sits_down(0), Some(third));
    assert_eq!(sits_down(3), None);
    assert!(group.run(0).is_resting);
}

/// What somebody has earned at home is seen by the others and changes nothing in the world of all.
#[test]
fn two_computers_with_different_trophies_stay_in_the_same_world() {
    let mut computers = [SMOOTH; 2].map(computer);
    let bosses = [
        vec![BossKind::Vault],
        vec![BossKind::Vault, BossKind::Foundry],
    ];
    for (app, bosses) in computers.iter_mut().zip(&bosses) {
        app.insert_resource(Trophies::with(bosses));
    }
    let mut pair = Group::meet(3, 2, 5, computers);
    pair.wait(1.0);
    pair.set_off();
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Playing);
    for who in 0..2 {
        let party = pair.party(who);
        let worn =
            [BossKind::Vault, BossKind::Foundry].map(|it| Outfit::default().with(Wear::Cape(it)));
        assert_eq!([0, 1].map(|seat| party.wear(seat)), worn, "seen by {who}");
    }
    // Both have hit it, and it burns down.
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.journey = Journey::Docked(Stop::Foundry);
        run.for_each(|run| run.me.lessons = 0);
        let mut boss = new_stranger(Breed::Smelter, true).branch_boss(&run);
        boss.set_boss_health(1.0);
        for who in 0..2 {
            boss.hurt(1.0, Vec2::ZERO, false, Some(who));
        }
        let at = Vec2::new(1.5, 4.0);
        spawn_stranger(&mut world.commands(), &Art::blank(), at, FLOOR, boss);
        world.flush();
    });
    pair.wait(3.0);
    pair.level();
    for who in 0..2 {
        let has = |it: &Person| it.has_made(Recipe::Slag) && it.feats.deeds.len() == 1;
        assert!(pair.run(who).people().all(has), "each has their own");
        let trophies = pair.computers[who].world().resource::<Trophies>();
        assert_eq!(
            trophies.fallen_bosses().len(),
            2,
            "one of them is new for the host"
        );
        assert!(trophies.has(Achievement::Trophy) && !trophies.has(Achievement::Three));
    }
    let sums = [0, 1].map(|who| add_up(pair.computers[who].world_mut()));
    assert_eq!(sums[0], sums[1]);
    assert!(pair.are_together());
}

#[test]
fn clicking_the_skin_keycap_sends_a_guest_turn_without_taking_a_menu_row() {
    use crate::hud::pointer::{Presses, point_at_page, read_pointer};
    use bevy::{math::DVec2, window::PrimaryWindow};

    let mut pair = Group::meet(4, 0, 4, [SMOOTH; 2].map(computer));
    with_lists(&mut pair);
    let guest = &mut pair.computers[1];
    guest
        .add_message::<CursorMoved>()
        .add_systems(PreUpdate, read_pointer)
        .add_systems(Update, point_at_page.before(crate::party::keep_in_touch));
    let mut window = Window::default();
    window.set_physical_cursor_position(Some(DVec2::splat(4.0)));
    guest.world_mut().spawn((window, PrimaryWindow));
    pair.wait(0.5);
    let before = pair.run(0).skins();
    let world = pair.computers[1].world_mut();
    // No layout pass in a headless game. Put the D cap under the pointer.
    let mut keys = world.query::<(&Presses, &mut ComputedNode)>();
    let (_, mut cap) = keys
        .iter_mut(world)
        .find(|(key, _)| key.0 == Some(KeyCode::KeyD))
        .unwrap();
    cap.size = Vec2::splat(16.0);
    world
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    pair.wait(0.3);
    let after = pair.run(0).skins();
    assert_ne!(after[1], before[1]);
    assert_eq!(after[0], before[0]);
    assert_eq!(pair.run(1).skins(), after);
    assert_eq!(pair.page(1), Some(MenuKind::Title));
    assert!(pair.party(1).news().is_empty());
}

#[test]
fn lobby_skins_follow_each_player_through_new_arrivals_and_departure() {
    let mut group = Group::apart(5, [SMOOTH; SEATS].map(computer).into());
    with_lists(&mut group);
    // Exercise the actual cutouts on the host. The guests use the usual blank test pictures.
    group.computers[0]
        .init_resource::<Assets<Image>>()
        .init_resource::<crate::relief::Footprints>();
    group.join(1, 2, way_for(5));
    group.wait(0.5);
    let before = group.run(0).skins();
    group.tap(1, KeyCode::ArrowLeft);
    let guest = group.run(0).skins()[1];
    assert_ne!(guest, before[1]);
    assert_eq!(group.run(0).skins()[0], before[0]);
    group.tap(0, KeyCode::KeyD);
    let chosen = group.run(0).skins();
    assert_ne!(chosen[0], before[0]);
    assert_eq!(chosen[1], guest);
    assert_eq!(group.run(1).skins(), chosen);

    group.join(2, 2, way_for(5));
    group.join(3, 2, way_for(5));
    group.wait(0.5);
    let full = group.run(0).skins();
    assert_eq!(full[..2], chosen[..2]);
    assert!(full.iter().all(Option::is_some));
    let friends = MenuKind::Title
        .choices()
        .iter()
        .position(|choice| *choice == Choice::Friend)
        .unwrap();
    group.click_as(2, friends);
    assert_eq!(group.page(2), Some(MenuKind::Together));
    group.keys(2).press(KeyCode::KeyA);
    group.keys(3).press(KeyCode::ArrowRight);
    group.wait(0.4);
    group.release_everything();
    let ready = group.run(0).skins();
    assert_eq!(ready[..2], chosen[..2]);
    assert_ne!(ready[2], full[2]);
    assert_ne!(ready[3], full[3]);
    for (index, skin) in ready.iter().enumerate() {
        assert!(!ready[..index].contains(skin));
        assert_ne!(*skin, Some(group.run(0).driver));
        sees(
            &mut group,
            index,
            &format!("Your skin    {}", skin.unwrap().name()),
        );
    }
    group.on_all(|world| {
        assert_eq!(world.resource::<Run>().skins(), ready);
        let mut players = world.query::<(&Player, &crate::body::Stance, &Sprite)>();
        for (player, stance, sprite) in players.iter(world) {
            assert_eq!(Some(stance.skin), ready[player.who]);
            assert_eq!(sprite.image, world.resource::<Art>().image(stance.look()));
        }
    });
    group.set_off();
    group.wait(0.5);
    assert_eq!(group.screen(), Screen::Playing);
    group.tap(1, KeyCode::KeyD);
    group.on_all(|world| assert_eq!(world.resource::<Run>().skins(), ready));
    let sums = group
        .computers
        .iter_mut()
        .map(|app| add_up(app.world_mut()))
        .collect::<Vec<_>>();
    assert!(sums.iter().all(|sum| *sum == sums[0]));
}

#[test]
fn a_round_begins_with_as_many_as_there_are() {
    for players in 2..=SEATS {
        let mut group = among(players);
        group.on_all(|world| {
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
        });
        let seats: Vec<usize> = (0..players).map(|who| group.party(who).me).collect();
        assert_eq!(seats, (0..players).collect::<Vec<_>>(), "one seat for each");
    }
}

/// What they had for all of them stays: the bag in the stores, and the core where they stood.
#[test]
fn whoever_leaves_is_gone_in_the_same_step_and_the_others_go_on() {
    let mut group = among(4);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.0);
        run.tally.coal_burnt = 1;
        run.journey = Journey::leg(Stop::Station, 12.0);
    });
    // The train has just pulled away, so it takes a little longer than that.
    while !group.run(0).is_docked() {
        group.tick();
    }
    group.wait(0.5);
    // Nobody stands beside it whom one would rather strike.
    group.clear_the_deck();
    let core = MAP_CORNER.as_vec2() + PIT_AT;
    group.put(2, core + Vec2::new(-1.6, 0.5), 0.0, false);
    group.work(2, core, 0.0, 3.0);
    assert_eq!(group.run(0).station.carrier(), Some(2));
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.for_each(|run| {
            if run.turn() == 2 {
                run.me.bag = vec![Loot::Coal, Loot::Wood, Loot::Coal];
            }
        });
    });
    let (coal, wood) = (group.run(0).coal, group.run(0).wood);
    group.hang_up(2);
    group.wait(3.0);
    for who in [0, 1, 3] {
        let run = group.run(who);
        assert_eq!(run.taken().collect::<Vec<_>>(), [0, 1, 3]);
        assert_eq!((run.coal, run.wood), (coal + 2, wood + 1));
        assert_eq!(run.station.objective(), Some(Works::Case));
        assert!(group.party(who).is_together());
        assert_eq!(group.party(who).seats(), [true, true, false, true]);
        let gone = group.party(who).last_gone();
        assert!(gone.is_some_and(|(_, why)| why == Why::Left));
        let world = group.computers[who].world_mut();
        assert_eq!(world.query::<&Player>().iter(world).count(), 3);
    }
    let sums = [0, 1, 3].map(|who| add_up(group.computers[who].world_mut()));
    assert!(sums.iter().all(|sum| *sum == sums[0]));
}

/// Those who lie there cannot do anything, so the round would never end by itself.
#[test]
fn it_is_over_when_the_last_one_who_stands_leaves() {
    let mut group = among(3);
    group.on_all(|world| [0, 2].into_iter().for_each(|who| let_fall(world, who)));
    group.wait(0.5);
    assert_eq!(group.run(0).ending, None);
    group.hang_up(1);
    group.wait(4.5);
    for who in [0, 2] {
        assert_eq!(group.screen_of(who), Screen::Over);
        assert!(group.party(who).is_together());
    }
    group.tap(0, KeyCode::Enter);
    group.pick_a_land();
    group.wait(1.0);
    for who in [0, 2] {
        assert_eq!(group.screen_of(who), Screen::Playing);
        assert_eq!(group.run(who).players(), 2);
    }
}

/// Only the host ends it for all.
#[test]
fn a_guest_who_gives_up_leaves_and_the_others_play_on() {
    let mut group = among(3);
    with_telephones(&mut group);
    group.give_up_as(1);
    group.wait(3.0);
    assert_eq!(group.screen_of(1), Screen::Title);
    assert_eq!(group.run(1).players(), 1);
    for who in [0, 2] {
        assert_eq!(group.screen_of(who), Screen::Playing);
        assert_eq!(group.run(who).ending, None);
        assert_eq!(group.run(who).taken().collect::<Vec<_>>(), [0, 2]);
        assert!(group.party(who).is_together());
    }
    group.give_up();
    for who in [0, 2] {
        assert_eq!(group.screen_of(who), Screen::Over);
        assert_eq!(group.run(who).ending, Some(Ending::GaveUp));
    }
}

/// With what those who have been here have earned, and as often as somebody likes.
#[test]
fn whoever_comes_late_waits_at_the_door_and_gets_in_after_the_round() {
    let mut group = Group::apart(7, [SMOOTH; 4].map(computer).into());
    [1, 2]
        .into_iter()
        .for_each(|who| group.join(who, 2, way_for(4)));
    group.wait(0.5);
    group.set_off();
    group.wait(1.0);
    assert_eq!(group.run(0).players(), 3);
    let mut legacy = group.run(0).legacy;
    for _ in 0..2 {
        group.join(3, 2, way_for(6));
        group.wait(1.0);
        assert_eq!(group.screen_of(3), Screen::Title);
        assert!(group.party(3).news().contains("A round is running"));
        assert_eq!(group.party(0).at_the_door(), 1);
        assert_eq!(group.run(0).players(), 3, "the others notice nothing");
        group.give_up();
        group.tap(0, KeyCode::Enter);
        group.wait(1.0);
        assert_eq!(group.screen(), Screen::Title, "first one sees who is here");
        assert_eq!(group.party(3).seats(), [true; SEATS]);
        assert_eq!(group.party(0).at_the_door(), 0);
        assert_eq!(group.run(3).legacy, group.run(0).legacy);
        assert_eq!(group.run(3).legacy.rounds, legacy.rounds + 1);
        legacy = group.run(3).legacy;
        group.tap(0, KeyCode::Enter);
        group.pick_a_land();
        group.wait(1.0);
        assert_eq!(group.screen(), Screen::Playing);
        for who in 0..4 {
            assert_eq!((group.party(who).me, group.run(who).players()), (who, 4));
        }
        group.wait(2.0);
        assert!(group.are_together());
        group.hang_up(3);
        group.wait(1.0);
        assert_eq!(group.run(0).players(), 3);
    }
}

#[test]
fn somebody_who_hangs_up_at_the_door_is_not_waited_for() {
    let mut group = Group::with_one_at_the_door();
    group.wait(1.0);
    group.hang_up(2);
    group.wait(1.0);
    group.give_up();
    group.tap(0, KeyCode::Enter);
    group.pick_a_land();
    group.wait(1.0);
    assert_eq!(
        group.screen_of(0),
        Screen::Playing,
        "nobody new, no title page"
    );
    assert_eq!([0, 1].map(|who| group.run(who).players()), [2, 2]);
    // The same in the very moment in which they are called in.
    group.join(2, 0, way_for(4));
    group.wait(0.5);
    group.give_up();
    group.keys(0).press(KeyCode::Enter);
    group.tick();
    group.hang_up(2);
    group.keys(0).release(KeyCode::Enter);
    group.wait(1.5);
    assert_eq!([0, 1].map(|who| group.run(who).players()), [2, 2]);
    assert_eq!(group.party(0).seats(), group.party(1).seats());
    assert!([0, 1].iter().all(|who| group.party(*who).is_together()));
}

#[test]
fn a_fifth_one_hears_that_the_train_is_full() {
    let mut group = Group::meet(5, 0, 4, [SMOOTH; 5].map(computer));
    group.wait(1.0);
    assert!(group.party(4).is_alone());
    assert!(group.party(4).news().contains("The train is full"));
    for who in 0..4 {
        assert_eq!(group.party(who).seats(), [true; SEATS]);
    }
    // When somebody goes there is room again.
    group.hang_up(2);
    group.wait(0.5);
    group.join(4, 0, way_for(4));
    group.wait(1.0);
    assert_eq!(group.party(4).me, 2);
    assert_eq!(group.party(4).seats(), [true; SEATS]);
}

/// Two lose each other all evening long, and nobody has to do anything but join again.
#[test]
fn a_guest_joins_again_as_often_as_they_like() {
    let mut pair = Group::meet(9, 2, 5, [SMOOTH; 2].map(computer));
    for round in 0..4 {
        pair.wait(0.5);
        assert!(pair.are_together(), "round {round}");
        if round % 2 == 0 {
            pair.set_off();
            pair.wait(1.0);
            assert_eq!(pair.screen(), Screen::Playing);
        }
        pair.hang_up(1);
        pair.wait(1.0);
        assert_eq!(pair.run(0).players(), 1);
        assert!(pair.party(0).news().ends_with("has left."));
        pair.join(1, 2, way_for(5));
        if round % 2 == 0 {
            pair.wait(0.5);
            pair.give_up();
            pair.tap(0, KeyCode::Enter);
        }
    }
}

#[test]
fn a_stalled_host_does_not_drop_a_guest() {
    use bevy::time::TimeUpdateStrategy::ManualDuration;

    let mut pair = Group::playing();
    // The host needs the next keys, then stops drawing before it can hear them.
    for _ in 0..10 {
        pair.tick_those(|party| party.is_host());
    }
    let before = pair.steps(0);
    pair.computers[0].insert_resource(ManualDuration(Duration::from_secs(46)));
    pair.tick_those(|party| party.is_host());
    pair.computers[0].insert_resource(ManualDuration(SMOOTH));
    pair.wait(1.0);
    assert!(pair.are_together());
    assert!(pair.steps(0) > before);
}

#[test]
fn nobody_waits_for_ever_for_a_line_that_is_dead() {
    let mut group = among(3);
    // Nothing comes from the second one any more, and nobody says that they are gone.
    group.ends[1].line = None;
    group.wait(5.0);
    for who in [0, 2] {
        assert_eq!(group.party(who).waits_for(), Some(1));
    }
    let steps = group.steps(0);
    group.wait(30.0);
    for who in [0, 2] {
        assert!(group.steps(who) > steps + 60);
        assert_eq!(group.run(who).taken().collect::<Vec<_>>(), [0, 2]);
        assert_eq!(group.party(who).waits_for(), None);
        let gone = group.party(who).last_gone();
        assert!(gone.is_some_and(|(_, why)| why == Why::Silent));
    }
}

#[test]
fn only_the_host_begins() {
    let mut pair = Group::meet(9, 0, 4, [SMOOTH; 2].map(computer));
    pair.wait(0.5);
    pair.tap(1, KeyCode::Enter);
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Title);
    assert!(pair.party(1).news().contains("begins"));
    pair.set_off();
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Playing);
}

/// The next round after one together begins with the choice of a land. It is the host's alone.
#[test]
fn the_host_picks_the_land_for_both() {
    let mut pair = Group::meet(9, 0, 4, [SMOOTH; 2].map(computer));
    pair.wait(0.5);
    pair.set_off();
    pair.wait(1.0);
    pair.give_up();
    pair.tap(0, KeyCode::Enter);
    pair.wait(1.0);
    assert_eq!(pair.page(0), Some(MenuKind::Lands));
    assert_eq!(pair.page(1), Some(MenuKind::Title));
    pair.tap(1, KeyCode::Enter);
    pair.wait(0.5);
    assert_eq!(pair.screen(), Screen::Title);
    pair.tap(0, KeyCode::KeyS);
    pair.tap(0, KeyCode::KeyS);
    pair.tap(0, KeyCode::Enter);
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Playing);
    for who in 0..2 {
        let run = pair.run(who);
        assert_eq!(run.start, Some(Land::Waste));
        assert_eq!([run.coal, run.wood, run.scrap], Land::Waste.stores());
    }
    pair.wait(2.0);
    assert!(pair.are_together());
}

/// The one who carries it has no way of seeing it, and the other one strikes it off.
#[test]
fn a_friend_strikes_off_what_sits_on_somebodys_back() {
    let mut pair = Group::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.2), FLOOR, true);
    pair.on_all(|world| world.resource_mut::<Run>().on_turn_of(0, Run::saddle));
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
    let mut pair = Group::playing();
    pair.put(0, Vec2::new(1.5, 2.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.5), FLOOR, true);
    pair.on_all(|world| {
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
fn two_helpers_only_pay_for_one_rescue() {
    let mut group = among(3);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire = Fire::burning(50.0);
        run.tally.coal_burnt = 1;
        run.for_each(|run| run.me.lessons = 0);
        let_fall(world, 2);
    });
    let there = Vec2::new(1.5, 5.0);
    group.put(2, there, FLOOR, true);
    for who in 0..2 {
        group.put(who, there + Vec2::Y, FLOOR, true);
        group.computers[who].insert_resource(Cursor::at(project(there, FLOOR + 9.0)));
    }
    group.wait(0.3);
    for who in 0..2 {
        group.keys(who).press(KeyCode::KeyE);
    }
    group.wait(1.7);
    for who in 0..3 {
        let run = group.run(who);
        assert!(run.person(2).unwrap().fallen.is_none());
        let warmth = [0, 1].map(|seat| run.person(seat).unwrap().warmth);
        assert_eq!(
            warmth.iter().filter(|&&w| w < 95.0).count(),
            1,
            "{warmth:?}"
        );
    }
}

#[test]
fn whoever_falls_is_pulled_up_by_the_other_one() {
    let mut pair = Group::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 6.2), FLOOR, true);
    pair.on_all(|world| let_fall(world, 0));
    pair.wait(1.0);
    assert!(pair.run(0).me.fallen.is_some() && pair.run(0).ending.is_none());
    assert!(!pair.run(1).waits_for_mate());
    let whole = pair.run(1).me.warmth;
    pair.work(1, Vec2::new(1.5, 5.0), FLOOR, 2.0);
    assert!(pair.run(0).me.fallen.is_none(), "on their feet again");
    assert!(pair.run(0).me.warmth > 20.0);
    assert!(pair.run(1).me.warmth < whole, "it costs something");
    // With nobody left it is over for both.
    pair.on_all(|world| let_fall(world, 0));
    pair.wait(0.5);
    pair.on_all(|world| let_fall(world, 1));
    pair.wait(4.5);
    assert_eq!(pair.screen(), Screen::Over);
    pair.tap(0, KeyCode::Enter);
    pair.pick_a_land();
    pair.wait(1.0);
    assert_eq!(pair.screen(), Screen::Playing);
    assert!(pair.are_together());
}

#[test]
fn whoever_wakes_on_the_sickbed_is_still_the_same_one_and_can_do_it_once_a_stop() {
    let mut pair = Group::playing();
    pair.put(0, Vec2::new(1.5, 5.0), FLOOR, true);
    pair.put(1, Vec2::new(8.0, 7.5), 0.0, false);
    pair.on_all(|world| {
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
    pair.on_all(|world| {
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
    let mut pair = Group::meet(3, 4, 8, [SMOOTH; 2].map(computer));
    pair.wait(0.5);
    pair.tap(1, KeyCode::Digit2);
    pair.wait(0.5);
    let sit_down = |pair: &mut Group, who: &[usize]| {
        pair.on_all(|world| {
            let mut players = world.query::<&mut Player>();
            for mut player in players.iter_mut(world) {
                player.is_resting = who.contains(&player.who);
            }
            let mut run = world.resource_mut::<Run>();
            run.for_each(|run| run.me.lessons = 0);
            run.fire.fuel = 50.0;
            run.fire.awake = 60.0;
            run.journey = Journey::leg(Stop::Post, 33.0);
        });
    };
    let passes = |pair: &mut Group| {
        let left = |pair: &Group| match pair.run(0).journey {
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
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire = Fire::burning(50.0);
        run.journey = Journey::leg(Stop::Post, 33.0);
    });
    pair.put(0, Vec2::new(2.6, 1.6), FLOOR, true);
    pair.put(1, Vec2::new(2.6, 2.4), FLOOR, true);
    pair.wait(1.0);
    let table = crate::train::FIXTURES.iter();
    let table = table
        .filter(|it| it.action == Some(Action::RouteTable))
        .map(|it| it.at.tile)
        .next();
    for who in [1, 0] {
        pair.work(who, table.unwrap(), FLOOR, 0.4);
    }
    assert!(pair.run(0).is_resting && pair.run(1).is_resting);
}

/// Two at the route table, and a key that leads the guest to another way than the marked one.
fn both_at_the_route_table() -> (Group, KeyCode, Stop) {
    let mut pair = Group::playing();
    route_table::set_up(&mut pair.computers[0]);
    pair.on_all(|world| {
        world.resource_mut::<Ground>().stop = Some(Stop::Post);
        world.resource_mut::<Motion>().stop_offset = 0.0;
        let mut run = world.resource_mut::<Run>();
        run.journey = Journey::Docked(Stop::Post);
        run.fire = Fire::burning(90.0);
        run.trips = 2;
        run.deal_forks();
    });
    pair.clear_the_deck();
    pair.put(0, Vec2::new(2.6, 1.6), FLOOR, true);
    pair.put(1, Vec2::new(2.6, 2.4), FLOOR, true);
    pair.wait(1.0);
    let mut fixtures = crate::train::FIXTURES.iter();
    let table = fixtures.find(|it| it.action == Some(Action::RouteTable));
    let table = table.unwrap().at.tile;
    for who in [0, 1] {
        pair.work(who, table, FLOOR, 0.4);
        assert_eq!(pair.own_page(who), Some(MenuKind::Routes));
    }
    pair.wait(1.0);
    let offered: Vec<Stop> = pair.run(0).forks.iter().map(|it| it.stop).collect();
    let ways = [
        (Way::Up, KeyCode::KeyW),
        (Way::Left, KeyCode::KeyA),
        (Way::Down, KeyCode::KeyS),
        (Way::Right, KeyCode::KeyD),
    ];
    let mut leads = ways.iter().filter_map(|(way, key)| {
        let to = route_table::next(&offered, 0, *way)?;
        Some((*key, offered[to]))
    });
    let (key, wanted) = leads.next().expect("there is more than one way");
    (pair, key, wanted)
}

/// The host still looks at another way when the guest takes one.
#[test]
fn what_a_guest_takes_at_the_route_table_goes_for_both() {
    let (mut pair, key, wanted) = both_at_the_route_table();
    pair.tap(1, key);
    assert!(pair.run(0).is_docked() && pair.run(1).is_docked());
    pair.tap(1, KeyCode::KeyE);
    pair.wait(0.5);
    pair.level();
    for who in 0..2 {
        assert!(!pair.run(who).is_docked());
        let ahead: Vec<Stop> = pair.run(who).forks.iter().map(|it| it.stop).collect();
        assert_eq!(ahead, [wanted]);
        assert_eq!(pair.own_page(who), None);
    }
    assert!(pair.are_together());
}

/// The page of the host closes one step after the guest has chosen.
#[test]
fn the_host_sees_the_train_roll_to_what_a_guest_has_taken() {
    let (mut pair, key, wanted) = both_at_the_route_table();
    let table = |pair: &Group| {
        let table = pair.computers[0].world().resource::<ShownTable>();
        (table.is_for_choosing(), table.is_leaving())
    };
    for _ in 0..600 {
        if table(&pair).0 {
            break;
        }
        pair.tick();
    }
    assert!(table(&pair).0, "the table is painted");
    pair.tap(1, key);
    pair.keys(1).press(KeyCode::KeyE);
    let left = (0..60).any(|_| {
        pair.tick();
        !pair.run(0).is_docked()
    });
    assert!(left);
    pair.keys(1).release(KeyCode::KeyE);
    for tick in 0..20 {
        pair.tick();
        assert!(table(&pair).1, "the table is gone after {tick}");
    }
    let world = pair.computers[0].world_mut();
    let mut words = world.query::<(&Words, &Text)>();
    let name = words
        .iter(world)
        .find(|(words, _)| matches!(words, Words::Name));
    assert_eq!(name.expect("the strip is there").1.0, wanted.name());

    // It ends the ride on the table, and does not also sit the host down there.
    pair.wait(0.3);
    pair.keys(0).press(KeyCode::KeyE);
    pair.wait(1.2);
    assert_eq!(table(&pair), (false, false));
    let world = pair.computers[0].world_mut();
    let mut players = world.query::<&Player>();
    assert!(players.iter(world).all(|player| !player.is_resting));
    assert!(pair.are_together());
}

#[test]
fn a_guest_can_whistle_for_the_host_without_driving_off() {
    let mut pair = Group::playing();
    pair.on_all(|world| world.resource_mut::<Run>().journey = Journey::Docked(Stop::Post));
    pair.clear_the_deck();
    pair.put(0, Vec2::new(9.0, 7.5), 0.0, false);
    pair.tap(0, KeyCode::KeyH);
    assert_eq!(pair.run(1).whistle, 0.0, "the cord is aboard");
    pair.tap(1, KeyCode::Escape);
    pair.tap(1, KeyCode::KeyH);
    assert_eq!(pair.run(0).whistle, 0.0, "a menu is open");
    pair.tap(1, KeyCode::Escape);
    pair.tap(1, KeyCode::KeyH);
    let left = pair.run(0).whistle;
    assert!(left > 0.0);
    assert_eq!(crate::goal::marked(pair.run(0), false), Some(Action::Board));
    pair.tap(1, KeyCode::KeyH);
    for who in 0..2 {
        let run = pair.run(who);
        assert!(run.is_docked() && run.whistle > 0.0 && run.whistle < left);
    }
    pair.wait(8.0);
    assert_eq!(pair.run(0).whistle, 0.0);
    assert!(pair.are_together());
}

#[test]
fn the_lever_leaves_behind_who_is_outside_until_it_is_safe() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        world.resource_mut::<Ground>().stop = Some(Stop::Post);
        world.resource_mut::<Motion>().stop_offset = 0.0;
        let mut run = world.resource_mut::<Run>();
        run.journey = Journey::Docked(Stop::Post);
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
    assert!(!pair.run(0).is_docked() && !pair.run(1).is_docked());
    assert!(pair.run(0).is_gone(1) && pair.run(0).ending.is_none());
    assert!(pair.run(1).me.bag.is_empty());
    let own = pair.computers[1].world().resource::<Own>();
    assert!(own.tile.distance(Vec2::new(2.5, 2.5)) < 1.0, "looks on");
    // Nobody finds them before it is safe.
    let door = Vec2::new(TRAIN_WIDTH - 0.6, DOOR_Y);
    pair.put(0, door - Vec2::Y, FLOOR, true);
    pair.work(0, door, FLOOR, 2.0);
    assert!(lies(pair.run(0), 1));
    pair.on_all(|world| {
        world.resource_mut::<Run>().fire.fuel = 50.0;
        let other = new_stranger(Breed::Walker, true).hunt_at_once();
        let at = Vec2::new(1.5, 25.0);
        spawn_stranger(&mut world.commands(), &Art::blank(), at, FLOOR, other);
        world.flush();
    });
    let keep_warm = |pair: &mut Group| {
        pair.on_all(|world| {
            let mut run = world.resource_mut::<Run>();
            run.on_turn_of(0, |run| run.me.warmth = 100.0);
        });
    };
    for _ in 0..12 {
        keep_warm(&mut pair);
        pair.wait(1.0);
    }
    let stop = pair.computers[0].world().resource::<Ground>().stop;
    assert_eq!(stop, None, "the stop is out of the picture");
    assert!(pair.run(0).is_gone(1), "something is still aboard");
    pair.clear_the_deck();
    pair.wait(0.2);
    assert!(!pair.run(0).is_gone(1) && lies(pair.run(0), 1));
    pair.put(0, door - Vec2::Y, FLOOR, true);
    pair.work(0, door, FLOOR, 2.0);
    assert!(!lies(pair.run(1), 1), "on their feet again");
    assert!(pair.are_together());
}

#[test]
fn each_has_their_own_warmth_and_bag_and_both_have_the_same_stores() {
    let mut pair = Group::playing();
    pair.on_all(|world| world.resource_mut::<Run>().journey = Journey::Docked(Stop::Post));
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
    pair.on_all(|world| {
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
fn the_closest_friend_who_can_carry_the_loot_gets_it() {
    let mut pair = Group::playing();
    pair.clear_the_deck();
    let at = Vec2::new(4.5, 5.5);
    pair.on_all(|world| world.resource_mut::<Run>().journey = Journey::Docked(Stop::Post));
    pair.put(0, at - Vec2::X, FLOOR, true);
    pair.put(1, at + Vec2::X * 1.6, 0.0, false);
    let drop_coal = |world: &mut World| {
        crate::loot::lay_down(&mut world.commands(), &Art::blank(), Loot::Coal, at);
        world.flush();
    };
    pair.on_all(drop_coal);
    pair.wait(0.6);
    assert_eq!(pair.run(1).me.bag, [Loot::Coal], "the host is still aboard");
    pair.put(0, at, 0.0, false);
    pair.on_all(|world| {
        world.resource_mut::<Run>().on_turn_of(0, |run| {
            run.me.bag = vec![Loot::Wood; run.bag_size()];
        });
        drop_coal(world);
    });
    pair.wait(0.6);
    for who in 0..2 {
        assert_eq!(pair.run(who).person(1).unwrap().bag, [Loot::Coal; 2]);
    }
}

#[test]
fn the_nearer_player_cannot_pull_loot_through_a_thin_wall() {
    let mut pair = Group::playing();
    pair.clear_the_deck();
    pair.put(0, Vec2::new(5.95, 7.5), 0.0, false);
    pair.put(1, Vec2::new(9.4, 7.5), 0.0, false);
    pair.on_all(|world| {
        world.resource_mut::<Run>().journey = Journey::Docked(Stop::Post);
        let mut ground = world.resource_mut::<crate::ground::Ground>();
        let wall = IVec2::new(6, 7);
        ground
            .slim
            .insert(wall, vec![Rect::new(6.25, 7.0, 6.75, 8.0)]);
        ground.cover.insert(wall);
        ground.outside_blocked.insert(wall);
        crate::loot::lay_down(
            &mut world.commands(),
            &Art::blank(),
            Loot::Coal,
            Vec2::new(7.3, 7.5),
        );
        world.flush();
    });
    pair.wait(0.6);
    for who in 0..2 {
        assert_eq!(pair.run(who).person(1).unwrap().bag, [Loot::Coal]);
    }
}

#[test]
fn a_fallen_friend_beside_the_bench_does_not_get_the_new_flares() {
    let mut pair = Group::playing();
    let bench = pair
        .run(0)
        .belongings
        .iter()
        .find(|thing| thing.kind == Kind::Workbench)
        .unwrap()
        .tile();
    pair.put(0, bench + 2.0 * Vec2::X, FLOOR, true);
    pair.put(1, bench + Vec2::X, FLOOR, true);
    pair.on_all(|world| {
        let_fall(world, 1);
        let mut run = world.resource_mut::<Run>();
        run.on_turn_of(0, |run| run.lay_out(Recipe::Flares));
    });
    let before = pair.run(0).me.flares;
    pair.work(0, bench, FLOOR, 1.0);
    pair.wait(0.8);
    for who in 0..2 {
        let run = pair.run(who);
        assert!(run.job(Kind::Workbench).is_none());
        assert!(run.person(1).unwrap().fallen.is_some());
        assert_eq!(run.person(0).unwrap().flares, before + 3);
    }
}

/// After a boss each of them gets a weapon and a level in the same moment.
#[test]
fn everybody_reads_of_their_own_weapon_and_then_of_their_level() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut banner = world.resource_mut::<Banner>();
        *banner = Banner::default();
        banner.hold(1.0);
        banner.say_learnt(0, "Level 2", "");
        banner.hand(0, Recipe::Scattergun);
        banner.hand(1, Recipe::Longarm);
        banner.say_learnt(1, "Level 3", "");
    });
    let reads = |pair: &Group, who: usize| {
        let banner = pair.computers[who].world().resource::<Banner>();
        banner.of(who).map(|notice| notice.title.clone())
    };
    assert_eq!(
        reads(&pair, 0),
        None,
        "the boss has the picture for itself first"
    );
    pair.wait(1.2);
    assert_eq!(reads(&pair, 0).unwrap(), "SCATTERGUN");
    assert_eq!(reads(&pair, 1).unwrap(), "LONGARM");
    pair.wait(Banner::PRIZE_LASTS + 0.3);
    assert_eq!(reads(&pair, 0).unwrap(), "LEVEL 2");
    assert_eq!(reads(&pair, 1).unwrap(), "LEVEL 3");
}

#[test]
fn a_friend_can_fill_a_crewmates_bench_job() {
    let mut pair = Group::playing();
    let bench = pair
        .run(0)
        .belongings
        .iter()
        .find(|thing| thing.kind == Kind::Workbench)
        .unwrap()
        .tile();
    pair.put(0, bench + 2.0 * Vec2::X, FLOOR, true);
    pair.put(1, bench + Vec2::X, FLOOR, true);
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.wood = 1;
        run.scrap = 2;
        run.on_turn_of(0, |run| run.lay_out(Recipe::Flares));
    });
    // A short press is still for a piece of their own.
    pair.work(1, bench, FLOOR, 0.1);
    assert_eq!(pair.own_page(1), Some(MenuKind::Station(Kind::Workbench)));
    pair.tap(1, KeyCode::Escape);
    assert_eq!(pair.own_page(1), None);
    let before = [0, 1].map(|who| pair.run(0).person(who).unwrap().flares);
    pair.work(1, bench, FLOOR, 1.3);
    pair.wait(0.8);
    for who in 0..2 {
        let run = pair.run(who);
        assert_eq!(run.person(0).unwrap().flares, before[0] + 3);
        assert_eq!(run.person(1).unwrap().flares, before[1]);
        assert!(run.person(0).unwrap().job(Kind::Workbench).is_none());
        assert_eq!((run.wood, run.scrap), (0, 0));
    }
}

#[test]
fn the_works_sound_limit_grows_with_the_crew() {
    let mut run = Run::new(1, Legacy::default());
    assert_eq!(run.sound_limit(), 8.0);
    run.seat([Some(Skin::Miner), Some(Skin::Hiker), None, None]);
    assert_eq!(run.sound_limit(), 12.0);
    run.seat([
        Some(Skin::Miner),
        Some(Skin::Hiker),
        Some(Skin::Hunter),
        Some(Skin::Welder),
    ]);
    assert_eq!(run.sound_limit(), 20.0);
    run.journey = Journey::Docked(Stop::Yard);
    run.make_sound(30.0);
    assert_eq!(run.visitors.sound, 20.0);
}

#[test]
fn only_one_person_can_carry_the_same_workbench() {
    let mut pair = Group::playing();
    let bench = *pair
        .run(0)
        .belongings
        .iter()
        .find(|thing| thing.kind == Kind::Workbench)
        .unwrap();
    for who in 0..2 {
        pair.put(who, bench.tile() + Vec2::X, FLOOR, true);
        pair.computers[who].insert_resource(Cursor::at(project(bench.tile(), FLOOR + 9.0)));
    }
    pair.wait(0.2);
    for who in 0..2 {
        pair.keys(who).press(KeyCode::KeyQ);
    }
    pair.wait(0.2);
    pair.on_all(|world| {
        let mut players = world.query::<&Player>();
        let carrying = players.iter(world).filter_map(|p| p.placing);
        assert_eq!(
            carrying
                .filter(|p| p.what == What::Lifted(bench.id))
                .count(),
            1
        );
    });
}

#[test]
fn placing_the_same_thing_together_neither_duplicates_it_nor_fires_a_shot() {
    for what in [What::Plan(Kind::Stool), What::Unpacked(Kind::Chair)] {
        let mut pair = Group::playing();
        pair.on_all(|world| {
            if let What::Unpacked(kind) = what {
                world.resource_mut::<Run>().unpacked.push(kind);
            }
            for mut player in world.query::<&mut Player>().iter_mut(world) {
                player.placing = Some(Placing::new(what));
            }
        });
        let kind = Placing::new(what).kind(pair.run(0)).unwrap();
        let loaded = pair.run(0).me.gun().unwrap().loaded;
        for (who, y) in [4.5, 6.5].into_iter().enumerate() {
            let app = &mut pair.computers[who];
            app.insert_resource(Cursor::at(project(Vec2::new(1.5, y), FLOOR)));
            app.world_mut()
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Left);
        }
        pair.wait(0.3);
        pair.on_all(|world| {
            let run = world.resource::<Run>();
            assert_eq!(
                run.belongings.iter().filter(|it| it.kind == kind).count(),
                1
            );
            assert!(
                run.people()
                    .all(|person| person.gun().unwrap().loaded == loaded)
            );
            assert!(
                world
                    .query::<&Player>()
                    .iter(world)
                    .all(|p| p.placing.is_none())
            );
        });
    }
}

#[test]
fn furniture_goes_beside_a_friend_instead_of_on_top_of_them() {
    let mut pair = Group::playing();
    pair.clear_the_deck();
    let here = Vec2::new(1.5, 4.5);
    pair.put(0, here, FLOOR, true);
    pair.put(1, here + Vec2::Y * 2.0, FLOOR, true);
    pair.on_all(|world| {
        world.resource_mut::<Run>().unpacked.push(Kind::Chair);
        let mut players = world.query_filtered::<&mut Player, Allow<Away>>();
        for mut player in players.iter_mut(world).filter(|p| p.who == 1) {
            player.placing = Some(Placing::new(What::Unpacked(Kind::Chair)));
        }
    });
    pair.work(1, here, FLOOR - 9.0, 0.2);
    for who in 0..2 {
        let chair = pair
            .run(who)
            .belongings
            .iter()
            .find(|it| it.kind == Kind::Chair)
            .unwrap();
        assert_ne!(chair.place.cell, here.floor().as_ivec2());
        assert!(chair.place.pos(Kind::Chair).tile.distance(here) < 1.5);
    }
}

#[test]
fn a_lesson_waits_until_both_have_their_hands_free() {
    let mut pair = Group::playing();
    pair.clear_the_deck();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire.fuel = 50.0;
        run.trips = 1;
        run.rival = Rival::new(run.legacy).resting();
        run.win_lesson();
        run.journey = Journey::leg(Stop::Post, 40.0);
        let mut players = world.query_filtered::<&mut Player, Allow<Away>>();
        for mut player in players.iter_mut(world) {
            player.leap = None;
            player.placing = (player.who == 1).then(|| Placing::new(What::Plan(Kind::Workbench)));
        }
    });
    pair.wait(3.0);
    assert_eq!([pair.page(0), pair.page(1)], [None; 2]);
    pair.on_all(|world| {
        let mut players = world.query_filtered::<&mut Player, Allow<Away>>();
        for mut player in players.iter_mut(world) {
            player.placing = None;
        }
    });
    pair.wait(2.0);
    assert_eq!([pair.page(0), pair.page(1)], [Some(MenuKind::Learn); 2]);
}

fn with_lists(pair: &mut Group) {
    use bevy::ecs::system::RunSystemOnce;

    for app in &mut pair.computers {
        app.init_resource::<Assets<Font>>().add_systems(
            Update,
            (
                crate::hud::lists::show_lists,
                crate::hud::friend::show_places,
            )
                .chain()
                .after(crate::steps::run_steps),
        );
        app.world_mut()
            .run_system_once(crate::hud::load_font)
            .unwrap();
    }
}

fn sees(pair: &mut Group, who: usize, line: &str) {
    let world = pair.computers[who].world_mut();
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .any(|text| text.0 == line),
        "player {who} should see {line}"
    );
}

#[test]
fn a_guest_sees_their_own_loadout_rank_and_trim() {
    let mut computers = [SMOOTH; 2].map(computer);
    let mut previous = Run::new(1, Legacy::default());
    previous.ending = Some(Ending::Frozen);
    previous.trips = 1;
    let guest = Legacy::after(&previous);
    computers[1].world_mut().resource_mut::<Run>().legacy = guest;
    previous.trips = u32::from(previous.legacy.progress.next().unwrap());
    previous.learn(Card::Perk(Perk::Skin));
    computers[0].world_mut().resource_mut::<Run>().legacy = Legacy::after(&previous);
    let mut pair = Group::meet(3, 0, 4, computers);
    with_lists(&mut pair);
    pair.wait(0.5);
    sees(&mut pair, 0, "Legacy    Rank 2");
    sees(&mut pair, 1, "Legacy    Rank 1");
    pair.tap(1, KeyCode::KeyW);
    pair.tap(1, KeyCode::Enter);
    sees(&mut pair, 1, "LEGACY  1");
    sees(&mut pair, 1, "0 / 1 equipped");
    sees(&mut pair, 1, "Your Copper cuffs and dial");
    sees(&mut pair, 1, "Glacier at rank 2");
    let left = guest.progress.next().unwrap();
    sees(&mut pair, 1, &format!("{left} marks to next slot"));
}

#[test]
fn the_pause_page_says_who_leaves_and_whether_time_is_running() {
    let mut pair = Group::playing();
    with_lists(&mut pair);
    pair.tap(1, KeyCode::Escape);
    sees(&mut pair, 1, "GAME STILL RUNNING");
    sees(&mut pair, 1, "Leave game");
    let row = MenuKind::Pause
        .choices()
        .iter()
        .position(|choice| *choice == Choice::GiveUp)
        .unwrap();
    pair.click_as(1, row);
    sees(&mut pair, 1, "Leave game?");
    pair.tap(0, KeyCode::Escape);
    sees(&mut pair, 0, "End round for all");
    pair.click(row);
    sees(&mut pair, 0, "End round for all?");
    sees(&mut pair, 1, "PAUSE");
    pair.tap(1, KeyCode::Escape);
    sees(&mut pair, 0, "GAME STILL RUNNING");
}

#[test]
fn the_host_can_retire_the_crew_after_eight_departures() {
    let mut pair = among(2);
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 7;
        assert_eq!(run.pause_ending(), Ending::GaveUp);
        run.trips = 8;
    });
    pair.give_up();
    assert_eq!(pair.screen(), Screen::Over);
    for seat in 0..2 {
        let run = pair.run(seat);
        assert_eq!(run.ending, Some(Ending::Retired));
        assert_eq!(run.legacy.given_up, 0);
        assert_eq!(pair.party(seat).reward.unwrap().1.slots(), 2);
    }
}

#[test]
fn a_page_is_for_one_and_the_world_waits_for_both() {
    let mut pair = Group::playing();
    let hour = |pair: &Group| match pair.run(0).journey {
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

#[test]
fn a_guest_can_change_their_own_skills_before_another_player_joins() {
    use crate::learn::Card;
    let mut computers = [SMOOTH; 3].map(computer);
    for (app, perk) in computers
        .iter_mut()
        .zip([Perk::Hands, Perk::Skin, Perk::Coat])
    {
        let mut previous = Run::new(1, Legacy::default());
        previous.trips = 1;
        previous.ending = Some(Ending::Frozen);
        previous.learn(Card::Perk(perk));
        previous.learn(Card::Perk(Perk::Legs));
        app.world_mut().resource_mut::<Run>().legacy = Legacy::after(&previous);
    }
    let mut group = Group::apart(3, computers.into());
    with_telephones(&mut group);
    group.join(1, 0, way_for(4));
    group.wait(0.5);
    assert_eq!(group.run(0).person(1).unwrap().warmth, 125.0);
    group.tap(1, KeyCode::KeyW);
    group.tap(1, KeyCode::Enter);
    assert_eq!(group.own_page(1), Some(MenuKind::Legacy));
    group.tap(1, KeyCode::Enter);
    group.tap(1, KeyCode::KeyS);
    group.tap(1, KeyCode::Enter);
    group.join(2, 0, way_for(4));
    group.wait(0.5);
    group.wait_until_playing();
    group.wait(1.5);
    for who in 0..3 {
        let run = group.run(who);
        assert_eq!(run.person(0).unwrap().perks, [Perk::Hands]);
        assert_eq!(run.person(1).unwrap().perks, [Perk::Legs]);
        assert_eq!(run.person(2).unwrap().perks, [Perk::Coat]);
        assert!(run.person(1).unwrap().warmth <= 100.0);
        assert!(run.people().all(|person| person.lessons == 0));
    }
    group.hang_up(1);
    group.wait(0.5);
    assert_eq!(group.run(1).legacy.progress.starting_skills(), [Perk::Legs]);
}

#[test]
fn a_guest_taking_another_guests_place_keeps_their_own_skills() {
    let mut computers = [SMOOTH; 4].map(computer);
    let mut previous = Run::new(1, Legacy::default());
    previous.ending = Some(Ending::Frozen);
    previous.trips = 1;
    previous.learn(Card::Perk(Perk::Skin));
    computers[2].world_mut().resource_mut::<Run>().legacy = Legacy::after(&previous);
    previous.trips = 8;
    previous.learn(Card::Perk(Perk::Hands));
    let replacement = Legacy::after(&previous);
    computers[3].world_mut().resource_mut::<Run>().legacy = replacement;

    let mut group = Group::apart(7, computers.into());
    group.join(1, 2, way_for(6));
    group.wait(0.5);
    group.set_off();
    group.wait(1.);
    group.join(2, 2, way_for(4));
    group.wait(1.);
    group.give_up();
    // Replace the waiting guest while the host's request to play again is on the way.
    group.keys(0).press(KeyCode::Enter);
    group.tick();
    group.hang_up(2);
    group.keys(0).release(KeyCode::Enter);
    group.wait(0.05);
    group.join(3, 2, way_for(4));
    group.wait(1.);
    let seat = group.party(3).me;
    assert!(seat > 0);
    for who in [0, 1, 3] {
        assert_eq!(
            group.run(who).person(seat).unwrap().perks,
            [Perk::Skin, Perk::Hands]
        );
    }
    group.tap(3, KeyCode::KeyW);
    group.tap(3, KeyCode::Enter);
    assert_eq!(group.page(3), Some(MenuKind::Legacy));
    group.tap(3, KeyCode::Enter);
    group.hang_up(3);
    group.wait(0.5);
    let mut expected = replacement.progress;
    assert!(expected.toggle(Perk::Skin));
    assert_eq!(group.run(3).legacy.progress, expected);
}

#[test]
fn a_shared_legacy_gives_guests_new_skills_without_copying_the_hosts_old_ones() {
    let mut computers = [SMOOTH; 2].map(computer);
    let mut previous = Run::new(1, Legacy::default());
    previous.trips = 2;
    previous.learn(Card::Perk(Perk::Skin));
    previous.ending = Some(Ending::Frozen);
    computers[0].world_mut().resource_mut::<Run>().legacy = Legacy::after(&previous);
    let mut pair = Group::meet(3, 0, 4, computers);
    pair.wait(0.5);
    pair.wait_until_playing();
    pair.wait(1.0);
    pair.tap(0, KeyCode::Escape);
    pair.wait(1.5);
    let trim = |who: usize| pair.computers[who].world().resource::<Own>().trim;
    assert_eq!(trim(0), Some(Trim::Copper));
    assert_eq!(trim(1), None);
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        assert_eq!(run.person(0).unwrap().perks, [Perk::Skin]);
        assert!(run.person(1).unwrap().perks.is_empty());
        run.on_turn_of(1, |run| run.learn(Card::Perk(Perk::Hands)));
        run.trips = 6;
        run.ending = Some(Ending::Killed);
    });
    pair.wait(6.0);
    assert_eq!(pair.screen(), Screen::Over);
    assert_eq!(pair.run(0).legacy, pair.run(1).legacy);
    assert_eq!(pair.run(0).legacy.progress.used(), 2);
    let (_, guest) = pair.party(1).reward.unwrap();
    assert_eq!(guest.slots(), 1);
    assert_eq!(Trim::worn(guest), Some(Trim::Copper));
    pair.hang_up(1);
    pair.wait(0.5);
    let own = pair.run(1).legacy;
    assert_eq!(own.progress, guest);
    assert_eq!(own.rounds, 0);
    assert_eq!(own.progress.learned(Perk::Skin), 0);
    assert_eq!(own.progress.starting_skills(), vec![Perk::Hands]);
}

/// The one who reads on is not disturbed by the one who has chosen, and the world waits only for both.
#[test]
fn each_takes_a_card_of_their_own() {
    let mut pair = Group::playing();
    pair.clear_the_deck();
    pair.on_all(|world| world.resource_mut::<Run>().win_lesson());
    for _ in 0..60 * 20 {
        pair.tick();
        if [0, 1].map(|who| pair.page(who)) == [Some(MenuKind::Learn); 2] {
            break;
        }
    }
    let left = |pair: &Group| match pair.run(0).journey {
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
        let mut pair = Group::playing();
        pair.clear_the_deck();
        pair.on_all(|world| {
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

#[test]
fn nobody_lands_on_a_car_cut_loose_mid_jump() {
    let mut pair = Group::playing();
    pair.on_all(|world| world.resource_mut::<Run>().rival.is_called = true);
    pair.wait(6.0);
    pair.clear_the_deck();
    let cars = pair.run(0).rival.cars;
    let lever = Vec2::new(9.0, car_start(cars - 1) - 0.8);
    let start = Vec2::new(3.5, car_start(cars - 1) + 7.5);
    pair.put(0, lever - Vec2::Y * 0.8, FLOOR, false);
    pair.put(1, start, FLOOR, true);
    pair.computers[0].insert_resource(Cursor::at(project(lever, FLOOR + 9.0)));
    pair.keys(0).press(KeyCode::KeyE);
    pair.wait(1.1);
    pair.keys(1).press(KeyCode::Space);
    pair.wait(0.18);
    pair.on_all(|world| {
        let mut players = world.query::<&Player>();
        assert!(players.iter(world).any(|p| p.who == 1 && p.leap.is_some()));
    });
    pair.keys(1).release(KeyCode::Space);
    pair.wait(0.8);
    pair.keys(0).release(KeyCode::KeyE);
    assert_eq!(pair.run(0).rival.cars, cars - 1);
    pair.on_all(|world| {
        let mut players = world.query::<(&Player, &Pos)>();
        let (p, at) = players.iter(world).find(|(p, _)| p.who == 1).unwrap();
        assert!(p.aboard && p.leap.is_none() && at.tile == start);
    });
}

/// The one at the lever stays, and so does whoever stands beside them. Nobody else does.
#[test]
fn a_car_takes_who_stands_on_it_when_it_is_cut_loose() {
    let mut group = among(3);
    group.on_all(|world| world.resource_mut::<Run>().rival.is_called = true);
    group.wait(6.0);
    group.clear_the_deck();
    let cars = group.run(0).rival.cars;
    let start = car_start(cars - 1);
    let lever = Vec2::new(9.0, start - 0.8);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.for_each(|run| run.me.bag = vec![Loot::Wood; 3]);
    });
    group.put(0, lever - Vec2::Y * 0.8, FLOOR, false);
    group.put(1, lever - Vec2::X, FLOOR, false);
    group.put(2, Vec2::new(8.0, start + 1.0), FLOOR, false);
    group.work(0, lever, FLOOR, 1.6);
    assert_eq!(group.run(0).rival.cars, cars - 1);
    let gone = [0, 1, 2].map(|who| group.run(1).is_gone(who));
    assert_eq!(gone, [false, false, true]);
    let bags = [0, 1, 2].map(|who| group.run(1).person(who).unwrap().bag.len());
    assert_eq!(bags, [3, 3, 0]);
    // The others are still over there when the tracks split, so nobody is left.
    group.on_all(|world| world.resource_mut::<Run>().rival.phase = Some(Phase::Beside(0.2)));
    group.wait(0.5);
    assert!(group.run(2).ending.is_some());
    assert!(group.are_together());
}

/// Somebody is over there when the tracks split, and the other one at home.
#[test]
fn the_other_train_takes_who_is_over_there_and_gives_them_back() {
    let mut pair = Group::playing();
    pair.on_all(|world| world.resource_mut::<Run>().rival.is_called = true);
    pair.wait(6.0);
    assert!(pair.run(0).rival.is_beside());
    pair.clear_the_deck();
    pair.put(1, Vec2::new(8.0, 4.5), FLOOR, false);
    pair.on_all(|world| world.resource_mut::<Run>().rival.phase = Some(Phase::Beside(0.2)));
    pair.wait(1.0);
    assert_eq!(pair.run(0).ending, None);
    assert_eq!(pair.run(1).me.fallen, Some(Ending::CarriedOff));
    assert!(pair.run(0).is_gone(1), "it is still in the picture");
    pair.wait(5.0);
    assert!(!pair.run(0).is_gone(1) && lies(pair.run(0), 1));
    assert!(!pair.run(0).waits_for_mate(), "at the door");
}

#[test]
fn whoever_joins_can_hang_up_as_long_as_nobody_answers() {
    let mut guest = computer(SMOOTH);
    guest.add_systems(Update, use_telephone.before(crate::party::keep_in_touch));
    (0..5).for_each(|_| guest.update());
    let (link, _notes, _tell) = Link::loose();
    let world = guest.world_mut();
    world.resource_mut::<Party>().call(link);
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
    let mut pair = Group::playing();
    pair.ends[0].says(News::Note(1, Note::Ping));
    pair.wait(0.5);
    // The host goes on alone, and the guest is told.
    assert!(!pair.party(0).is_together() && !pair.party(1).is_together());
    assert_eq!(pair.run(0).players(), 1);
    assert_eq!(pair.screen_of(0), Screen::Playing);
    assert!(pair.party(1).is_alone() && pair.party(1).news().contains("Connection lost"));
    let mut pair = Group::playing();
    pair.ends[1].says(News::Note(0, Note::Ping));
    pair.wait(0.5);
    assert!(pair.party(1).is_alone() && !pair.party(0).is_together());
}

#[test]
fn nobody_drives_off_in_the_step_in_which_the_other_one_goes_out() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        // A stopped train needs a platform to land on.
        world.resource_mut::<Ground>().stop = Some(Stop::Post);
        world.resource_mut::<Run>().journey = Journey::Docked(Stop::Post);
    });
    pair.clear_the_deck();
    pair.put(0, Vec2::new(TRAIN_WIDTH - 0.8, 7.2), FLOOR, true);
    pair.wait(0.5);
    let is_aboard = |pair: &mut Group| {
        let world = pair.computers[1].world_mut();
        let mut players = world.query::<&Player>();
        players.iter(world).all(|player| player.aboard)
    };
    pair.keys(0).press(KeyCode::Space);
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
    let mut pair = Group::playing();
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
    let mut pair = Group::meet(9, 0, 4, computers);
    pair.wait(0.2);
    pair.set_off();
    pair.wait(1.5);
    assert_eq!(pair.screen(), Screen::Playing);
    assert_eq!(pair.run(1).legacy, Legacy::default());
    pair.ends[1].says(News::Gone(None));
    let app = &mut pair.computers[1];
    (0..20).for_each(|_| app.update());
    let world = app.world_mut();
    assert_eq!(*world.resource::<State<Screen>>().get(), Screen::Title);
    assert_eq!(world.resource::<Party>().news(), "The host has left.");
    let run = world.resource::<Run>();
    assert_eq!((run.players(), run.legacy), (1, own));
    assert!(!world.resource::<Opening>().seen);
    assert_eq!(world.query::<&Player>().iter(world).count(), 1);
}

#[test]
fn pit_two_hands_on_one_valve_wake_just_two_miners_and_mount_one_shared_drill() {
    use crate::pit::{Cart, Drill, Track};

    let mut pair = Group::meet(3, 0, 4, [SMOOTH; 2].map(computer));
    pair.wait(0.2);
    assert_eq!(
        pair.screen(),
        Screen::Title,
        "joining cannot start practice"
    );
    pair.tap(0, KeyCode::Digit1);
    pair.wait(12.0);
    assert_eq!(pair.run(0).journey, Journey::Docked(Stop::Pit));
    assert!(pair.run(0).tries.is_used);
    pair.clear_the_deck();
    let coal = pair.run(0).coal;
    let valve = Vec2::new(22.5, 0.5);
    pair.put(0, Vec2::new(19.5, 1.5), 0.0, false);
    pair.put(1, valve - Vec2::X, 0.0, false);
    // The guest starts on coal. Changing the points must cancel that partial hold.
    pair.computers[1].insert_resource(Cursor::at(project(valve, 9.0)));
    pair.wait(0.1);
    pair.keys(1).press(KeyCode::KeyE);
    pair.wait(0.5);
    pair.work(0, Vec2::new(19.5, 0.5), 0.0, 0.1);
    pair.wait(0.2);
    pair.keys(1).release(KeyCode::KeyE);
    pair.wait(0.2);
    assert_eq!(pair.run(0).cart, Cart::Set(Track::Spur));
    pair.put(0, valve + Vec2::Y, 0.0, false);
    pair.on_all(|world| {
        world.insert_resource(Cursor::at(project(valve, 9.0)));
    });
    pair.wait(0.1);
    for who in 0..2 {
        pair.keys(who).press(KeyCode::KeyE);
    }
    pair.wait(1.2);
    for who in 0..2 {
        pair.keys(who).release(KeyCode::KeyE);
    }
    pair.on_all(|world| {
        assert_eq!(world.query::<&Stranger>().iter(world).count(), 2);
    });
    pair.clear_the_deck();
    // Somebody at the lever cannot throw away the cart while it is still on the line.
    pair.put(0, Vec2::new(2.5, 2.5), FLOOR, true);
    assert!(!pair.run(0).can_drive_off());
    pair.work(0, Vec2::new(3.6, 1.5), FLOOR, 1.0);
    assert!(pair.run(0).waits_for_cart());
    assert!(pair.run(0).is_docked());
    pair.wait(2.0);
    assert_eq!(pair.run(0).cart, Cart::Breached);
    assert!(pair.run(0).can_drive_off());
    pair.put(1, Vec2::new(19.5, 4.5), 0.0, false);
    pair.work(1, Vec2::new(19.5, 5.5), 0.0, 1.2);
    pair.level();
    assert!(pair.are_together());
    for who in 0..2 {
        assert_eq!(pair.run(who).drill, Drill::Mounted { ready_on: 1 });
        assert_eq!(pair.run(who).coal, coal);
    }

    // The guest fitted it. The host takes the train through the ice.
    let scrap = pair.run(0).scrap;
    pair.put(0, Vec2::new(2.6, 1.6), FLOOR, true);
    pair.put(1, Vec2::new(1.5, 5.5), FLOOR, true);
    pair.work(0, Vec2::new(3.4, 0.6), FLOOR, 0.1);
    assert_eq!(pair.page(0), Some(MenuKind::Routes));
    pair.tap(0, KeyCode::Enter);
    pair.wait(9.0);
    assert_eq!(pair.run(0).drill, Drill::IceAhead);
    pair.work(0, Vec2::new(2.3, 0.08), FLOOR, 0.1);
    pair.wait(10.0);
    pair.level();
    assert!(pair.are_together());
    let sums = [0, 1].map(|who| add_up(pair.computers[who].world_mut()));
    assert_eq!(sums[0], sums[1]);
    for who in 0..2 {
        assert_eq!(pair.run(who).scrap, scrap + 4);
        assert_eq!(pair.run(who).drill, Drill::Mounted { ready_on: 4 });
    }
}

/// Both do something at the places that only one stop has, with whoever lives there around them.
#[test]
fn what_single_stops_have_happens_on_both_computers() {
    for stop in [
        Stop::Signals,
        Stop::Lake,
        Stop::Express,
        Stop::Village,
        Stop::Glasshouse,
        Stop::Camp,
        Stop::Pit,
    ] {
        let mut pair = Group::playing();
        pair.on_all(|world| {
            let mut run = world.resource_mut::<Run>();
            run.trips = 5;
            run.for_each(|run| run.me.lessons = 0);
            run.tries.is_unhurt = true;
            run.journey = Journey::leg(stop, 9.0);
            run.for_each(|run| run.me.bag = vec![Loot::Coal; 10]);
        });
        pair.wait(14.0);
        let mut at = Vec2::new(16.5, 7.5);
        pair.on_all(|world| {
            let mut options = world.query::<(&Action, &Pos)>();
            let mut options = options.iter(world);
            let found = options
                .find(|(it, _)| matches!(it, Action::Mains | Action::Winch | Action::Brazier));
            at = found.map_or(at, |(_, there)| there.tile);
        });
        pair.put(0, at + Vec2::new(0.0, 1.0), 0.0, false);
        pair.put(1, at + Vec2::new(-3.0, 1.0), 0.0, false);
        pair.work(0, at, 0.0, 1.5);
        pair.wait(12.0);
        assert!(pair.are_together(), "{stop:?}");
    }
}

/// Two, and in one of the places three, who press anything at stops where something moves by itself, burns
/// down or sleeps.
#[test]
fn whoever_presses_anything_at_the_places_with_a_prize_stays_in_the_same_world() {
    let play = |count: usize, stop: Stop| {
        let seed = stop as u64;
        let mut computers = one_has_played_alone(count, seed);
        for app in &mut computers {
            app.insert_resource(Always(stop));
        }
        let mut random = Random::new(Group::meet(seed, 6, 6, computers));
        random.play(120);
        assert_eq!(random.players(), vec![count; count], "{stop:?}");
        assert!(random.compared(count) > 400, "{stop:?}");
        assert!(random.seen.stops > 0, "{stop:?}: {:?}", random.seen);
    };
    let places = [(2, Stop::Glasshouse), (3, Stop::Camp), (2, Stop::Pit)];
    let threads = places.map(|(count, stop)| std::thread::spawn(move || play(count, stop)));
    threads.into_iter().for_each(|it| it.join().unwrap());
}

#[test]
fn a_second_player_holding_the_institute_switch_leaves_both_at_the_switch() {
    let mut pair = Group::playing();
    let stop = Stop::Laboratory;
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire = Fire::burning(200.);
        run.tries.is_unhurt = true;
        run.journey = Journey::leg(stop, 6.);
    });
    pair.wait(8.);
    pair.clear_the_deck();
    let switch = crate::stops::districts::point(stop, b'!').unwrap();
    let beside = switch + Vec2::Y;
    pair.put(0, beside, 0., false);
    pair.put(1, beside, 0., false);
    pair.work(0, switch, 0., 0.2);
    assert!(pair.run(0).expedition.active);
    pair.work(1, switch, 0., 0.8);
    pair.wait(2.6);
    pair.on_all(|world| {
        for (player, at) in world.query::<(&Player, &Pos)>().iter(world) {
            assert!(
                at.tile.distance(beside) < 0.2,
                "seat {} at {:?}",
                player.who,
                at.tile
            );
        }
    });
    assert!(pair.are_together());
}

#[test]
fn two_hands_on_the_same_control_open_a_single_cache_for_the_crew() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.0);
        run.tries.is_unhurt = true;
        run.for_each(|run| run.me.lessons = 0);
        run.journey = Journey::leg(Stop::Village, 6.);
    });
    pair.wait(8.);
    pair.clear_the_deck();
    let total = |run: &Run| run.people().map(|p| p.embers).sum::<u32>();
    let before = total(pair.run(0));
    for symbol in *b"!?" {
        let at = crate::stops::districts::point(Stop::Village, symbol).unwrap();
        let ground = pair.computers[0].world().resource::<Ground>();
        let beside = [Vec2::Y, Vec2::X, Vec2::NEG_X, Vec2::NEG_Y]
            .into_iter()
            .map(|side| at + side)
            .find(|tile| ground.is_open(tile.floor().as_ivec2(), false))
            .unwrap();
        pair.put(0, beside, 0., false);
        pair.put(1, beside, 0., false);
        pair.on_all(|world| {
            world.insert_resource(Cursor::at(project(at, 9.)));
        });
        pair.wait(0.3);
        for who in 0..2 {
            pair.keys(who).press(KeyCode::KeyE);
        }
        pair.wait(0.2);
        pair.release_everything();
        pair.wait(1.);
        for who in 0..2 {
            assert!(pair.run(who).expedition.active);
            assert_eq!(pair.run(who).expedition.opened, symbol == b'?');
            let book = pair.computers[who].world().resource::<Trophies>();
            assert_eq!(book.stamped(Stop::Village), symbol == b'?');
        }
    }
    for who in 0..2 {
        assert_eq!(total(pair.run(who)), before + 3);
        assert_eq!(pair.run(who).kit.chosen(who), Some(Land::Woods));
    }
    for who in 0..2 {
        pair.keys(who).press(KeyCode::KeyC);
        pair.wait(0.25);
        pair.release_everything();
        for client in 0..2 {
            let field = &pair.run(client).expedition.field;
            assert_eq!(field.active(who), Some(Land::Woods));
            assert!(!field.ready(who));
            assert_eq!(field.ready(1), who == 0);
        }
    }
    assert!(pair.are_together());
    pair.hang_up(1);
    pair.wait(0.5);
    let field = &pair.run(0).expedition.field;
    assert_eq!(field.active(0), Some(Land::Woods));
    assert_eq!(field.active(1), None);
}

/// One stands in the dark under the roof and takes the core, while the other one sees it from the train.
#[test]
fn one_takes_the_core_and_the_other_one_sees_the_same_world() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.0);
        run.journey = Journey::leg(Stop::Station, 12.0);
    });
    pair.wait(14.0);
    assert_eq!(pair.run(0).journey, Journey::Docked(Stop::Station));
    let core = MAP_CORNER.as_vec2() + PIT_AT;
    pair.put(1, Vec2::new(2.0, 5.0), FLOOR, true);
    pair.put(0, core + Vec2::new(-1.6, 0.5), 0.0, false);
    pair.work(0, core, 0.0, 3.0);
    for who in [0, 1] {
        assert_eq!(pair.run(who).station.carrier(), Some(0));
    }
    pair.keys(0).press(KeyCode::KeyA);
    pair.wait(4.0);
    assert!(pair.are_together(), "they turn round");
    pair.wait(8.0);
    assert!(pair.are_together(), "and more of them come");
}

/// Give the carrier a chance to fight without leaving the core behind.
#[test]
fn the_crew_can_pass_the_core_between_them() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.);
        run.journey = Journey::leg(Stop::Station, 12.);
    });
    pair.wait(14.);
    let core = MAP_CORNER.as_vec2() + PIT_AT;
    pair.put(0, core + Vec2::new(-1.6, 0.5), 0., false);
    pair.put(1, core + Vec2::new(-1.6, 1.5), 0., false);
    pair.work(0, core, 0., 2.8);
    assert_eq!(pair.run(0).station.carrier(), Some(0));
    pair.computers[0]
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Right);
    pair.wait(0.13);
    pair.computers[0]
        .world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .release(MouseButton::Right);
    pair.wait(0.15);
    for who in 0..2 {
        assert_eq!(pair.run(who).station.objective(), Some(Works::Case));
    }
    let world = pair.computers[1].world_mut();
    let mut things = world.query::<(&Action, &Pos)>();
    let case = things
        .iter(world)
        .find(|(target, _)| **target == Action::Works(Works::Case))
        .unwrap()
        .1
        .tile;
    pair.work(1, case, 0., 0.12);
    for who in 0..2 {
        assert_eq!(pair.run(who).station.carrier(), Some(1));
    }
    assert!(pair.are_together());
}

/// Everybody can press what is on the pages about the friends.
fn with_telephones(group: &mut Group) {
    for app in &mut group.computers {
        app.add_systems(Update, use_telephone.before(crate::party::keep_in_touch));
    }
}

#[test]
fn the_host_goes_on_without_one_who_is_silent_but_not_because_of_a_hiccup() {
    let mut group = among(4);
    with_telephones(&mut group);
    let line = group.ends[2].line.take();
    group.wait(1.5);
    assert_eq!(group.party(0).waits_for(), Some(2));
    assert_eq!(group.party(0).can_go_on_without(), None);
    group.tap(0, KeyCode::Escape);
    group.ends[2].line = line;
    group.wait(1.0);
    assert!(group.are_together(), "it was only a hiccup");
    // The pause that ESC has opened meanwhile.
    group.tap(0, KeyCode::Escape);
    group.wait(0.5);
    assert_eq!((group.page(0), group.run(0).players()), (None, 4));
    group.ends[2].line = None;
    group.wait(3.5);
    assert_eq!(group.party(0).can_go_on_without(), Some(2));
    assert_eq!(group.party(1).can_go_on_without(), None);
    group.tap(0, KeyCode::Escape);
    group.wait(0.5);
    for who in [0, 1, 3] {
        assert_eq!(group.screen_of(who), Screen::Playing);
        assert_eq!(group.run(who).taken().collect::<Vec<_>>(), [0, 1, 3]);
        assert_eq!(group.page(who), None);
    }
}

#[test]
fn whoever_dies_at_the_door_is_not_called_in() {
    let mut group = Group::with_one_at_the_door();
    group.wait(5.0);
    assert_eq!(group.party(0).at_the_door(), 1, "they answer");
    // The game crashes and comes back, and the host never hears of it.
    group.ends[2].line = None;
    group.hang_up(2);
    group.wait(4.0);
    assert_eq!(group.party(0).at_the_door(), 0);
    group.join(2, 0, way_for(4));
    group.wait(1.0);
    assert_eq!(group.party(0).at_the_door(), 1, "once, and not twice");
    group.give_up();
    group.tap(0, KeyCode::Enter);
    let steps = group.steps(0);
    group.wait(2.0);
    assert!(group.are_together() && group.steps(0) != steps);
    assert_eq!(group.party(0).waits_for(), None);
    for who in 0..3 {
        assert_eq!(group.run(who).players(), 3);
    }
}

#[test]
fn one_of_four_who_crashes_and_comes_back_waits_at_the_door() {
    let mut group = among(4);
    group.ends[1].line = None;
    group.wait(2.0);
    group.hang_up(1);
    group.join(1, 0, way_for(4));
    group.wait(2.0);
    assert!(group.party(1).news().contains("You join the next one"));
    let mut party = group.computers[0].world_mut().resource_mut::<Party>();
    party.go_on_without(1);
    group.wait(0.5);
    // And once more, now that they had been at the door.
    group.ends[1].line = None;
    group.hang_up(1);
    group.wait(4.0);
    group.join(1, 0, way_for(4));
    group.wait(0.5);
    group.give_up();
    group.tap(0, KeyCode::Enter);
    group.wait(1.0);
    assert!(group.are_together());
    assert_eq!((group.party(1).me, group.run(0).players()), (1, 4));
}

/// The round may begin in the very moment in which they come.
#[test]
fn whoever_comes_while_the_host_begins_is_in_or_reads_that_they_wait() {
    for gap in 0..12 {
        let mut group = Group::apart(7, [SMOOTH; 3].map(computer).into());
        group.join(1, 0, way_for(8));
        group.wait(1.0);
        group.tap(0, KeyCode::Enter);
        group.keys(0).press(KeyCode::Enter);
        (0..gap).for_each(|_| group.tick());
        group.join(2, 0, way_for(4));
        group.wait(0.2);
        group.keys(0).release(KeyCode::Enter);
        group.wait(2.0);
        let party = group.party(2);
        let waits = party.news().contains("A round is running");
        assert!(party.is_together() || waits, "{gap} {:?}", party.news());
    }
}

#[test]
fn whoever_waits_at_the_door_hears_that_the_host_has_left() {
    let mut group = Group::with_one_at_the_door();
    group.wait(1.0);
    group.hang_up(0);
    group.wait(1.0);
    for who in [1, 2] {
        assert_eq!(group.party(who).news(), "The host has left.");
    }
}

/// The host stops at the same key as those to whom it has passed them on.
#[test]
fn only_whoever_floods_the_others_goes() {
    let mut group = among(3);
    let session = group.party(0).number();
    for _ in 0..400 {
        let keys = Note::Keys {
            session,
            seat: 1,
            deeds: Deeds::default(),
            in_store: 4,
        };
        group.ends[0].says(News::Note(1, keys));
    }
    group.wait(8.0);
    assert!(group.party(1).is_alone());
    for who in [0, 2] {
        assert!(group.party(who).is_together());
        assert_eq!(group.run(who).taken().collect::<Vec<_>>(), [0, 2]);
    }
}

#[test]
fn the_keys_count_sooner_when_the_slowest_one_has_left() {
    let mut group = Group::apart(7, [SMOOTH; 4].map(computer).into());
    for (who, slowest, delay) in [(1, 1, 3), (2, 6, 14), (3, 1, 4)] {
        group.join(who, slowest, way_for(delay));
    }
    group.wait(1.0);
    group.set_off();
    group.wait(1.0);
    let before = group.party(0).delay();
    assert_eq!(before, 15);
    group.hang_up(2);
    group.wait(3.0);
    let after = [0, 1, 3].map(|who| group.party(who).delay());
    assert_eq!(after, [5; 3]);
    group.hang_up(1);
    group.hang_up(3);
    group.wait(3.0);
    assert_eq!(group.party(0).delay(), 1, "nobody to wait for");
    assert_eq!(group.run(0).players(), 1);
}

/// Nobody waits at every step for a line that got slower, and one hiccup is no such line.
#[test]
fn the_keys_count_later_while_a_line_is_slow() {
    let mut group = Group::meet(31, 0, 4, [SMOOTH; 3].map(computer));
    group.wait(0.5);
    group.set_off();
    group.wait_until_playing();
    let before = group.party(0).delay();
    for _ in 0..40 {
        group.tick_those(|party| party.is_host());
    }
    group.wait(3.0);
    assert_eq!(group.party(0).delay(), before, "after one hiccup");

    group.ends[2].slowest = 9;
    group.wait(15.0);
    let slow = group.party(0).delay();
    assert!(slow > before, "{slow}");
    let steps = group.steps(0);
    group.wait(5.0);
    let steps = group.steps(0) - steps;
    assert!(steps > 280, "only {steps} steps in five seconds");

    group.ends[2].slowest = 0;
    group.wait(21.0 * (slow - before + 2) as f32);
    group.level();
    let after = [0, 1, 2].map(|who| group.party(who).delay());
    assert_eq!(after, [before; 3]);
    assert!(group.are_together());
}

/// The world stays the same on all computers, whatever is on its way when the keys begin to count later.
#[test]
fn somebody_can_leave_just_when_the_keys_begin_to_count_later() {
    for gap in 0..12 {
        let mut group = Group::meet(41 + gap, 0, 4, [SMOOTH; 4].map(computer));
        group.wait(0.5);
        group.set_off();
        group.wait_until_playing();
        for who in [1, 2] {
            group.ends[who].slowest = 12;
        }
        let is_shift = |(_, note): &(Ticks, Note)| matches!(note, Note::Shift { .. });
        let mut ticks = 0;
        while !group.ends[1].down.iter().any(is_shift) {
            group.keys(1).press(KeyCode::KeyD);
            group.tick();
            ticks += 1;
            assert!(ticks < 60 * 20, "the keys never count later");
        }
        (0..gap).for_each(|_| group.tick());
        group.hang_up(2 + gap as usize % 2);
        group.wait(4.0);
        group.level();
        let left: Vec<usize> = (0..4).filter(|who| *who != 2 + gap as usize % 2).collect();
        let delays: Vec<u32> = left.iter().map(|who| group.party(*who).delay()).collect();
        let sums: Vec<u64> = left
            .iter()
            .map(|who| add_up(group.computers[*who].world_mut()))
            .collect();
        assert_eq!(group.run(0).players(), 3, "{gap}");
        assert!(delays.iter().all(|it| *it == delays[0]), "{gap} {delays:?}");
        assert!(sums.iter().all(|it| *it == sums[0]), "{gap}");
    }
}

#[test]
fn rounds_that_the_host_plays_on_alone_are_remembered() {
    let mut pair = Group::meet(9, 0, 4, [SMOOTH; 2].map(computer));
    pair.wait(0.5);
    pair.set_off();
    pair.wait(1.0);
    pair.give_up();
    pair.tap(0, KeyCode::Enter);
    pair.pick_a_land();
    pair.wait(1.5);
    pair.hang_up(1);
    pair.wait(1.0);
    pair.give_up();
    pair.tap(0, KeyCode::Enter);
    pair.pick_a_land();
    pair.wait(1.5);
    assert_eq!(pair.run(0).legacy.rounds, 2);
    pair.hang_up(0);
    pair.wait(1.0);
    let legacy = pair.run(0).legacy;
    assert_eq!((legacy.rounds, legacy.given_up), (1, 1), "the one alone");
    assert_eq!(pair.run(1).legacy.rounds, 0);
}

/// With lines of any length, and now and then somebody dies without a word.
fn come_and_go(seed: u64) {
    let mut group = Group::apart(seed, one_has_played_alone(4, seed));
    for who in 1..4 {
        group.join(who, 3, way_for(6));
    }
    let mut random = Random::new(group);
    random.play(4);
    let mut dice = fastrand::Rng::with_seed(seed ^ 99);
    let mut is_here = [true; 4];
    for _ in 0..8 {
        random.play(dice.usize(3..9));
        (0..dice.usize(0..40)).for_each(|_| random.group.tick());
        let who = dice.usize(1..4);
        if is_here[who] && dice.bool() {
            random.group.ends[who].line = None;
            random.play(4);
            random.group.hang_up(who);
            let mut party = random.group.computers[0]
                .world_mut()
                .resource_mut::<Party>();
            party.go_on_without(who);
        } else if is_here[who] {
            random.group.hang_up(who);
        } else {
            let way = way_for(dice.u32(3..14));
            random.group.join(who, dice.usize(0..7), way);
        }
        is_here[who] = !is_here[who];
    }
    random.play(4);
    random.group.wait_until_playing();
    random.group.give_up();
    random.group.tap(0, KeyCode::Enter);
    random.group.wait(2.0);
    let all: Vec<usize> = (0..4).filter(|who| is_here[*who]).collect();
    for who in &all {
        let players = random.group.run(*who).players();
        assert_eq!(players, all.len(), "seed {seed}: {who} of {all:?}");
    }
}

#[test]
fn all_who_come_and_go_stay_in_the_same_world() {
    let games = [0, 2, 4].map(|seed| first_seed() + seed);
    let games = games.map(|seed| std::thread::spawn(move || come_and_go(seed)));
    games.into_iter().for_each(|it| it.join().unwrap());
}

/// Whoever is asked in may be looking at the opening of a round of their own.
#[test]
fn an_opening_that_somebody_has_watched_alone_is_over_when_they_meet() {
    let mut computers = [SMOOTH; 2].map(computer);
    let world = computers[1].world_mut();
    world.resource_mut::<Opening>().seen = false;
    (0..10).for_each(|_| computers[1].update());
    // "Begin", and then the first land.
    for _ in 0..2 {
        let world = computers[1].world_mut();
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Enter);
        computers[1].update();
        let world = computers[1].world_mut();
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        (0..30).for_each(|_| computers[1].update());
    }
    assert!(computers[1].world().resource::<Opening>().is_on());
    let mut pair = Group::meet(3, 0, 4, computers);
    pair.wait(0.5);
    assert!(!pair.computers[1].world().resource::<Opening>().is_on());
    pair.tap(0, KeyCode::Digit2);
    pair.wait(3.0);
    assert!(pair.are_together());
}

/// It is the same for whoever has seen it alone and whoever has not, also when somebody leaves in the
/// middle of it.
#[test]
fn the_first_round_together_begins_with_the_whole_opening() {
    let mut computers = [SMOOTH; 3].map(computer);
    let world = computers[0].world_mut();
    world.resource_mut::<Opening>().seen = true;
    let mut group = Group::meet(4, 0, 4, computers);
    group.wait(0.3);
    group.set_off();
    group.wait(3.0);
    group.hang_up(2);
    group.wait(6.0);
    assert_eq!(
        [0, 1, 2].map(|who| group.shows_the_opening(who)),
        [true, true, false]
    );
    group.wait(3.5);
    assert_eq!([0, 1].map(|who| group.shows_the_opening(who)), [false; 2]);
    assert!(!group.run(1).is_burning());
    // They know it by now.
    group.give_up();
    group.tap(0, KeyCode::Enter);
    group.wait_until_playing();
    group.wait(1.5);
    assert_eq!([0, 1].map(|who| group.shows_the_opening(who)), [false; 2]);
    assert!([0, 1].iter().all(|who| group.party(*who).is_together()));
}

/// The city goes by the ears of what lives there, and by the feet of everybody who is out in it.
#[test]
fn two_computers_agree_on_what_the_city_hears() {
    // Once for each part of the fight with the tenant.
    for (part, share) in [(1, 1.0), (2, 0.5), (3, 0.2)] {
        let computers = [16_667, 23_000].map(random_computer);
        let mut group = Group::meet(11 + part, 3, 4, computers);
        group.wait(0.3);
        group.set_off();
        group.wait(0.7);
        group.tap(1, KeyCode::Escape);
        group.wait(1.2);
        group.on_all(|world| {
            let mut run = world.resource_mut::<Run>();
            run.trips = 8;
            run.tries.is_unhurt = true;
            run.rival = Rival::new(run.legacy).resting();
            run.fire = Fire::burning(90.0);
            run.journey = Journey::leg(Stop::Skyline, 6.0);
            run.for_each(|run| {
                run.take_gun(crate::arms::Gun::Nailer);
                run.me.rounds = 500;
            });
        });
        for _ in 0..60 * 40 {
            if (0..2).all(|who| group.run(who).is_docked()) {
                break;
            }
            group.tick();
        }
        let mut at = Vec2::ZERO;
        group.on_all(|world| {
            let mut others = world.query::<(&mut Stranger, &Pos)>();
            let mut others = others.iter_mut(world);
            let (mut boss, there) = others.find(|(it, _)| it.is_boss()).unwrap();
            boss.set_boss_health(4000.0);
            boss.set_health(4000.0 * share);
            at = there.tile;
            for index in 0..4 {
                let there = at + Vec2::from_angle(index as f32 * 1.6) * 1.5;
                let other = new_stranger(Breed::Listener, false);
                spawn_stranger(&mut world.commands(), &Art::blank(), there, 0.0, other);
            }
            world.flush();
        });
        for who in 0..2 {
            let beside = at + Vec2::splat(who as f32);
            group.put(who, beside, 0.0, false);
        }
        let mut random = Random::new(group);
        let mut most = 0;
        // At least so many seconds, and longer until that part of the fight has begun.
        for second in 0..45 {
            if second >= 15 && most == part as u8 {
                break;
            }
            random.play(1);
            let world = random.group.computers[0].world_mut();
            let mut fights = world.query::<&crate::bosses::Bout>();
            // They press everything, so they may have driven off by now.
            most = fights.single(world).map_or(most, |it| it.phase.max(most));
        }
        assert_eq!(most, part as u8);
        assert!(random.compared(2) > 100);
    }
}

/// Each phase of the last fight, with somebody on two computers who presses everything.
#[test]
fn the_custodian_does_the_same_on_every_computer() {
    // It breaks on its first step, and so the phase begins as it does in a game.
    let games = [(0, 0.9), (0, 0.6), (1, 0.3)].map(|(phase, share)| {
        std::thread::spawn(move || {
            let mut random = Random::new(before_the_custodian(phase, share));
            random.play(14);
            // Whoever presses everything may leave as well.
            assert!(random.compared(2) > 100, "phase {phase}");
        })
    });
    games.into_iter().for_each(|it| it.join().unwrap());
}

/// Two of them beside the core, and the machine with so much of its health.
fn before_the_custodian(phase: u8, share: f32) -> Group {
    let mut group = Group::meet(17, 3, 4, [16_667, 23_000].map(random_computer));
    group.wait(0.3);
    group.set_off();
    group.wait(0.7);
    group.tap(1, KeyCode::Escape);
    group.wait(1.2);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 8;
        run.tries.is_unhurt = true;
        run.rival = Rival::new(run.legacy).resting();
        run.fire = Fire::burning(90.0);
        run.journey = Journey::leg(Stop::Station, 6.0);
        run.for_each(|run| {
            run.take_gun(crate::arms::Gun::Nailer);
            run.me.rounds = 500;
        });
    });
    for _ in 0..60 * 40 {
        if (0..2).all(|who| group.run(who).is_docked()) {
            break;
        }
        group.tick();
    }
    let hall = MAP_CORNER.as_vec2() + PIT_AT;
    group.on_all(|world| {
        let boss = new_stranger(Breed::Custodian, false).hunt_at_once();
        let mut boss = boss.facility_guardian(world.resource::<Run>());
        boss.set_boss_health(4000.0);
        boss.set_health(4000.0 * share);
        let bout = crate::bosses::Bout { phase, ..default() };
        spawn_stranger(
            &mut world.commands(),
            &Art::blank(),
            hall + Vec2::new(3.5, -0.5),
            0.0,
            boss,
        )
        .insert((crate::stops::AtStop, bout));
        world.flush();
    });
    for who in 0..2 {
        group.put(who, hall + Vec2::new(4.0 + who as f32, 5.0), 0.0, false);
    }
    group
}

#[test]
fn flares_on_opposite_sides_of_the_forge_leave_one_ember() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.);
        run.tries.is_unhurt = true;
        run.for_each(|run| {
            run.me.lessons = 0;
            run.me.flares = 2;
        });
        run.journey = Journey::leg(Stop::Halt, 6.);
    });
    pair.wait(8.);
    pair.clear_the_deck();
    let total = |run: &Run| run.people().map(|p| p.embers).sum::<u32>();
    let before = total(pair.run(0));
    let at = crate::stops::districts::side_streets(Stop::Halt)[0];
    pair.put(0, at - 2. * Vec2::Y, 0., false);
    pair.put(1, at + 2. * Vec2::Y, 0., false);
    pair.on_all(|world| {
        world.insert_resource(Cursor::at(project(at, 0.)));
    });
    pair.wait(0.3);
    for who in 0..2 {
        pair.keys(who).press(KeyCode::KeyF);
    }
    pair.wait(0.15);
    pair.release_everything();
    pair.wait(1.);
    for who in 0..2 {
        let run = pair.run(who);
        assert_eq!(total(run), before + 1);
        let person = run.person(who).unwrap();
        assert_eq!(person.flares, 1);
        assert_eq!(person.embers, pair.run(1 - who).person(who).unwrap().embers);
    }
}

#[test]
fn the_flare_rack_keeps_one_spare_per_person_even_if_they_swap_places() {
    let mut group = Group::playing();
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.fire = Fire::burning(100.);
        run.for_each(|run| {
            run.me.lessons = 0;
            run.me.flares = 0;
        });
        run.journey = Journey::leg(Stop::Village, 3.);
    });
    group.wait(6.);
    group.clear_the_deck();
    group.put(0, Vec2::new(1.5, 6.), FLOOR, true);
    group.put(1, Vec2::new(5.5, 7.), 0., false);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        let kind = Kind::Appliance(Land::Waste);
        run.kit.unlock(Land::Waste, 0);
        // The same builder on both machines. Outside a step each one
        // speaks for the player at its own keyboard.
        run.on_turn_of(0, |run| {
            run.place(kind, Place::new(-1, 1), kind.make().cost)
        });
    });
    let count = |group: &Group, actual: [u32; 2]| {
        assert!(
            group.are_together(),
            "{} / {}",
            group.party(0).news(),
            group.party(1).news()
        );
        for client in 0..2 {
            let run = group.run(client);
            assert_eq!(
                std::array::from_fn(|i| run.person(i).unwrap().flares),
                actual
            );
        }
    };
    group.wait(0.35);
    count(&group, [1, 0]);
    group.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.on_turn_of(0, |run| run.me.flares = 0);
        let rack = run
            .belongings
            .iter_mut()
            .find(|it| it.kind == Kind::Appliance(Land::Waste))
            .unwrap();
        rack.place = Place::new(-1, 3);
    });
    group.put(0, Vec2::new(5.5, 7.), 0., false);
    group.put(1, Vec2::new(1.5, 6.), FLOOR, true);
    group.wait(0.35);
    count(&group, [0, 1]);
    group.put(0, Vec2::new(2., 4.), FLOOR, true);
    group.wait(0.35);
    count(&group, [0, 1]);
    assert!(group.are_together());
}

#[test]
fn freight_tickets_are_per_seat_and_all_the_cargo_reaches_both_peers() {
    let mut pair = Group::playing();
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.);
        run.tries.is_unhurt = true;
        run.for_each(|run| {
            run.me.lessons = 0;
            run.me.bag = if run.turn() == 0 {
                vec![Loot::Wood, Loot::Coal]
            } else {
                vec![Loot::Scrap, Loot::Wood, Loot::Wood]
            };
        });
        run.journey = Journey::leg(Stop::Village, 6.);
    });
    pair.wait(8.);
    pair.clear_the_deck();
    let at = crate::stops::districts::point(Stop::Village, b'}').unwrap();
    let stores = |run: &Run| [run.coal, run.wood, run.scrap];
    let [coal, wood, scrap] = stores(pair.run(0));
    for seat in 0..2 {
        pair.put(seat, at + Vec2::Y, 0., false);
    }
    pair.on_all(|world| {
        world.insert_resource(Cursor::at(project(at, 9.)));
    });
    pair.wait(0.3);
    for seat in 0..2 {
        pair.keys(seat).press(KeyCode::KeyE);
    }
    pair.wait(1.);
    pair.release_everything();
    for seat in 0..2 {
        let run = pair.run(seat);
        assert_eq!(stores(run), [coal, wood, scrap]);
        assert!(run.people().all(|p| p.bag.is_empty()));
        assert!(!run.expedition.freight.available(0));
        assert!(!run.expedition.freight.available(1));
    }
    pair.wait(4.5);
    for seat in 0..2 {
        assert_eq!(stores(pair.run(seat)), [coal + 1, wood + 3, scrap + 1]);
    }
    assert!(pair.are_together());
}

#[test]
fn two_people_breaking_the_seed_tray_get_one_patch_of_flowers_and_share_its_heat() {
    use crate::expedition::breakables::Released;
    let mut pair = Group::playing();
    let stop = Stop::Glasshouse;
    pair.on_all(|world| {
        let mut run = world.resource_mut::<Run>();
        run.trips = 6;
        run.fire = Fire::burning(200.);
        run.tries.is_unhurt = true;
        run.for_each(|run| run.me.lessons = 0);
        run.journey = Journey::leg(stop, 6.);
    });
    pair.wait(8.);
    pair.clear_the_deck();
    let at = crate::stops::districts::point(stop, b'%').unwrap();
    let ground = pair.computers[0].world().resource::<Ground>();
    let beside = [Vec2::Y, Vec2::X, Vec2::NEG_X, Vec2::NEG_Y]
        .into_iter()
        .map(|by| at + by)
        .find(|tile| ground.is_open(tile.floor().as_ivec2(), false))
        .unwrap();
    for seat in 0..2 {
        pair.put(seat, beside, 0., false);
    }
    pair.on_all(|world| {
        world.insert_resource(Cursor::at(project(at, 9.)));
        world
            .resource_mut::<Run>()
            .for_each(|run| run.me.warmth = 23.);
    });
    pair.wait(0.3);
    for seat in 0..2 {
        pair.keys(seat).press(KeyCode::KeyE);
    }
    pair.wait(0.3);
    pair.release_everything();
    pair.wait(1.7);
    pair.on_all(|world| {
        let mut patches = world.query::<(&Pos, &Released)>();
        let (pos, patch) = patches.single(world).unwrap();
        assert_eq!(pos.tile, at);
        assert_eq!(patch.footprint().0, stop);
        for p in world.resource::<Run>().people() {
            assert!(p.warmth > 30. && p.warmth < 38., "{}", p.warmth);
        }
    });
    pair.wait(7.);
    pair.on_all(|world| {
        let mut patches = world.query::<&Released>();
        assert!(patches.iter(world).next().is_none());
        for p in world.resource::<Run>().people() {
            assert!((p.warmth - 71.).abs() < 0.1, "{}", p.warmth);
        }
    });
    assert!(pair.are_together());
}
