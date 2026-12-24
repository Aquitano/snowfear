//! The train behind. It is the clock while somebody is outside, it comes alongside when it has caught
//! up, and it gets shorter with every car that is cut off.

use bevy::prelude::*;

use crate::{
    art::{Art, GROUND_CHUNK, Look, TRACK_EDGE, models::FLOOR},
    controls::{Button, Controls},
    effects::{Banner, Effects, Particle, Say, flash, ring, spray},
    ground::{Deck, Ground, Side},
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    lamps::Soft,
    legacy::Legacy,
    loot::{Chance, Rich, RichKind, drop_loot},
    menu::Menu,
    player::Player,
    run::{Ending, Journey, LEG_SECONDS, Loot, Run},
    sound::{By, Cue, by},
    stops::{AtStop, bounds},
    strangers::{Breed, Stranger, choose_wave, new_stranger, spawn_stranger},
    train::{CAR_PITCH, DOOR_Y, Kind, TRAIN_WIDTH, car_start},
    view::{Focus, Glow, Halo},
};

/// Where the other track lies.
pub const DECK_X: f32 = 7.0;
/// Seconds between the two trains at the start of a round, and after it has let go.
const FIRST_GAP: f32 = 115.0;
const NEXT_GAP: f32 = 80.0;
const WIDEST_GAP: f32 = 170.0;
pub const NEAR: f32 = 30.0;
/// From here on it brings its weather with it.
const STORM_FROM: f32 = 14.0;
const COMES_IN: f32 = 4.6;
const STAYS: f32 = 70.0;
const LAST_STAYS: f32 = 150.0;
const PARTS_IN: f32 = 5.0;
const WARNS_AT: f32 = 15.0;
const HELP_EVERY: f32 = 14.0;
const WAVE_AT_A_STOP_EVERY: f32 = 8.5;
const CUT_SECONDS: f32 = 1.3;
const CARS: usize = 3;
const RED: Vec3 = Vec3::new(1.0, 0.16, 0.1);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase {
    /// Pulls up, with so many seconds to go.
    Coming(f32),
    /// Runs beside the train until the tracks split.
    Beside(f32),
    /// So many seconds since they did.
    Parting(f32),
}

#[derive(Clone, Debug)]
pub struct Rival {
    /// Seconds behind.
    pub gap: f32,
    pub cars: usize,
    /// How many times it has been alongside.
    pub meetings: u32,
    pub phase: Option<Phase>,
    /// It has reached the stop where the train stands.
    pub is_here: bool,
    /// The whistle has been blown for it.
    pub is_called: bool,
    /// What the driver has left, once somebody has hurt him.
    driver_health: Option<f32>,
    next_wave: f32,
    /// Where it is, from where it runs beside the train.
    offset: Vec2,
    /// Rounds won before this one make it stronger.
    line: u32,
    quiet_for: f32,
}

impl Rival {
    pub fn new(legacy: Legacy) -> Self {
        Self {
            gap: FIRST_GAP,
            cars: CARS,
            meetings: 0,
            phase: None,
            is_here: false,
            is_called: false,
            driver_health: None,
            next_wave: 0.0,
            offset: Vec2::ZERO,
            line: legacy.line,
            quiet_for: 0.0,
        }
    }

    pub fn is_beside(&self) -> bool {
        matches!(self.phase, Some(Phase::Beside(_)))
    }

    /// 1 is as fast as a train with a good steady fire.
    fn pace(&self) -> f32 {
        0.76 + 0.05 * (self.meetings + self.line) as f32
    }

    pub fn rank(&self) -> u32 {
        self.meetings + self.line
    }

    /// Only the driver is left, and what he drives.
    pub fn is_last(&self) -> bool {
        self.cars <= 1
    }

    /// Seconds until the tracks split.
    pub fn time_left(&self) -> Option<f32> {
        match self.phase {
            Some(Phase::Beside(left)) => Some(left),
            _ => None,
        }
    }
}

/// Belongs to the other train and goes where it goes.
#[derive(Component)]
pub struct OnRival;

