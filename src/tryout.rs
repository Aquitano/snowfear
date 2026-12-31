//! Trying things out: a page behind the pause, or T, from which anything in the game can be had at once.
//! Only for whoever plays alone, and a round with it is not remembered. The game that others get is built
//! without it: `cargo build --features debug` has it in.

use bevy::prelude::*;

use crate::{
    art::Art,
    controls::{Button, Controls, Deeds},
    effects::Say,
    expedition::kit::LANDS,
    feed::Finished,
    fire::Fire,
    furnish::put_back,
    ground::{Ground, Side, within_reach},
    intro::Opening,
    iso::Pos,
    journey::{ARRIVING, Motion},
    learn::Recipe,
    loot::{Rich, RichKind},
    lying_fire::{has_room, kindle},
    menu::{Menu, MenuKind},
    party::Party,
    player::Player,
    run::{Ending, Journey, Run, SEATS, Screen, Socket},
    settings::key,
    stops::{AtStop, BossKind, Stop, boss_kind, bounds, districts},
    strangers::{Breed, OUTSIDE_THE_DOOR, new_stranger, spawn_stranger},
    train::car_start,
    upgrades::Upgrade,
};

pub const IS_IN: bool = cfg!(any(test, feature = "debug"));

/// A row of these pages.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Try {
    /// Leads to one of the pages.
    Page(MenuKind),
    Supplies,
    Unhurt,
    Arms,
    NextCar,
    Upgrade(Upgrade),
    Lesson,
    Stop(Stop),
    Tour(Stop),
    Approach(Stop),
    /// Counts one more boss as beaten in this round, that of this land first.
    Beaten,
    Further,
    Fight,
    Visitors,
    Rival,
    Haunt,
    Throat,
    Rider,
    LyingFire,
    Window,
    FireOut,
    Night,
    ChangeLight,
    Photograph,
    Fly,
    Wide,
    SideStreet,
    Entrance,
    FieldTools,
    Workshop,
    Cold,
    Fall,
    /// One step further into the station.
    Deeper,
    /// The extras.
    Scatter,
    Drop,
}

impl Try {
    pub fn label(self) -> &'static str {
        match self {
            Try::Page(MenuKind::TryStop) => "Go to a stop",
            Try::Page(MenuKind::TryNewStop) => "City, ice and institute",
            Try::Page(MenuKind::TryEvent) => "Make something happen",
            Try::Page(_) => "Try things",
            Try::Supplies => "Fill everything up",
            Try::Unhurt => "Nothing hurts me",
            Try::Arms => "All weapons and gear",
            Try::NextCar => "Win the next car",
            Try::Upgrade(Upgrade::Wheels) => "Better wheels",
            Try::Upgrade(Upgrade::Armour) => "Bars, then plates",
            Try::Upgrade(Upgrade::Shelves) => "More shelves",
            Try::Lesson => "Learn something",
            Try::Stop(stop) | Try::Tour(stop) | Try::Approach(stop) => stop.name(),
            Try::Beaten => "One more boss is beaten",
            Try::Further => "Five stops further on",
            Try::Fight => "Somebody to fight",
            Try::Visitors => "I stay too long",
            Try::Rival => "The other train",
            Try::Haunt => "Something gets aboard",
            Try::Throat => "The tunnel does not end",
            Try::Rider => "Something is on my back",
            Try::LyingFire => "A fire in the snow",
            Try::Window => "The wind opens a window",
            Try::FireOut => "The fire goes out",
            Try::Night => "Night falls",
            Try::ChangeLight => "Change the light",
            Try::Photograph => "Hide the instruments",
            Try::Fly => "Fly over the map",
            Try::Wide => "See more of the map",
            Try::SideStreet => "Visit a side street",
            Try::Entrance => "Street, gold case or equipment",
            Try::FieldTools => "Field tools",
            Try::Workshop => "Back to the train",
            Try::Cold => "I am nearly frozen",
            Try::Fall => "I fall down",
            Try::Deeper => "Further into the Nuclear facility",
            Try::Scatter => "The others walk off",
            Try::Drop => "One of the others falls",
        }
    }
}

/// People without a computer, to see what a round with more of them looks like. P on the title page
/// asks in the next one. They stand there and do nothing, but a test can press keys for them.
#[derive(Resource, Default)]
pub struct Extras {
    count: usize,
    deeds: [Deeds; SEATS],
}

impl Extras {
    #[cfg(test)]
    pub fn new(count: usize) -> Self {
        Self { count, ..default() }
    }

    /// Whoever meets somebody real needs none of them.
    pub fn are_in(&self, party: &Party) -> bool {
        self.count > 0 && party.is_alone()
    }