#[derive(Component)]
pub struct RivalTrack(f32);

/// Cut loose, and slower with every moment.
#[derive(Component)]
pub struct Adrift(f32);

/// Something he has a word to say about.
#[derive(Message, Clone, Copy, PartialEq, Debug)]
pub enum Radio {
    Begins,
    Built(Kind),
    Armed,
    Near,
    Here,
    Comes,
    Cut,
    Halved,
    Gone,
    Called,
    Idle,
}

const HIM: &str = "RADIO";

fn line_for(run: &mut Run, about: Radio) -> Option<String> {
    let coal = run.tally.coal_burnt;
    let kills = run.tally.kills;
    let level = run.level;
    let knows_you = run.legacy.rounds > 0;
    let lines: Vec<String> = match about {
        Radio::Begins if knows_you => vec![
            "You again. I kept your seat warm.".into(),
            "I still have your coat on.".into(),
            "Last time you were slower. I am not.".into(),
        ],
        Radio::Begins => vec!["There is a train behind you. It does not stop.".into()],
        Radio::Built(kind) => vec![
            format!("I heard hammering. A {}. For me?", kind.make().name),
            format!("I had a {} once. Look behind you.", kind.make().name),
        ],
        Radio::Armed => vec!["Now you have a gun. So have I.".into()],
        Radio::Near => vec![
            "I can see your lamp.".into(),
            "Stay a little. The snow is soft.".into(),
            format!("{coal} pieces of coal. I counted the smoke."),
        ],
        Radio::Here => vec!["I am at the platform. Which one are you?".into()],
        Radio::Comes => vec![
            "Open the side door. It is only me.".into(),
            "They have not eaten since your last stop.".into(),
            format!("{kills} of mine. I will take {kills} of you."),
        ],
        Radio::Cut => vec![
            "That was not my car. That was theirs.".into(),
            "Lighter. Faster. Thank you.".into(),
        ],
        Radio::Halved => vec!["Turn out the lights.".into()],
        Radio::Gone => vec![
            "The next junction, then.".into(),
            "You smell of smoke. I will find you.".into(),
        ],
        Radio::Called => vec!["You called?".into()],
        Radio::Idle => vec![
            "Do you count the things in your car? I do.".into(),
            "Somebody is standing behind you. No. There.".into(),
            format!("Level {level}. I was level {} when I stopped.", level + 1),
            "It is warmer over here.".into(),
        ],
    };
    run.rng.choice(&lines).cloned()
}

pub fn speak(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut wanted: MessageReader<Radio>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut quiet: Local<f32>,
    mut idle: Local<f32>,
) {
    let dt = time.delta_secs();
    *quiet -= dt;
    *idle += dt;
    let mut about = wanted.read().last().copied();
    if about.is_none() && *idle > 55.0 && run.trips > 0 && run.rival.phase.is_none() {
        about = Some(Radio::Idle);
    }
    let Some(about) = about.filter(|_| *quiet <= 0.0) else {
        return;
    };
    *quiet = 7.0;
    *idle = 0.0;
    if let Some(line) = line_for(&mut run, about) {
        cues.write(by(Cue::RadioSpeaks));
        say.write(Say::by(HIM, line));
    }
}

pub fn follow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    player: Single<(&Player, &Pos)>,
    strangers: Query<(&Stranger, &Pos)>,
    mut lamps: Query<&mut Glow, With<AtStop>>,
    parts: Query<Entity, Or<(With<OnRival>, With<RivalTrack>)>>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let (player, at) = *player;
    let before = run.rival.gap;
    let passes = |mark: f32, now: f32| before > mark && now <= mark;
    let mut wants_storm: f32 = 0.0;
    match (run.journey, run.rival.phase) {
        (Journey::Rolling, _) => {}
        (Journey::Docked(_), _) if !run.rival.is_here => {
            run.rival.gap = (before - dt).max(0.0);
            let now = run.rival.gap;
            wants_storm = ((STORM_FROM + 8.0 - now) / 8.0).clamp(0.0, 1.0);
            if passes(NEAR, now) {
                cues.write(by(Cue::HornFar));
                radio.write(Radio::Near);
                banner.warn("It is close", "30 seconds.");
            }
            if passes(STORM_FROM, now) {
                cues.write(by(Cue::Horn));
                effects.jolt(3.0);
            }
            if now == 0.0 {
                run.rival.is_here = true;
                run.rival.next_wave = 1.0;
                cues.write(by(Cue::Horn));
                effects.jolt(8.0);
                banner.warn("It is here", "Get aboard and drive.");
                radio.write(Radio::Here);
                for mut lamp in &mut lamps {
                    lamp.color = RED;
                    lamp.flicker = 0.5;
                }
            }
        }
        (Journey::Docked(stop), _) => {
            wants_storm = 1.0;
            run.rival.next_wave -= dt;
            let is_out = !player.aboard;
            let company = strangers.iter().filter(|(other, _)| !other.aboard).count();
            if run.rival.next_wave <= 0.0 && is_out && company < 9 {
                run.rival.next_wave = WAVE_AT_A_STOP_EVERY;
                let rank = run.rival.rank();
                let places = places_in_the_dark(&ground, stop, at.tile);
                for breed in choose_wave(&mut run.rng, 4 + 2 * rank, rank) {
                    if let Some(tile) = run.rng.choice(&places) {
                        let other = new_stranger(breed, false).hunt_at_once();
                        let entity = spawn_stranger(&mut commands, &art, *tile, 0.0, other);
                        commands.entity(entity).insert(AtStop);
                    }
                }
            }
        }
        (Journey::Leg { left, .. }, None) => {
            run.rival.is_here = false;
            let gains = (run.pace() - run.rival.pace()) * dt;
            run.rival.gap = (before + gains).clamp(0.0, WIDEST_GAP);
            if passes(NEAR, run.rival.gap) {
                cues.write(by(Cue::HornFar));
                radio.write(Radio::Near);
            }
            let is_due = run.rival.gap == 0.0 || run.rival.is_called;
            if is_due && (15.0..LEG_SECONDS - 5.0).contains(&left) {
                run.rival.phase = Some(Phase::Coming(COMES_IN));
                run.rival.offset = coming_from(1.0);
                spawn_rival(&mut commands, &art, &mut run);
                cues.write(by(Cue::Horn));
                radio.write(Radio::Comes);
                banner.warn("Beside you", "It has caught up.");
                effects.jolt(5.0);
            }
        }
        (Journey::Leg { .. }, Some(phase)) => {
            wants_storm = 0.55;
            run.rival.phase = Some(match phase {
                Phase::Coming(left) if left > dt => {
                    effects.jolt(1.0);
                    Phase::Coming(left - dt)
                }
                Phase::Coming(_) => {
                    ground.deck = Some(Deck {
                        cars: run.rival.cars,
                        blocked: deck_blocks(run.rival.cars),
                    });
                    effects.jolt(7.0);
                    cues.write(by(Cue::Lurch));
                    run.rival.next_wave = HELP_EVERY;
                    run.rival.quiet_for = 0.0;
                    Phase::Beside(if run.rival.is_last() {
                        LAST_STAYS
                    } else {
                        STAYS
                    })
                }
                Phase::Beside(left) => {
                    let now = left - dt;
                    run.rival.next_wave -= dt;
                    if run.rival.next_wave <= 0.0 && now > 12.0 {
                        run.rival.next_wave = HELP_EVERY;
                        send_help(&mut commands, &art, &mut run);
                    }
                    let is_quiet = strangers.iter().all(|(other, _)| !other.is_awake());
                    run.rival.quiet_for = if is_quiet && player.aboard {
                        run.rival.quiet_for + dt
                    } else {
                        0.0
                    };
                    if left > WARNS_AT && now <= WARNS_AT {
                        banner.warn("The tracks split", "15 seconds. Get back aboard.");
                        cues.write(by(Cue::Horn));
                    }
                    if now > 0.0 && run.rival.quiet_for < 7.0 {
                        Phase::Beside(now)
                    } else {
                        let is_over_there = !player.aboard || player.leap.is_some();
                        if is_over_there && run.ending.is_none() {
                            run.ending = Some(Ending::CarriedOff);
                        }
                        let driver = strangers.iter().find(|(it, _)| it.breed == Breed::Driver);
                        run.rival.driver_health = driver.map(|(it, _)| it.health());
                        ground.deck = None;
                        effects.jolt(6.0);
                        cues.write(by(Cue::Lurch));
                        cues.write(by(Cue::HornFar));
                        Phase::Parting(0.0)
                    }
                }
                Phase::Parting(since) => Phase::Parting(since + dt),
            });
            if let Some(Phase::Parting(since)) = run.rival.phase
                && since > PARTS_IN
            {
                for entity in &parts {
                    commands.entity(entity).despawn();
                }
                run.rival.phase = None;
                run.rival.is_called = false;
                run.rival.meetings += 1;
                run.rival.gap = NEXT_GAP - 6.0 * run.rival.rank() as f32;
                radio.write(Radio::Gone);
            }
        }
    }
    let reaches = 1.0 - (-1.4 * dt).exp();
    motion.storm += (wants_storm - motion.storm) * reaches;
}