    pub fn sits(&self, who: usize, party: &Party) -> bool {
        self.are_in(party) && who <= self.count
    }

    #[cfg(test)]
    pub fn does(&mut self, who: usize, deeds: Deeds) {
        self.deeds[who] = deeds;
    }

    pub fn press(&self, deeds: &mut [Deeds; SEATS]) {
        let theirs = 1..=self.count;
        deeds[theirs.clone()].copy_from_slice(&self.deeds[theirs]);
    }
}

pub fn ask_in(
    keys: Res<ButtonInput<KeyCode>>,
    party: Res<Party>,
    mut extras: ResMut<Extras>,
    mut next: ResMut<NextState<Screen>>,
) {
    if keys.just_pressed(KeyCode::KeyP) && party.is_alone() {
        extras.count = (extras.count + 1) % SEATS;
        next.set(Screen::Title);
    }
}

/// What has been tried in this round.
#[derive(Clone, Debug, Default)]
pub struct Tries {
    pub is_used: bool,
    /// A late start still sets the rival driver, but its free levels earn no ranks.
    pub started_late: bool,
    pub is_unhurt: bool,
    /// The next chance is the wind's.
    pub wants_window: bool,
    /// The next tunnel does not end.
    pub wants_throat: bool,
    /// A fire that lies burns at the next stop.
    pub wants_fire: bool,
    /// Only a visit started from the tour board can jump between landmarks.
    pub touring: bool,
    pub photograph: bool,
    /// Passes through walls while everything else out there stands still.
    pub flying: bool,
    /// Shows about three times as much of the map to somebody who flies.
    pub wide: bool,
    /// Until the tester leaves this spot or works the lever, the guards wait.
    pub overview: Option<Vec2>,
    street: usize,
    service: usize,
    light: usize,
    landing: Option<Stop>,
    foes: usize,
}

const FOES: [Breed; 4] = [Breed::Crawler, Breed::Walker, Breed::Shooter, Breed::Brute];
const FOE_FROM: f32 = 4.0;
/// Seconds that the other train needs at least to come alongside.
const TIME_TO_COME: f32 = 30.0;

/// The first stop in each part of the solo tour, shared with the buttons on the title.
pub const TOUR: [(KeyCode, &str, Stop); 7] = [
    (KeyCode::Digit4, "4", Stop::Station),
    (KeyCode::Digit5, "5", Stop::Halt),
    (KeyCode::Digit6, "6", Stop::Village),
    (KeyCode::Digit7, "7", Stop::Camp),
    (KeyCode::Digit8, "8", Stop::Parking),
    (KeyCode::Digit9, "9", Stop::IceShelf),
    (KeyCode::Digit0, "0", Stop::Laboratory),
];

pub fn from_title(keys: &ButtonInput<KeyCode>) -> Option<Stop> {
    destination(keys)
        .or_else(|| keys.just_pressed(KeyCode::KeyB).then_some(Stop::Foundry))
        .or_else(|| keys.just_pressed(KeyCode::KeyF).then(|| every_map()[0]))
}

/// Every map there is, land by land.
pub fn every_map() -> Vec<Stop> {
    let mut all = Stop::ALL.to_vec();
    all.sort_by_key(|stop| stop.land());
    all
}

/// The number of the map one flies over, and its name.
pub fn flight(run: &Run) -> Option<(usize, Stop)> {
    let stop = match run.journey {
        Journey::Docked(stop) | Journey::Leg { to: stop, .. } => stop,
        Journey::Rolling => return None,
    };
    let number = every_map().iter().position(|it| *it == stop)? + 1;
    (IS_IN && run.tries.flying).then_some((number, stop))
}

pub fn is_flying(run: Res<Run>) -> bool {
    IS_IN && run.tries.flying
}

/// Over everything, and never off the map.
pub fn fly(player: &mut Player, pos: &mut Pos, stop: Stop, way: Vec2, dt: f32) {
    const SPEED: f32 = 14.;
    let map = bounds(stop).as_rect();
    let to = (pos.tile + way * SPEED * dt).clamp(map.min, map.max);
    player.aboard = false;
    player.facing = way.try_normalize().unwrap_or(player.facing);
    *pos = Pos::at(to, 0.);
}

fn destination(keys: &ButtonInput<KeyCode>) -> Option<Stop> {
    TOUR.into_iter()
        .find_map(|(key, _, stop)| keys.just_pressed(key).then_some(stop))
}

// Noon, the last orange sun, a clear night and a cold dawn.
const LIGHTS: [f32; 4] = [12., 15.9, 22., 7.7];