/// How far it still is when this share of the way is left.
fn coming_from(share: f32) -> Vec2 {
    Vec2::new(15.0 * share * share, 40.0 * share)
}

/// Moves everything on the other train along with it.
pub fn pull_up(
    mut commands: Commands,
    time: Res<Time>,
    mut run: ResMut<Run>,
    motion: Res<Motion>,
    focus: Res<Focus>,
    mut parts: Query<&mut Pos, (With<OnRival>, Without<RivalTrack>)>,
    mut adrift: Query<(Entity, &mut Adrift, &mut Pos), (Without<OnRival>, Without<RivalTrack>)>,
    mut tracks: Query<(&RivalTrack, &mut Pos), Without<OnRival>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (entity, mut speed, mut pos) in &mut adrift {
        speed.0 += 7.0 * dt;
        pos.tile.y += speed.0 * dt;
        if pos.tile.y > 80.0 {
            commands.entity(entity).despawn();
        }
    }
    let Some(phase) = run.rival.phase else { return };
    let offset = match phase {
        Phase::Coming(left) => coming_from(left / COMES_IN),
        Phase::Beside(_) => Vec2::ZERO,
        Phase::Parting(since) => {
            let share = since / PARTS_IN;
            Vec2::new(22.0 * share * share, 34.0 * share * share)
        }
    };
    let moved = offset - run.rival.offset;
    if moved != Vec2::ZERO {
        for mut pos in &mut parts {
            pos.tile += moved;
        }
        run.rival.offset = offset;
    }
    let scroll = motion.odometer.rem_euclid(GROUND_CHUNK);
    let home = ((focus.0.y - scroll) / GROUND_CHUNK).floor();
    for (RivalTrack(row), mut pos) in &mut tracks {
        let x = DECK_X + offset.x - TRACK_EDGE;
        pos.tile = Vec2::new(x, (row + home) * GROUND_CHUNK + scroll);
    }
}

/// The tiles of a car that something stands on, from its first one.
const CAGE: IVec2 = IVec2::new(3, 2);
const CHEST: IVec2 = IVec2::new(3, 5);

fn deck_blocks(cars: usize) -> bevy::platform::collections::HashSet<IVec2> {
    (0..cars as i32)
        .flat_map(|car| [CAGE, CHEST].map(|cell| cell + IVec2::Y * car * CAR_PITCH as i32))
        .collect()
}

fn lever_at(cars: usize) -> Vec2 {
    Vec2::new(DECK_X + 2.0, car_start(cars - 1) - 0.8)
}

fn spawn_rival(commands: &mut Commands, art: &Art, run: &mut Run) {
    let from = run.rival.offset;
    let pos = |x: f32, y: f32, height: f32| Pos::new(DECK_X + x + from.x, y + from.y, height);
    let near = Layer::NearSide;
    for row in -3..=3 {
        commands.spawn((
            crate::InRun,
            RivalTrack(row as f32),
            pos(0.0, 0.0, 0.0),
            Layer::Ground,
            Nudge(19.0),
            art.sprite(Look::Track),
        ));
    }
    let tinted = |look: Look| {
        let (sprite, anchor) = art.sprite(look);
        let color = Color::srgb(0.9, 0.62, 0.58);
        (Sprite { color, ..sprite }, anchor)
    };
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(0.0, 0.0, 0.0),
        near,
        Nudge(-30.0),
        tinted(Look::Engine { plough: true }),
    ));
    let lamp = |radius: f32, power: f32, lift: f32| Glow {
        color: RED,
        radius,
        power,
        flicker: 0.12,
        lift,
        in_train: false,
        halo: Some(Halo {
            radius: radius * 0.25,
            power: 0.8,
            lift,
        }),
    };
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(3.9, -11.25, 39.0),
        near,
        Visibility::default(),
        lamp(230.0, 1.9, 0.0),
    ));
    // The back wall of the engine would be a black hole without it.
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(2.0, 0.7, 46.0),
        near,
        Visibility::default(),
        Soft,
        lamp(110.0, 0.8, 0.0),
    ));
    let cars = run.rival.cars;
    let unknown = run.unknown_recipes();
    let mut drawings = unknown.clone();
    run.rng.shuffle(&mut drawings);
    for car in 0..cars {
        let start = car_start(car);
        commands.spawn((
            crate::InRun,
            OnRival,
            pos(0.0, start, 0.0),
            near,
            Nudge(-25.0),
            art.sprite(Look::DeckCar),
        ));
        commands.spawn((
            crate::InRun,
            OnRival,
            pos(3.75, start + 7.6, FLOOR),
            near,
            art.sprite(Look::RedLamp),
            lamp(150.0, 1.15, 24.0),
        ));
        let cage = CAGE.as_vec2() + 0.5;
        commands.spawn((
            crate::InRun,
            OnRival,
            pos(cage.x, start + cage.y, FLOOR),
            near,
            art.sprite(Look::Cage),
        ));
        let chest = CHEST.as_vec2() + 0.5;
        let mut yields = vec![
            Loot::Rounds,
            Loot::Scrap,
            Loot::Scrap,
            Loot::Coal,
            Loot::Ember,
        ];
        yields.extend(match car {
            0 => vec![Loot::Flare],
            _ => vec![Loot::Rounds, Loot::Scrap, Loot::Coal, Loot::Ember],
        });
        // The farther back, the better.
        if car + 1 == cars || car > 0 {
            yields.extend(drawings.pop().map(Loot::Drawing));
        }
        commands.spawn((
            crate::InRun,
            OnRival,
            pos(chest.x, start + chest.y, FLOOR),
            near,
            art.sprite(Look::Chest { open: false }),
            Rich {
                kind: RichKind::Chest,
                left: 2.0,
                yields,
                cell: None,
            },
        ));
    }
    if cars > 1 {
        spawn_lever(commands, art, cars, from);
    }
    commands.spawn((
        crate::InRun,
        OnRival,
        Action::LeapBack,
        pos(0.35, DOOR_Y, FLOOR),
        near,
        Visibility::default(),
    ));

    let rank = run.rival.rank();
    let mut crew = Vec::new();
    for car in 0..cars {
        let budget = if car == 0 { 4 + 3 * rank } else { 3 + 2 * rank };
        let wave = choose_wave(&mut run.rng, budget, rank);
        crew.extend(wave.into_iter().map(|breed| (breed, car)));
    }
    for (index, (breed, car)) in crew.into_iter().enumerate() {
        let spot = Vec2::new(
            0.6 + (index % 3) as f32 * 0.9,
            car_start(car) + 1.2 + (index * 5 % 7) as f32,
        );
        let at = pos(spot.x, spot.y, FLOOR);
        let entity = spawn_stranger(commands, art, at.tile, FLOOR, new_stranger(breed, false));
        commands.entity(entity).insert(OnRival);
    }
    if cars == 1 {
        let mut driver = new_stranger(Breed::Driver, false);
        let whole = Stranger::most_health(Breed::Driver) * (1.0 + 0.3 * run.legacy.line as f32);
        driver.set_health(run.rival.driver_health.unwrap_or(whole));
        let at = pos(2.0, 0.9, FLOOR);
        let entity = spawn_stranger(commands, art, at.tile, FLOOR, driver);
        commands.entity(entity).insert(OnRival);
    }
}