/// Repeated presses explore the other stops in this land, in route order.
fn next_in_land(first: Stop, journey: Journey) -> Stop {
    if let Journey::Docked(here) = journey
        && here.land() == first.land()
        && first != Stop::Station
        && districts::name(here).is_some()
    {
        let stops = Stop::ALL;
        let mut around = stops
            .into_iter()
            .cycle()
            .skip_while(|stop| *stop != here)
            .skip(1);
        return around
            .find(|stop| stop.land() == first.land() && districts::name(*stop).is_some())
            .unwrap_or(first);
    }
    first
}

/// The first branch belongs to the land on the board. Once on a branch,
/// follow the sidings in order so all eight are reachable without going home.
fn next_branch(here: Stop) -> Stop {
    let mut branches = Stop::ALL.into_iter().filter(|s| boss_kind(*s).is_some());
    if boss_kind(here).is_some() {
        branches
            .cycle()
            .skip_while(|stop| *stop != here)
            .nth(1)
            .unwrap()
    } else {
        branches.find(|stop| stop.land() == here.land()).unwrap()
    }
}

/// Give the visitor time to look around as the train stops. Normal
/// runs, including those started with Begin in a debug build, never wait.
fn looking_around(run: &Run) -> bool {
    IS_IN
        && run.tries.touring
        && matches!(run.journey, Journey::Docked(stop)
            if run.tries.landing == Some(stop) || run.tries.overview.is_some())
}

pub fn watching_boss(run: &Run) -> bool {
    looking_around(run) && matches!(run.journey, Journey::Docked(stop) if boss_kind(stop).is_some())
}

pub fn in_motion(run: Res<Run>) -> bool {
    !looking_around(&run) && !(IS_IN && run.tries.flying)
}