fn spawn_lever(commands: &mut Commands, art: &Art, cars: usize, from: Vec2) {
    commands.spawn((
        crate::InRun,
        OnRival,
        Action::Coupling,
        Pos {
            tile: lever_at(cars) + from,
            height: FLOOR,
        },
        Layer::NearSide,
        art.sprite(Look::Lever),
        Soft,
        Glow {
            color: Vec3::new(1.0, 0.75, 0.3),
            radius: 60.0,
            power: 0.8,
            flicker: 0.3,
            lift: 14.0,
            in_train: false,
            halo: None,
        },
    ));
}

/// More of them climb up at the far end.
fn send_help(commands: &mut Commands, art: &Art, run: &mut Run) {
    let rank = run.rival.rank();
    let end = car_start(run.rival.cars) - 1.8;
    for breed in choose_wave(&mut run.rng, 2 + rank, rank) {
        let tile = Vec2::new(
            DECK_X + 0.7 + run.rng.f32() * 1.8,
            end - run.rng.f32() * 2.0,
        );
        let other = new_stranger(breed, false).hunt_at_once();
        let entity = spawn_stranger(commands, art, tile, FLOOR, other);
        commands.entity(entity).insert(OnRival);
    }
}

/// Free tiles just out of sight.
fn places_in_the_dark(ground: &Ground, stop: crate::stops::Stop, from: Vec2) -> Vec<Vec2> {
    let area = bounds(stop);
    (area.min.y..=area.max.y)
        .flat_map(|y| (area.min.x + 2..=area.max.x).map(move |x| IVec2::new(x, y)))
        .filter(|cell| ground.is_open(*cell, false))
        .map(|cell| cell.as_vec2() + 0.5)
        .filter(|tile| (7.0..12.0).contains(&tile.distance(from)))
        .collect()
}

/// The last car goes, with everybody who stands on it.
pub fn cut_loose(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    menu: Res<Menu>,
    controls: Res<Controls>,
    mut run: ResMut<Run>,
    mut ground: ResMut<Ground>,
    mut chance: ResMut<Chance>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    mut radio: MessageWriter<Radio>,
    player: Single<(&mut Player, &mut Pos, &mut Target)>,
    parts: Query<(Entity, &Pos), (With<OnRival>, Without<Player>)>,
) {
    let (player, mut at, mut target) = player.into_inner();
    let is_at_it = target.action == Some(Action::Coupling) && run.rival.is_beside();
    if !is_at_it || menu.is_open() || player.dazed > 0.0 {
        return;
    }
    if !controls.of(Button::Use).held {
        target.held = 0.0;
        return;
    }
    let ticks = |held: f32| (held * 5.0) as u32;
    let before = ticks(target.held);
    target.held_by = Some(Button::Use);
    target.held += time.delta_secs() / CUT_SECONDS;
    let lever = lever_at(run.rival.cars);
    if ticks(target.held) != before {
        cues.write(By(Cue::HitsIron, 0.7 + target.held * 0.5));
        effects.jolt(2.0);
        let sparks = Color::srgb(1.0, 0.7, 0.3);
        let from = Pos {
            tile: lever,
            height: FLOOR,
        };
        spray(&mut commands, &art, from, Layer::NearSide, sparks, 6);
    }
    if target.held < 1.0 {
        return;
    }
    target.held = 0.0;
    run.rival.cars -= 1;
    run.tally.cars_cut += 1;
    let cars = run.rival.cars;
    if let Some(deck) = &mut ground.deck {
        deck.cars = cars;
    }
    let cut = car_start(cars) - 1.0;
    for (entity, pos) in &parts {
        if pos.tile.y >= cut - 0.1 {
            commands
                .entity(entity)
                .remove::<(OnRival, Action, Rich, Stranger)>()
                .insert(Adrift(0.5));
        }
    }
    at.tile.y = at.tile.y.min(cut - 0.35);
    if let Some(Phase::Beside(left)) = &mut run.rival.phase {
        *left += 10.0;
    }
    if cars > 1 {
        spawn_lever(&mut commands, &art, cars, Vec2::ZERO);
    }
    let from = Pos {
        tile: lever,
        height: FLOOR,
    };
    cues.write(by(Cue::Uncoupled));
    cues.write(by(Cue::Boom));
    radio.write(Radio::Cut);
    effects.jolt(14.0);
    effects.freeze(9);
    let fire = Color::srgb(1.0, 0.65, 0.3);
    spray(&mut commands, &art, from, Layer::NearSide, fire, 70);
    ring(&mut commands, &art, from, Layer::NearSide, fire, 3.0);
    flash(
        &mut commands,
        from,
        Vec3::new(1.0, 0.7, 0.4),
        260.0,
        3.0,
        0.3,
    );
    banner.show(
        "Cut loose",
        match cars {
            1 => "One car left. He stands on it himself.".into(),
            _ => format!("{cars} cars left."),
        },
    );
    let mut cargo = vec![Loot::Ember; 6];
    cargo.extend([Loot::Coal; 5]);
    cargo.extend([Loot::Scrap; 5]);
    cargo.extend([Loot::Rounds; 3]);
    for loot in cargo {
        drop_loot(
            &mut commands,
            &art,
            &mut chance,
            loot,
            at.tile,
            Some(Side::Deck),
        );
    }
}

/// Snow that is torn up between the two trains.
pub fn tear_up_snow(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    run: Res<Run>,
    mut chance: ResMut<Chance>,
) {
    if run.rival.phase.is_none() || time.delta_secs() == 0.0 {
        return;
    }
    let rng = &mut chance.0;
    let x = if rng.bool() { 5.6 } else { 11.6 } + rng.f32() * 0.6 + run.rival.offset.x;
    commands.spawn((
        crate::effects::speck(&art, Color::srgb(0.86, 0.92, 0.97), 2.0),
        Particle {
            drift: Vec2::new(rng.f32() - 0.5, 7.0),
            rise: 40.0 + 40.0 * rng.f32(),
            gravity: 160.0,
            left: 0.6,
        },
        Pos::new(x, -4.0 + 30.0 * rng.f32(), 2.0),
        Layer::NearSide,
    ));
}

/// Whether somebody could jump over now, and to where.
pub fn leap_over(run: &Run, aboard: bool) -> Option<Vec2> {
    run.rival.is_beside().then_some(if aboard {
        Vec2::new(DECK_X + 0.6, DOOR_Y)
    } else {
        Vec2::new(TRAIN_WIDTH - 0.7, DOOR_Y)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_gets_stronger_and_faster_each_time() {
        let mut rival = Rival::new(Legacy::default());
        let before = (rival.pace(), rival.rank());
        rival.meetings += 1;
        assert!(rival.pace() > before.0 && rival.rank() > before.1);
        let next_line = Rival::new(Legacy {
            line: 2,
            ..default()
        });
        assert!(next_line.rank() == 2 && next_line.pace() < 1.0);
    }

    #[test]
    fn nothing_on_the_deck_stands_in_the_way_to_the_lever() {
        for cars in 2..=CARS {
            let ground = Ground {
                deck: Some(Deck {
                    cars,
                    blocked: deck_blocks(cars),
                }),
                ..default()
            };
            let from = Vec2::new(DECK_X + 0.6, DOOR_Y);
            assert!(ground.way(from, lever_at(cars), false).is_some());
        }
    }
}