fn vantage(stop: Stop, ground: &Ground) -> Option<Vec2> {
    let branch = boss_kind(stop).is_some();
    let target = districts::point(stop, if branch { b'@' } else { b'!' })?;
    let offsets = if branch {
        // Leave the boss clear of the player's silhouette. Look along the
        // ice from the port bow so the mast clears the top of the frame.
        let first = match stop {
            Stop::Breakwater => Vec2::new(-4., 0.),
            Stop::Sawmill => Vec2::new(1., 4.),
            Stop::Flooded => Vec2::X * 4.,
            _ => Vec2::new(2., 4.),
        };
        [first, Vec2::new(2., 2.), Vec2::X * 4., Vec2::NEG_X * 4.]
    } else {
        [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
    };
    offsets.into_iter().map(|step| target + step).find(|at| {
        ground.is_open(at.floor().as_ivec2(), false) && (!branch || ground.is_clear(*at, target))
    })
}

/// A short approach, no cards and no progress written to disk.
pub fn visit(run: &mut Run, stop: Stop) {
    run.tries.is_used = true;
    run.tries.is_unhurt = true;
    run.tries.touring = true;
    run.tries.street = 0;
    run.tries.service = 0;
    run.me.flares = run.me.flares.max(3);
    run.tries.overview = None;
    run.tries.landing = (stop != Stop::Station).then_some(stop);
    // Nothing from an unfinished extraction should follow a test jump,
    // especially a carried case or the facility's alarm.
    run.station = default();
    run.hour = LIGHTS[run.tries.light];
    run.me.lessons = 0;
    run.me.rounds = 160;
    for recipe in [Recipe::Scattergun, Recipe::Longarm] {
        if !run.has_made(recipe) {
            run.finish_recipe(recipe);
        }
    }
    run.rival = crate::rival::Rival::new(run.legacy).resting();
    run.preview_stop(stop);
}

/// T opens the page where it was left, and closes it. It is no key of the game, so it does not go through
/// the controls that two share.
pub fn take_key(
    keys: Res<ButtonInput<KeyCode>>,
    party: Res<Party>,
    opening: Res<Opening>,
    run: Res<Run>,
    mut tries: MessageWriter<Try>,
    mut menu: ResMut<Menu>,
    mut left_at: Local<Option<(MenuKind, usize)>>,
) {
    let is_try = |kind: MenuKind| {
        matches!(
            kind,
            MenuKind::Try | MenuKind::TryStop | MenuKind::TryNewStop | MenuKind::TryEvent
        )
    };
    if let Some(kind) = menu.kind.filter(|kind| is_try(*kind)) {
        *left_at = Some((kind, menu.cursor));
    }
    let is_free = menu
        .kind
        .is_none_or(|kind| is_try(kind) || kind == MenuKind::Pause);
    let is_free = is_free && !opening.is_on() && !party.is_together();
    if is_free && menu.kind.is_none() && run.tries.touring {
        if keys.just_pressed(KeyCode::KeyP) {
            tries.write(Try::Fly);
            return;
        }
        if let Some((number, _)) = flight(&run) {
            let maps = every_map();
            for (key, steps) in [(KeyCode::KeyE, 0), (KeyCode::KeyQ, maps.len() - 2)] {
                if keys.just_pressed(key) {
                    tries.write(Try::Tour(maps[(number + steps) % maps.len()]));
                    return;
                }
            }
            if keys.just_pressed(KeyCode::KeyR) {
                tries.write(Try::Wide);
                return;
            }
        }
        if keys.just_pressed(KeyCode::KeyN) {
            tries.write(Try::ChangeLight);
            return;
        }
        if keys.just_pressed(KeyCode::KeyB)
            && let Journey::Docked(stop) = run.journey
        {
            tries.write(Try::Tour(next_branch(stop)));
            return;
        }
        if keys.just_pressed(KeyCode::KeyL)
            && let Journey::Docked(stop) = run.journey
        {
            tries.write(Try::Approach(stop));
            return;
        }
        if keys.just_pressed(KeyCode::KeyK) && run.is_docked() {
            tries.write(Try::FieldTools);
            return;
        }
        if keys.just_pressed(KeyCode::KeyU)
            && let Journey::Docked(stop) = run.journey
            && districts::name(stop).is_some()
        {
            tries.write(Try::Workshop);
            return;
        }
        if keys.just_pressed(KeyCode::KeyI) && run.is_docked() {
            tries.write(Try::Entrance);
            return;
        }
        if keys.just_pressed(KeyCode::KeyJ) && run.is_docked() {
            tries.write(Try::SideStreet);
            return;
        }
        if keys.just_pressed(KeyCode::KeyO) {
            tries.write(Try::Photograph);
            return;
        }
    }
    if is_free
        && menu.kind.is_none()
        && run.tries.touring
        && let Some(stop) = destination(&keys)
        && (stop != Stop::Station || run.journey != Journey::Docked(stop))
    {
        tries.write(Try::Tour(next_in_land(stop, run.journey)));
        return;
    }
    // A repeatable walk through the plant in a solo test build. The same actions
    // are available separately on T. These runs never count towards the legacy.
    if is_free && menu.kind.is_none() && keys.just_pressed(KeyCode::Digit4) {
        match run.journey {
            Journey::Docked(Stop::Station) => {
                tries.write(Try::Deeper);
            }
            Journey::Leg {
                to: Stop::Station, ..
            } => {}
            _ if run.rival.phase.is_none() => {
                if !run.tries.is_unhurt {
                    tries.write(Try::Unhurt);
                }
                tries.write(Try::Arms);
                tries.write(Try::Supplies);
                tries.write(Try::Stop(Stop::Station));
            }
            _ => {}
        }
        return;
    }
    if !keys.just_pressed(KeyCode::KeyT) || !is_free {
        return;
    }
    if menu.kind.is_some_and(is_try) {
        menu.kind = None;
        return;
    }
    let (kind, cursor) = left_at.unwrap_or((MenuKind::Try, 0));
    menu.open(kind);
    menu.cursor = cursor;
}

/// Out into the snow in different directions, or into the cars.
fn scatter(run: &Run, ground: &Ground, players: &mut Query<(&mut Player, &mut Pos)>) {
    const OUT_THERE: [Vec2; SEATS - 1] = [
        Vec2::new(17.0, 5.0),
        Vec2::new(8.0, -7.0),
        Vec2::new(17.0, 8.0),
    ];
    for (mut player, mut pos) in players {
        let Some(place) = player.who.checked_sub(1) else {
            continue;
        };
        player.aboard = !run.is_docked();
        let (wanted, floor) = match player.aboard {
            true => (Vec2::new(2.0, car_start(1 + place) + 3.0), Side::Train),
            false => (OUT_THERE[place], Side::Snow),
        };
        let is_open = |cell| ground.is_open(cell, player.aboard);
        let cell = within_reach(wanted.floor().as_ivec2(), is_open)
            .into_iter()
            .next();
        *pos = Pos::at(
            cell.map_or(wanted, |cell| cell.as_vec2() + 0.5),
            floor.floor(),
        );
    }
}

// The last view on I faces a piece of equipment that is still in one
// piece. Prefer a long clear lane so the player can see where a load
// goes when it is released. Skip this view if they're all gone.
fn equipment(
    stop: Stop,
    ground: &Ground,
    objects: &Query<(&Rich, &Pos), Without<Player>>,
) -> Option<(Vec2, Vec2)> {
    let square = districts::square(stop)?;
    let mut best = None;
    let mut score = f32::NEG_INFINITY;
    for (rich, at) in objects {
        if rich.kind != RichKind::Salvage(stop) {
            continue;
        }
        let there = at.tile;
        // Across the screen, both the bar and its target are visible.
        // On a cardinal axis the traveller can stand in front of the work.
        let across = Vec2::new(0.94, -0.94);
        for offset in [across, -across, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            let from = there - offset;
            let toward = offset.normalize();
            let cell = from.floor().as_ivec2();
            if !ground.is_open(cell, false) || ground.ice.contains(&cell) {
                continue;
            }
            if !ground.is_clear(from, there) {
                continue;
            }
            // The stand currently blocks its own tile. Skip it.
            let space = (2..=18)
                .map(|n| there + toward * (n as f32 * 0.5))
                .take_while(|to| {
                    ground.is_open(to.floor().as_ivec2(), false) && ground.is_clear(there, *to)
                })
                .count();
            let sight = (offset.x - offset.y).abs();
            let in_front = if offset.x + offset.y < 0. { 3. } else { 0. };
            let value = space as f32 * 0.52 + sight * 7. - in_front - there.distance(square);
            if value > score {
                score = value;
                best = Some((from, there));
            }
        }
    }
    best
}

pub fn try_out(
    mut commands: Commands,
    art: Res<Art>,
    mut tries: MessageReader<Try>,
    hands: Res<Controls>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    (mut motion, mut outlook): (ResMut<Motion>, ResMut<crate::view::Outlook>),
    mut country: ResMut<crate::scenery::Country>,
    mut say: MessageWriter<Say>,
    mut finished: MessageWriter<Finished>,
    mut players: Query<(&mut Player, &mut Pos)>,
    stop_parts: Query<Entity, With<AtStop>>,
    objects: Query<(&Rich, &Pos), Without<Player>>,
) {
    let is_met = run.rival.phase.is_some();
    if let Some(stop) = run.tries.landing
        && run.journey == Journey::Docked(stop)
    {
        run.tries.landing = None;
        if let Some(here) = vantage(stop, &ground)
            && let Some((mut player, mut pos)) =
                players.iter_mut().find(|(it, _)| it.who == run.turn())
        {
            run.me.is_out = true;
            player.aboard = false;
            *pos = Pos::at(here, 0.);
            run.tries.overview = (!run.tries.flying).then_some(here);
        }
    }
    if looking_around(&run)
        && (hands.walk != Vec2::ZERO
            || hands.use_tool
            || run.tries.overview.is_some_and(|here| {
                players.iter().any(|(player, pos)| {
                    player.who == run.turn() && pos.tile.distance_squared(here) >= 0.25
                })
            })
            || [
                Button::Fire,
                Button::Hit,
                Button::Dash,
                Button::Flare,
                Button::Use,
            ]
            .into_iter()
            .any(|button| hands.of(button).held))
    {
        run.tries.overview = None;
    }
    for wanted in tries.read() {
        if *wanted == Try::Scatter {
            scatter(&run, &ground, &mut players);
            continue;
        }
        let me = players.iter_mut().find(|(it, _)| it.who == run.turn());
        let Some((mut player, mut pos)) = me else {
            return;
        };
        run.tries.is_used = true;
        match *wanted {
            Try::Page(_) | Try::Scatter => {}
            Try::Beaten => {
                // The one of this land first.
                let left = BossKind::ALL.into_iter();
                let mut left: Vec<_> = left
                    .filter(|kind| !run.bosses_beaten.contains(kind))
                    .collect();
                let is_here = |kind: &BossKind| {
                    let there = Stop::ALL
                        .into_iter()
                        .find(|it| boss_kind(*it) == Some(*kind));
                    there.is_some_and(|stop| !run.leaves_the_land(stop))
                };
                left.sort_by_key(|kind| !is_here(kind));
                if let Some(kind) = left.first() {
                    run.bosses_beaten.push(*kind);
                    run.deal_forks();
                    say.write(Say::new(format!("Beaten: {}.", kind.title())));
                }
            }
            Try::Drop => {
                let mut others = run.taken().skip(1);
                let next =
                    others.find(|who| run.person(*who).is_some_and(|it| it.fallen.is_none()));
                if let Some(who) = next {
                    run.on_turn_of(who, |run| run.fall(Ending::Killed));
                }
            }
            Try::Supplies => {
                (run.coal, run.wood, run.scrap) = (90, 90, 90);
                run.me.rounds = run.me.rounds.max(200);
                run.take_flares(5);
                run.fire = Fire::burning(run.most_fuel());
                // The first coal would have done it.
                run.tally.coal_burnt = run.tally.coal_burnt.max(1);
                run.me.is_wounded = false;
                run.me.warmth = run.max_warmth();
            }
            Try::Unhurt => run.tries.is_unhurt = !run.tries.is_unhurt,
            Try::Arms => {
                for gun in [Recipe::Slag, Recipe::Saw, Recipe::Lance, Recipe::Arc] {
                    run.get_made(gun);
                }
                for recipe in [
                    Recipe::Nailer,
                    Recipe::Scattergun,
                    Recipe::Longarm,
                    Recipe::Organ,
                    Recipe::Edge,
                    Recipe::Coat,
                    Recipe::Tin,
                    Recipe::Drum,
                    Recipe::Barrel,
                    Recipe::Hot,
                    Recipe::Spike,
                ] {
                    if !run.has_made(recipe) {
                        run.know(recipe);
                        run.finish_recipe(recipe);
                    }
                }
                run.me.rounds = run.me.rounds.max(200);
                say.write(Say::new(format!(
                    "You have everything. {} shows it.",
                    key(KeyCode::Tab)
                )));
            }
            Try::NextCar => {
                if run.next_car().is_some() {
                    finished.write(Finished(Socket::Radiator));
                } else {
                    say.write(Say::new("All cars are yours."));
                }
            }
            Try::Upgrade(upgrade) => match run.next_level(upgrade) {
                Some(socket) => {
                    finished.write(Finished(socket));
                }
                None => {
                    say.write(Say::new("There is nothing left to build there."));
                }
            },
            Try::Lesson => run.win_lesson(),
            Try::Further => {
                run.trips += 5;
                say.write(Say::new(format!("{} stops behind you.", run.trips)));
            }
            Try::Stop(_) | Try::Tour(_) | Try::Approach(_) if is_met => {
                say.write(Say::new("Not while the other train is here."));
            }
            Try::Stop(stop) | Try::Tour(stop) | Try::Approach(stop) => {
                for part in &stop_parts {
                    commands.entity(part).despawn();
                }
                ground.stop = None;
                motion.stop_offset = 0.0;
                motion.tunnel = None;
                if motion.bridge.take().is_some() {
                    outlook.0 = None;
                }
                if !run.is_burning() {
                    run.fire = Fire::burning(run.most_fuel());
                    run.tally.coal_burnt = run.tally.coal_burnt.max(1);
                }
                let tour = matches!(wanted, Try::Tour(_) | Try::Approach(_));
                if tour {
                    visit(&mut run, stop);
                    if matches!(wanted, Try::Approach(_)) {
                        country.preview = Some(stop.land());
                        run.journey = Journey::leg(stop, ARRIVING + 6.);
                        motion.speed = 0.;
                    }
                } else {
                    run.tries.landing = None;
                    run.tries.overview = None;
                    run.depart(stop);
                    run.journey = Journey::leg(stop, ARRIVING);
                }
                for (mut player, mut pos) in &mut players {
                    if tour {
                        player.tram = None;
                        player.dash = None;
                        player.leap = None;
                        player.rests = 0.;
                        player.shove = Vec2::ZERO;
                        player.queued_dash = None;
                        player.dazed = 0.;
                    }
                    if player.aboard {
                        continue;
                    }
                    if let Some(placing) = player.placing.take() {
                        put_back(&mut run, placing);
                    }
                    player.aboard = true;
                    *pos = Pos::at(Vec2::new(2.0, 5.5), Side::Train.floor());
                }
            }
            Try::Fight => {
                let foe = FOES[run.tries.foes % FOES.len()];
                run.tries.foes += 1;
                let from = pos.tile.floor().as_ivec2();
                let there = within_reach(from, |cell| ground.is_open(cell, player.aboard))
                    .into_iter()
                    .map(|cell| cell.as_vec2() + 0.5)
                    .find(|tile| tile.distance(pos.tile) > FOE_FROM);
                if let Some(tile) = there {
                    let other = new_stranger(foe, player.aboard).hunt_at_once();
                    let floor = ground.side(player.aboard).floor();
                    let mut other = spawn_stranger(&mut commands, &art, tile, floor, other);
                    if !player.aboard && run.is_docked() {
                        other.insert(AtStop);
                    }
                }
            }
            Try::Visitors if run.is_docked() => run.call_visitors(),
            Try::Visitors => {
                say.write(Say::new("They only come to a stop."));
            }
            Try::Rival | Try::Window | Try::Throat if run.is_docked() => {
                say.write(Say::new("That needs a ride. Drive off first."));
            }
            Try::Rival => {
                if let Journey::Leg { left, .. } = &mut run.journey {
                    *left = left.max(TIME_TO_COME);
                }
                // It does not come through a tunnel.
                run.throat = None;
                motion.tunnel = None;
                if motion.bridge.take().is_some() {
                    outlook.0 = None;
                }
                run.rival.is_called = true;
            }
            Try::Throat => {
                if let Journey::Leg { left, .. } = &mut run.journey {
                    *left = left.max(TIME_TO_COME);
                }
                // Only a train that drives gets there.
                run.fire = Fire::burning(run.most_fuel());
                run.tries.wants_throat = true;
                motion.meet_a_tunnel();
            }
            Try::Rider => run.saddle(),
            Try::LyingFire if run.is_docked() => {
                let from = match player.aboard {
                    true => OUTSIDE_THE_DOOR,
                    false => pos.tile,
                };
                let is_open = |cell| ground.is_open(cell, false);
                let there = within_reach(from.floor().as_ivec2(), is_open)
                    .into_iter()
                    .filter(|cell| has_room(*cell, is_open) && !ground.indoors.contains(cell))
                    .find(|cell| (cell.as_vec2() + 0.5).distance(from) > FOE_FROM);
                if let Some(cell) = there {
                    kindle(&mut commands, &art, &run, cell.as_vec2() + 0.5);
                    ground.outside_blocked.insert(cell);
                }
            }
            Try::LyingFire => {
                run.tries.wants_fire = true;
                say.write(Say::new("At the next stop."));
            }
            Try::Window => run.tries.wants_window = true,
            Try::Haunt => {
                // In a cold car there is nowhere to hide.
                if !run.is_burning() {
                    run.fire = Fire::burning(run.most_fuel());
                }
                run.settle_in(|_| false);
                say.write(Say::new("Something is aboard. Look around."));
            }
            Try::FireOut => run.fire.fuel = 0.0,
            Try::Workshop | Try::FieldTools => {
                if let Journey::Docked(stop) = run.journey {
                    if *wanted == Try::Workshop {
                        if player.tram.is_some()
                            || player.placing.is_some()
                            || player.leap.is_some()
                        {
                            continue;
                        }
                        let near = IVec2::new(2, 6);
                        let open = |cell| ground.is_open(cell, true);
                        let Some(place) = within_reach(near, open)
                            .into_iter()
                            .find(|&cell| open(cell))
                        else {
                            continue;
                        };
                        let here = place.as_vec2() + 0.5;
                        *pos = Pos::at(here, Side::Train.floor());
                        player.aboard = true;
                        player.dash = None;
                        player.shove = Vec2::ZERO;
                        player.queued_dash = None;
                        player.facing = Vec2::NEG_X;
                        run.me.is_out = false;
                        run.tries.overview = Some(here);
                        run.wood = run.wood.max(18);
                        run.scrap = run.scrap.max(24);
                        run.fire = Fire::burning(run.most_fuel());
                        if run.cars_open == 1 {
                            run.win_car();
                        }
                        run.heating[1] = true;
                        run.ice[1] = 0.;
                    }
                    let who = run.turn();
                    let preferred = if run.kit.has_choice() {
                        run.kit.chosen(who).unwrap_or(stop.land())
                    } else {
                        stop.land()
                    };
                    run.kit = default();
                    for land in LANDS {
                        if land != preferred {
                            run.kit.unlock(land, who);
                        }
                    }
                    run.kit.unlock(preferred, who);
                    run.expedition.field = default();
                    say.write(Say::new(if *wanted == Try::Workshop {
                        format!(
                            "{}   Build    Hang a machine between windows",
                            key(KeyCode::KeyQ)
                        )
                    } else {
                        let [use_it, swap, guide] =
                            [KeyCode::KeyC, KeyCode::KeyX, KeyCode::KeyG].map(key);
                        format!("{use_it}   Use    {swap}   Swap    {guide}   Guide")
                    }));
                }
            }
            Try::SideStreet | Try::Entrance => {
                if let Journey::Docked(stop) = run.journey
                    && player.tram.is_none()
                    && player.placing.is_none()
                    && player.leap.is_none()
                {
                    let streets = districts::side_streets(stop);
                    let n = run.tries.street;
                    let view = if stop == Stop::Station {
                        let pumps = *wanted == Try::SideStreet;
                        let step = if pumps { n } else { run.tries.service };
                        run.visit_plant(&mut ground, pumps, step)
                    } else if *wanted == Try::Entrance && run.tries.service == 2 {
                        equipment(stop, &ground, &objects).or_else(|| {
                            run.tries.service = 0;
                            crate::stops::fronts::entrance(stop)
                        })
                    } else if *wanted == Try::Entrance && run.tries.service == 0 {
                        crate::stops::fronts::entrance(stop)
                    } else {
                        let case = *wanted == Try::Entrance;
                        let mark = if case { b'?' } else { b'!' };
                        let Some(control) = districts::point(stop, mark) else {
                            continue;
                        };
                        let site = if case { None } else { streets.get(n) };
                        let there = site.copied().unwrap_or(control);
                        if case {
                            // Look across the shelf. Standing behind it can make the
                            // whole thing fade and standing in front obscures the drawer.
                            let across = Vec2::new(1.24, -1.24);
                            [
                                -across,
                                across,
                                Vec2::Y * 1.75,
                                Vec2::X * 1.75,
                                Vec2::NEG_X * 1.75,
                                Vec2::NEG_Y * 1.75,
                                Vec2::X,
                                Vec2::Y,
                                Vec2::NEG_Y,
                                Vec2::NEG_X,
                            ]
                            .into_iter()
                            .map(|by| there + by)
                            .find(|at| {
                                ground.is_open(at.floor().as_ivec2(), false)
                                    && !ground.is_walled_off(*at, there)
                            })
                            .map(|here| (here, there))
                        } else {
                            let step = if site.is_some() { 3. } else { 1. };
                            [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
                                .into_iter()
                                .map(|dir| there + dir * step)
                                .find(|at| ground.is_open(at.floor().as_ivec2(), false))
                                .map(|here| (here, there))
                        }
                    };
                    if let Some((here, there)) = view
                        && ground.is_open(here.floor().as_ivec2(), false)
                    {
                        if *wanted == Try::Entrance {
                            run.tries.service = (run.tries.service + 1) % 3;
                        } else if *wanted == Try::SideStreet {
                            let count = if stop == Stop::Station {
                                2
                            } else {
                                streets.len() + 1
                            };
                            run.tries.street = (n + 1) % count;
                        }
                        run.tries.overview = Some(here);
                        run.me.is_out = true;
                        player.aboard = false;
                        player.dash = None;
                        player.shove = Vec2::ZERO;
                        player.queued_dash = None;
                        player.facing = (there - here).normalize_or_zero();
                        *pos = Pos::at(here, 0.);
                    }
                }
            }
            Try::Photograph => run.tries.photograph = !run.tries.photograph,
            Try::Wide => run.tries.wide = !run.tries.wide,
            Try::Fly => {
                run.tries.flying = !run.tries.flying;
                run.tries.overview = None;
                if run.tries.flying {
                    (player.tram, player.dash, player.leap) = (None, None, None);
                } else if let Journey::Docked(stop) = run.journey {
                    // Not inside a wall.
                    let map = bounds(stop);
                    let from = pos.tile.floor().as_ivec2();
                    let place = (map.min.x..=map.max.x)
                        .flat_map(|x| (map.min.y..=map.max.y).map(move |y| IVec2::new(x, y)))
                        .filter(|cell| ground.is_open(*cell, false))
                        .min_by_key(|cell| cell.distance_squared(from));
                    if let Some(cell) = place {
                        *pos = Pos::at(cell.as_vec2() + 0.5, 0.);
                    }
                }
            }
            Try::ChangeLight => {
                run.tries.light = (run.tries.light + 1) % LIGHTS.len();
                run.hour = LIGHTS[run.tries.light];
            }
            Try::Night => run.hour += (22.0 - run.hour).rem_euclid(24.0),
            Try::Deeper => match run.skip_ahead(&mut ground) {
                Some(tile) => {
                    run.me.is_out = true;
                    player.aboard = false;
                    *pos = Pos::at(tile, 0.0);
                }
                None => {
                    say.write(Say::new("Go to the Nuclear facility first."));
                }
            },
            Try::Cold => run.me.warmth = run.max_warmth() * 0.12,
            Try::Fall => run.fall(Ending::Killed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_number_visits_its_whole_land_once_before_repeating() {
        for first in Stop::ALL
            .into_iter()
            .filter(|s| districts::name(*s).is_some())
        {
            let count = Stop::ALL
                .into_iter()
                .filter(|s| s.land() == first.land() && districts::name(*s).is_some())
                .count();
            let mut here = first;
            let mut seen = Vec::new();
            for _ in 0..count {
                assert!(!seen.contains(&here));
                seen.push(here);
                here = next_in_land(first, Journey::Docked(here));
                assert_eq!(here.land(), first.land());
            }
            assert_eq!(here, first);
        }
    }
}
