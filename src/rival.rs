//! The other train. Now and then it hunts this one: first its horn far away, then nearer, then its
//! lamp. A hot fire gets away from it. When it has caught up it comes alongside, and it gets shorter
//! with every car that is cut off.

use crate::dice::Dice;
use bevy::{math::ops, prelude::*, sprite::Anchor};

use crate::{
    art::{
        Art, GROUND_CHUNK, Look, TRACK_EDGE,
        creatures::{Act, Creature, Creatures},
        models::FLOOR,
    },
    controls::{Button, Controls},
    effects::{Banner, Effects, Particle, Say, flash, ring, spray},
    fire::Notch,
    ground::{Deck, Ground, Side},
    interact::{Action, Target},
    iso::{Layer, Nudge, Pos},
    journey::Motion,
    lamps::Soft,
    legacy::Legacy,
    loot::{Chance, Rich, RichKind, drop_loot},
    mate::lose,
    menu::Menu,
    player::Player,
    run::{Ending, Journey, Loot, Run},
    sound::{By, Cue, CueAt, by},
    strangers::{Breed, Stranger, choose_wave, new_stranger, spawn_stranger},
    train::{CAR_LENGTH, CAR_PITCH, Kind, TRAIN_WIDTH, car_at, car_start},
    turns::{Away, Others},
    view::{Focus, Glow, Outlook},
};

/// Where the other track lies.
pub const DECK_X: f32 = 7.0;
/// Metres between the two trains when the horn is heard for the first time, when it is heard again,
/// and when the lamp shows. From then on the distance is on the screen.
const HORN: f32 = 480.0;
const HORN_AGAIN: f32 = 360.0;
const LAMP: f32 = 240.0;
const LOST: f32 = 600.0;
/// On the ride before it can come it is only heard, this many seconds before the stop.
const FAR_HORN_AT: f32 = 18.0;
/// Seconds after that until one can rest again.
const FAR_HORN_STARTLES: f32 = 2.0;
/// Metres a second at the normal notch, and how much faster it is than that.
const METRES: f32 = 60.0;
const HUNTS_AT: f32 = 1.45;
/// Rides without it after it has been alongside, and after it has lost this train.
const RESTS_AFTER_MEETING: u32 = 3;
const RESTS_AFTER_LOSING: u32 = 2;
/// Nobody has a chance against it before this many stops, unless they have a gun.
const FIRST_AFTER: u32 = 3;
const FIRST_UNARMED: u32 = 4;
/// Closer to the next stop than this, in seconds, it does not come alongside any more.
const TOO_LATE: f32 = 13.0;
const GLANCE_SECONDS: f32 = 2.2;
/// Longer than the glance, so that it is still seen aboard.
const LAMPS_FLICKER: f32 = 3.4;
const COMES_IN: f32 = 4.6;
const STAYS: f32 = 70.0;
const LAST_STAYS: f32 = 150.0;
const PARTS_IN: f32 = 5.0;
/// Seconds without anybody on their feet after which it wants to leave.
const QUIET_UNTIL: f32 = 7.0;
const WARNS_AT: f32 = 15.0;
const HELP_EVERY: f32 = 8.0;
/// Waves that follow the first, and one more for each rank.
const WAVES: u32 = 3;
/// Limit reinforcements and driver health even after many wins.
const MAX_RANK: u32 = 6;
const CUT_SECONDS: f32 = 1.3;
pub const CARS: usize = 3;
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
    /// Metres behind, while it hunts.
    pub gap: Option<f32>,
    /// Rides until it hunts again.
    rests: u32,
    pub cars: usize,
    /// How many times it has been alongside.
    pub meetings: u32,
    pub phase: Option<Phase>,
    /// Comes at once, whatever the fire does.
    pub is_called: bool,
    /// What the driver has left, once somebody has hurt him.
    driver_health: Option<f32>,
    next_wave: f32,
    /// How many of them are still to come.
    pub waves: u32,
    /// Where it is, from where it runs beside the train.
    offset: Vec2,
    /// Rounds won before this one make it stronger.
    line: u32,
    quiet_for: f32,
    /// Seconds for which the picture still looks back at its lamp.
    glance: f32,
    /// Its horn has been heard or its lamp seen on this ride.
    is_noticed: bool,
}

impl Rival {
    pub fn new(legacy: Legacy) -> Self {
        Self {
            gap: None,
            rests: 0,
            cars: CARS,
            meetings: 0,
            phase: None,
            is_called: false,
            driver_health: None,
            next_wave: 0.0,
            waves: 0,
            offset: Vec2::ZERO,
            line: legacy.line.min(MAX_RANK),
            quiet_for: 0.0,
            glance: 0.0,
            is_noticed: false,
        }
    }

    pub fn is_beside(&self) -> bool {
        matches!(self.phase, Some(Phase::Beside(_)))
    }

    /// Where its near side runs while it is in the picture, and how far it still is behind.
    pub fn place(&self) -> Option<Vec2> {
        self.phase.map(|_| Vec2::X * DECK_X + self.offset)
    }

    /// Seen from the high camera, the approaching cab can briefly hide
    /// a crew member. Only show the silhouette while the line from their
    /// knees to the camera actually crosses the cab or the pressure drum.
    pub fn hides(&self, tile: Vec2) -> bool {
        let Some(engine) = self.place() else {
            return false;
        };
        let from = ((tile - engine) * crate::iso::HALF_TILE.x).extend(FLOOR + 8.);
        // In model space the sight line rises a pixel for each pixel
        // travelled along both horizontal axes.
        let crosses =
            |min: Vec3, max: Vec3| (min - from).max_element().max(0.) < (max - from).min_element();
        crosses(Vec3::new(-4., -84., 31.), Vec3::new(68., -10., 100.))
            || crosses(Vec3::new(0., -195., 22.), Vec3::new(64., -84., 82.))
    }

    pub fn is_hunting(&self) -> bool {
        self.gap.is_some() || self.is_called || self.phase.is_some()
    }

    /// Whether its horn has been heard on this ride, or it is here.
    pub fn is_heard(&self) -> bool {
        self.is_noticed || self.is_called || self.phase.is_some()
    }

    /// Metres behind, once its lamp has been seen.
    pub fn distance(&self) -> Option<f32> {
        self.gap.filter(|gap| *gap <= LAMP || self.glance < 0.0)
    }

    /// Whether it hunts on the ride that begins now.
    pub fn set_off(&mut self, trips: u32, is_armed: bool) {
        self.gap = None;
        self.glance = 0.0;
        self.is_noticed = false;
        if self.rests > 0 {
            self.rests -= 1;
            return;
        }
        let first = if is_armed { FIRST_AFTER } else { FIRST_UNARMED };
        if trips >= first {
            self.gap = Some(HORN + 30.0);
        }
    }

    /// No other line leads to where the train goes now.
    pub fn stays_away(&mut self) {
        self.gap = None;
    }

    /// Has been seen before and stays away for a while.
    pub fn resting(mut self) -> Self {
        self.rests = 2;
        self
    }

    /// Already close when a round begins.
    pub fn close_by(mut self, cars: usize, meetings: u32) -> Self {
        self.gap = Some(HORN_AGAIN + 40.0);
        self.cars = cars;
        self.meetings = meetings;
        self
    }

    #[cfg(test)]
    pub fn next_wave_in(&mut self, seconds: f32) {
        self.next_wave = seconds;
    }

    /// 1 is as fast as a train at the normal notch.
    fn pace(&self) -> f32 {
        HUNTS_AT + 0.05 * self.rank() as f32
    }

    pub fn rank(&self) -> u32 {
        (self.meetings + self.line).min(MAX_RANK)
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

/// The lamp of the other train, a long way behind.
#[derive(Component)]
pub struct FarLamp;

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
    Lost,
    Comes,
    Cut,
    Halved,
    Gone,
    Idle,
}

const HIM: &str = "RADIO";

fn line_for(run: &mut Run, about: Radio) -> Option<String> {
    let coal = run.tally.coal_burnt;
    let kills = run.tally.kills;
    let level = run.top_level();
    let knows_you = run.legacy.rounds > 0;
    let lines: Vec<String> = match about {
        Radio::Begins if knows_you => vec![
            "You again. I kept your seat warm.".into(),
            "I still have your coat on.".into(),
            "Last time you were slower. I am not.".into(),
        ],
        Radio::Begins => return None,
        Radio::Built(kind) => vec![
            format!("I heard hammering. A {}. For me?", kind.make().name),
            format!("I had a {} once. Look behind you.", kind.make().name),
        ],
        Radio::Armed => vec!["Now you have a gun. So have I.".into()],
        Radio::Near => vec![
            "I can see your lamp.".into(),
            "Stay a little. The snow is soft.".into(),
            match coal {
                0 => "Your chimney smokes. I like that.".into(),
                _ => format!("{coal} pieces of coal. I counted the smoke."),
            },
        ],
        Radio::Lost => vec![
            "Run. You will need all of that coal.".into(),
            "You smell of smoke. I will find you.".into(),
        ],
        Radio::Comes => vec![
            "Open the side door. It is only me.".into(),
            "They have not eaten since your last stop.".into(),
            match kills {
                0 => "You have not met them yet. You will.".into(),
                _ => format!("{kills} of mine. I will take {kills} of you."),
            },
        ],
        Radio::Cut => vec![
            "That was not my car. That was theirs.".into(),
            "Lighter. Faster. Thank you.".into(),
        ],
        Radio::Halved => vec!["Come up here, all of you.".into()],
        Radio::Gone => vec![
            "The next junction, then.".into(),
            "I counted your lamps.".into(),
        ],
        Radio::Idle => vec![
            "Do you count the things in your car? I do.".into(),
            "Somebody is standing behind you. No. There.".into(),
            format!("Level {level}. I was level {} when I stopped.", level + 1),
            "It is warmer over here.".into(),
        ],
    };
    run.rng.draw(&lines).cloned()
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
    if about == Some(Radio::Begins) {
        (*quiet, *idle) = (0.0, 0.0);
    }
    // Nobody knows him before he has shown himself.
    let is_known = run.rival.meetings > 0 || run.legacy.rounds > 0;
    if about.is_none() && *idle > 90.0 && is_known && run.rival.phase.is_none() {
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
    (menu, others): (Res<Menu>, Res<Others>),
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut outlook: ResMut<Outlook>,
    (mut say, mut cues, mut cues_there, mut radio): (
        MessageWriter<Say>,
        MessageWriter<By>,
        MessageWriter<CueAt>,
        MessageWriter<Radio>,
    ),
    mut players: Query<(&mut Player, &mut Pos), (Without<FarLamp>, Without<Stranger>)>,
    strangers: Query<(&Stranger, &Pos), Without<FarLamp>>,
    mut lamps: Query<(Entity, &mut Pos), With<FarLamp>>,
    parts: Query<Entity, Or<(With<OnRival>, With<RivalTrack>)>>,
) {
    let dt = time.delta_secs().min(0.05);
    if dt == 0.0 {
        return;
    }
    let are_all_aboard = players.iter().all(|(player, _)| {
        player
            .leap
            .as_ref()
            .map_or(player.aboard, |leap| leap.aboard)
    });
    let are_threatened = players.iter().any(|(player, _)| player.is_threatened);
    let mut wants_storm: f32 = 0.0;
    if run.rival.glance > 0.0 {
        run.rival.glance -= dt;
        // Whoever is attacked sees to that first.
        let is_over = run.rival.glance <= 0.0
            || are_threatened
            || players.iter().any(|(player, _)| player.dazed > 0.0);
        if is_over {
            run.rival.glance = -1.0;
            outlook.set_if_neq(Outlook(None));
        }
    }
    let end = car_start(crate::train::CARS) + 3.0;
    for (lamp, mut at) in &mut lamps {
        match run.rival.gap {
            Some(gap) => at.tile.y = far_lamp(end, gap),
            None => commands.entity(lamp).despawn(),
        }
    }
    match (run.journey, run.rival.phase) {
        (Journey::Rolling | Journey::Docked(_), _) => {
            // It does not stop where this train stops.
            if run.rival.gap.take().is_some() && !run.rival.is_beside() {
                run.rival.rests = RESTS_AFTER_LOSING;
                if run.rival.is_noticed {
                    cues.write(by(Cue::HornFar));
                    banner.show("You got away", "It went past on the other track.");
                    radio.write(Radio::Lost);
                }
            }
        }
        (Journey::Leg { left, .. }, None) => {
            let before = run.rival.gap;
            if let Some(before) = before {
                let now = before + (run.pace() - run.rival.pace()) * METRES * dt;
                let passes = |mark: f32| before > mark && now <= mark;
                run.rival.gap = Some(now.max(0.0));
                run.rival.is_noticed |= passes(HORN) || passes(HORN_AGAIN) || now <= LAMP;
                if passes(HORN) {
                    cues_there.write(Cue::HornFar.at(Vec2::new(2.0, 40.0)));
                    say.write(Say::new("A horn, far behind."));
                }
                if passes(HORN_AGAIN) {
                    cues.write(by(Cue::HornNear));
                    effects.jolt(1.0);
                    say.write(Say::new("The horn again. Closer."));
                }
                let is_new = run.rival.glance == 0.0;
                if now <= LAMP && is_new {
                    cues.write(by(Cue::Horn));
                    effects.jolt(3.0);
                    effects.flicker = LAMPS_FLICKER;
                    banner.warn(
                        "A lamp behind you",
                        "Turn the fire up to full and get away, or let it come.",
                    );
                    radio.write(Radio::Near);
                    spawn_far_lamp(&mut commands, far_lamp(end, now));
                    let is_reading =
                        menu.is_open() || others.of(&run).any(|place| place.menu.is_open());
                    let may_look = are_all_aboard && !are_threatened && !is_reading;
                    run.rival.glance = if may_look { GLANCE_SECONDS } else { -1.0 };
                    if may_look {
                        outlook.set_if_neq(Outlook(Some(Vec2::new(4.0, end + 3.0))));
                    }
                }
                if now > LOST {
                    run.rival.gap = None;
                    run.rival.rests = RESTS_AFTER_LOSING;
                    if run.rival.is_noticed {
                        let gone = match run.rival.glance {
                            0.0 => "Its horn is gone.",
                            _ => "Its lamp is gone.",
                        };
                        banner.show("You got away", gone);
                        radio.write(Radio::Lost);
                    }
                    run.rival.is_noticed = false;
                }
            }
            let is_only_heard = run.trips + 1 == FIRST_AFTER && before.is_none();
            // Sound the horn before a possible shortcut can carry us past it.
            let horn_at = if run.drill == crate::pit::Drill::Missing {
                FAR_HORN_AT
            } else {
                25.0
            };
            if is_only_heard && left <= horn_at - FAR_HORN_STARTLES {
                run.rival.is_noticed = false;
            } else if is_only_heard && left <= horn_at && !run.rival.is_noticed {
                run.rival.is_noticed = true;
                cues_there.write(Cue::HornFar.at(Vec2::new(2.0, 40.0)));
                say.write(Say::new("A horn, very far away. There is another train."));
            }
            let is_due = run.rival.gap == Some(0.0) || run.rival.is_called;
            if is_due && left > TOO_LATE && motion.tunnel.is_none() {
                run.rival.gap = None;
                run.rival.glance = 0.0;
                outlook.set_if_neq(Outlook(None));
                run.rival.phase = Some(Phase::Coming(COMES_IN));
                run.rival.offset = coming_from(1.0);
                spawn_rival(&mut commands, &art, &mut run);
                cues.write(by(Cue::Horn));
                radio.write(Radio::Comes);
                banner.warn("It is beside you", "They will jump over. You can too.");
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
                    run.rival.waves = WAVES + run.rival.rank();
                    run.rival.quiet_for = 0.0;
                    Phase::Beside(if run.rival.is_last() {
                        LAST_STAYS
                    } else {
                        STAYS
                    })
                }
                Phase::Beside(_)
                    if run.fire.turns_wheels()
                        && run.fire.notch == Notch::Full
                        && are_all_aboard =>
                {
                    banner.show("You got away", "Full fire leaves them behind.");
                    cues.write(by(Cue::HornFar));
                    let driver = strangers.iter().find(|(it, _)| it.breed == Breed::Driver);
                    run.rival.driver_health = driver.map(|(it, _)| it.health());
                    ground.deck = None;
                    Phase::Parting(0.0)
                }
                Phase::Beside(left) => {
                    // Nobody is left over there, so it does not stay for long. It still says so.
                    let is_done = run.rival.quiet_for > QUIET_UNTIL
                        && left > WARNS_AT
                        && run.rival.waves == 0;
                    let left = if is_done { WARNS_AT + dt / 2.0 } else { left };
                    let now = left - dt;
                    run.rival.next_wave -= dt;
                    if run.rival.next_wave <= 0.0 && now > WARNS_AT && run.rival.waves > 0 {
                        run.rival.next_wave = HELP_EVERY;
                        run.rival.waves -= 1;
                        send_help(&mut commands, &art, &mut run);
                    }
                    let is_quiet = strangers.iter().all(|(other, _)| !other.is_awake());
                    run.rival.quiet_for = if is_quiet && are_all_aboard {
                        run.rival.quiet_for + dt
                    } else {
                        0.0
                    };
                    if left > WARNS_AT && now <= WARNS_AT {
                        let hurry = if are_all_aboard {
                            "15 seconds. The last chance to jump over."
                        } else {
                            "15 seconds. Get back aboard."
                        };
                        banner.warn("The tracks split", hurry);
                        cues.write(by(Cue::Horn));
                    }
                    if now > 0.0 {
                        Phase::Beside(now)
                    } else {
                        let lost = carry_off(&mut run, &mut players);
                        if !lost.is_empty() {
                            let line = format!("The other train took the {}.", run.names(&lost));
                            banner.warn("Carried off", line);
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
                run.rival.is_noticed = false;
                run.rival.meetings += 1;
                run.rival.rests = RESTS_AFTER_MEETING;
                radio.write(Radio::Gone);
            }
        }
    }
    let reaches = 1.0 - ops::exp(-1.4 * dt);
    motion.storm += (wants_storm.max(run.weather) - motion.storm) * reaches;
}

/// Whoever is over there when the tracks split goes with it. If somebody is still at home, it is not
/// over, and this says who has gone.
fn carry_off(
    run: &mut Run,
    players: &mut Query<(&mut Player, &mut Pos), (Without<FarLamp>, Without<Stranger>)>,
) -> Vec<usize> {
    let is_over_there = |player: &Player| {
        let leap = player.leap.as_ref();
        !leap.map_or(player.aboard, |leap| leap.aboard)
    };
    if run.ending.is_some() || !players.iter().any(|(player, _)| is_over_there(player)) {
        return Vec::new();
    }
    if players.iter().all(|(player, _)| is_over_there(player)) {
        run.ending = Some(Ending::CarriedOff);
        return Vec::new();
    }
    let mut lost = Vec::new();
    for (mut player, mut pos) in players.iter_mut() {
        if is_over_there(&player) {
            lose(run, &mut player, &mut pos, Ending::CarriedOff);
            lost.push(player.who);
        }
    }
    lost.sort_unstable();
    lost
}

/// Where the lamp is drawn behind the last car. Nearer than it is, so that it fits into the picture.
fn far_lamp(end: f32, gap: f32) -> f32 {
    end + 1.0 + gap / 26.0
}

fn spawn_far_lamp(commands: &mut Commands, y: f32) {
    commands.spawn((
        crate::InRun,
        FarLamp,
        Pos::new(2.0, y, 30.0),
        Layer::NearSide,
        Visibility::default(),
        Soft,
        Glow::new(Vec3::new(1.0, 0.2, 0.12), 300.0, 1.7)
            .flickers(0.1)
            .halo(70.0, 1.1, 0.0),
    ));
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
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(0.0, 0.0, 0.0),
        near,
        Nudge(-30.0),
        art.sprite(Look::RivalEngine),
    ));
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(0., 0., 0.),
        near,
        Nudge(-29.5),
        Drive::default(),
        art.sprite(Look::RivalRods(0)),
    ));
    let lamp = |radius: f32, power: f32, lift: f32| {
        Glow::new(RED, radius, power)
            .flickers(0.12)
            .lifted(lift)
            .halo(radius * 0.25, 0.8, lift)
    };
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(3.9, -11.25, 39.0),
        near,
        Visibility::default(),
        lamp(230.0, 1.9, 0.0),
    ));
    commands.spawn((
        crate::InRun,
        OnRival,
        pos(2., -14.75, 41.),
        near,
        Visibility::default(),
        Soft,
        crate::lamps::Spotlight {
            axis: Vec3::new(-53., -155., -41.),
            radius: 45.,
        },
        lamp(290., 2.15, 0.),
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
    run.rng.mix(&mut drawings);
    for car in 0..cars {
        let start = car_start(car);
        commands.spawn((
            crate::InRun,
            OnRival,
            pos(0.0, start, 0.0),
            near,
            Nudge(-25.0),
            art.sprite(Look::DeckCar(car as u8)),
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
            art.sprite(prisoner(0)),
            Prisoner,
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
        let is_best = car + 1 == cars;
        if is_best {
            yields.extend([Loot::Rounds, Loot::Rounds]);
            yields.extend([Loot::Ember; 5]);
            yields.push(Loot::Made(run.best_prize()));
        } else {
            yields.extend(drawings.pop().map(Loot::Drawing));
        }
        let mut chest_there = commands.spawn((
            crate::InRun,
            OnRival,
            pos(chest.x, start + chest.y, FLOOR),
            near,
            art.sprite(Look::Chest { open: false }),
            Rich {
                kind: RichKind::Chest,
                left: 2.0,
                taken: 0.0,
                yields,
                cell: None,
            },
        ));
        if is_best {
            let gold = Vec3::new(1.0, 0.78, 0.3);
            chest_there.insert((
                Soft,
                Glow {
                    halo: None,
                    color: gold,
                    ..lamp(70.0, 1.0, 12.0)
                },
            ));
        }
    }
    if cars > 1 {
        spawn_lever(commands, art, cars, from);
    }

    let rank = run.rival.rank();
    let mut crew = Vec::new();
    for car in 0..cars {
        let budget = run.for_two(if car == 0 { 4 + 3 * rank } else { 3 + 2 * rank });
        let wave = choose_wave(&mut run.rng, budget, rank);
        crew.extend(wave.into_iter().map(|breed| (breed, car)));
    }
    // One of them has a gun from the first meeting on, or one could wait for all of them at home.
    crew.push((Breed::Shooter, 0));
    for (index, (breed, car)) in crew.into_iter().enumerate() {
        let spot = Vec2::new(
            0.6 + (index % 3) as f32 * 0.9,
            car_start(car) + 1.2 + (index * 5 % 7) as f32,
        );
        let at = pos(spot.x, spot.y, FLOOR);
        spawn_stranger(commands, art, at.tile, FLOOR, new_stranger(breed, false)).insert(OnRival);
    }
    if cars == 1 {
        let mut driver = new_stranger(Breed::Driver, false);
        let whole =
            Stranger::most_health(Breed::Driver) * run.boss_scale(0.3 * run.rival.line as f32);
        driver.set_boss_health(whole);
        if let Some(left) = run.rival.driver_health {
            driver.set_health(left);
        }
        let at = pos(2.0, 0.9, FLOOR);
        spawn_stranger(commands, art, at.tile, FLOOR, driver).insert(OnRival);
    }
}

fn spawn_lever(commands: &mut Commands, art: &Art, cars: usize, from: Vec2) {
    commands.spawn((
        crate::InRun,
        OnRival,
        Action::Coupling,
        Pos::at(lever_at(cars) + from, FLOOR),
        Layer::NearSide,
        art.sprite(Look::Lever),
        Soft,
        Glow::new(Vec3::new(1.0, 0.75, 0.3), 60.0, 0.8)
            .flickers(0.3)
            .lifted(14.0),
    ));
}

/// Keep the same pivot as the locomotive. As the trains draw level the
/// two speeds agree. The relative movement also counts during a pass.
#[derive(Component, Default)]
pub struct Drive(u8);

pub fn turn_wheels(
    motion: Res<Motion>,
    art: Res<Art>,
    mut engines: Query<(&Pos, &mut Drive, &mut Sprite, &mut Anchor)>,
) {
    for (pos, mut drive, mut sprite, mut anchor) in &mut engines {
        let phase = crate::art::drive_phase(motion.odometer - pos.tile.y);
        if drive.0 != phase {
            drive.0 = phase;
            art.repaint(
                Look::RivalRods(phase),
                Color::WHITE,
                &mut sprite,
                &mut anchor,
            );
        }
    }
}

/// Somebody in a cage.
#[derive(Component)]
pub struct Prisoner;

fn prisoner(frame: u8) -> Look {
    Look::Creature {
        who: Creature::Passenger,
        frame,
        direction: 0,
    }
}

pub fn pose_prisoners(
    time: Res<Time>,
    art: Res<Art>,
    creatures: Res<Creatures>,
    mut prisoners: Query<(&mut Sprite, &mut Anchor), With<Prisoner>>,
) {
    let seconds = time.elapsed_secs();
    let look = prisoner(creatures.frame(Creature::Passenger, Act::Idle, seconds, 0.0));
    for (mut sprite, mut anchor) in &mut prisoners {
        art.repaint(look, Color::WHITE, &mut sprite, &mut anchor);
    }
}

/// More of them climb up at the far end.
fn send_help(commands: &mut Commands, art: &Art, run: &mut Run) {
    let rank = run.rival.rank();
    let end = car_start(run.rival.cars) - 1.8;
    let budget = run.for_two(6 + 2 * rank);
    for breed in choose_wave(&mut run.rng, budget, rank) {
        let tile = Vec2::new(
            DECK_X + 0.7 + run.rng.f32() * 1.8,
            end - run.rng.f32() * 2.0,
        );
        let other = new_stranger(breed, false).hunt_at_once();
        spawn_stranger(commands, art, tile, FLOOR, other).insert(OnRival);
    }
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
    mut others: Query<(&mut Player, &mut Pos), (With<Away>, Without<OnRival>)>,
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
        let from = Pos::at(lever, FLOOR);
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
    // Whoever works at the coupling stays, and so does whoever stands beside them.
    at.tile.y = at.tile.y.min(cut - 0.35);
    let mut lost = Vec::new();
    for (mut other, mut at) in &mut others {
        if let Some(leap) = &mut other.leap {
            // If the car goes in mid-jump, turn back along the same arc to solid ground.
            if !leap.aboard && leap.to.y >= cut {
                std::mem::swap(&mut leap.from, &mut leap.to);
                leap.at = 1.0 - leap.at;
                leap.aboard = true;
            }
        } else if !other.aboard && at.tile.y >= car_start(cars) {
            lose(&mut run, &mut other, &mut at, Ending::LeftBehind);
            lost.push(other.who);
        } else if !other.aboard {
            at.tile.y = at.tile.y.min(cut - 0.35);
        }
    }
    lost.sort_unstable();
    if let Some(Phase::Beside(left)) = &mut run.rival.phase {
        *left += 10.0;
    }
    if cars > 1 {
        spawn_lever(&mut commands, &art, cars, Vec2::ZERO);
    }
    let from = Pos::at(lever, FLOOR);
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
    let left = match cars {
        1 => "One car left. He stands on it himself.".into(),
        _ => format!("{cars} cars left."),
    };
    match lost[..] {
        [] => banner.show("Cut loose", left),
        _ => {
            let took = format!("It took the {} with it.", run.names(&lost));
            banner.warn("Cut loose", format!("{left} {took}"));
        }
    }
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

/// Further away from the open side a dash is only a dash, in tiles.
const LEAPS_FROM: f32 = 1.4;

/// Whether somebody could jump over from here now, and to where.
pub fn leap_from(run: &Run, aboard: bool, at: Vec2) -> Option<Vec2> {
    let car = car_at(at.y);
    let start = car_start(car);
    if !run.rival.is_beside()
        || car >= run.rival.cars
        || !(start..start + CAR_LENGTH).contains(&at.y)
    {
        return None;
    }
    let y = at.y.clamp(start + 0.6, start + CAR_LENGTH - 0.6);
    let (edge, to) = if aboard {
        (TRAIN_WIDTH, DECK_X + 0.6)
    } else {
        (DECK_X, TRAIN_WIDTH - 0.7)
    };
    ((at.x - edge).abs() < LEAPS_FROM).then_some(Vec2::new(to, y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fire::Notch, train::DOOR_Y};

    #[test]
    fn a_passing_cab_briefly_covers_the_first_carriage() {
        let mut rival = Rival::new(Legacy::default());
        let window = Vec2::new(3.2, 1.9);
        assert!(!rival.hides(window));
        rival.phase = Some(Phase::Coming(0.7));
        rival.offset = Vec2::new(0., 7.);
        assert!(rival.hides(window));
        assert!(!rival.hides(Vec2::new(0.5, 1.9)));
        assert!(!rival.hides(window + Vec2::Y * CAR_PITCH));
        rival.offset = Vec2::ZERO;
        rival.phase = Some(Phase::Beside(20.));
        assert!(!rival.hides(window));
    }

    #[test]
    fn it_comes_now_and_then_and_never_at_first() {
        let mut rival = Rival::new(Legacy::default());
        let hunts: Vec<bool> = (0..10)
            .map(|trips| {
                rival.set_off(trips, true);
                let hunts = rival.is_hunting();
                if hunts {
                    rival.rests = RESTS_AFTER_MEETING;
                }
                hunts
            })
            .collect();
        assert!(!hunts[..FIRST_AFTER as usize].contains(&true));
        let visits = hunts.iter().filter(|hunts| **hunts).count();
        assert!((2..=3).contains(&visits), "{hunts:?}");
    }

    #[test]
    fn somebody_can_jump_from_any_shared_car() {
        let mut run = Run::new(1, Legacy::default());
        run.rival.phase = Some(Phase::Beside(0.0));
        run.rival.cars = 2;

        let second_car = Vec2::new(TRAIN_WIDTH - 0.4, 17.5);
        assert_eq!(leap_from(&run, true, Vec2::new(2.7, 9.5)), None);
        assert_eq!(leap_from(&run, true, Vec2::new(1.5, 13.5)), None);
        assert_eq!(
            leap_from(&run, true, second_car),
            Some(Vec2::new(DECK_X + 0.6, second_car.y))
        );
        assert_eq!(
            leap_from(&run, true, Vec2::new(TRAIN_WIDTH - 0.4, 27.5)),
            None
        );
    }

    #[test]
    fn only_a_full_fire_gets_away() {
        let rival = Rival::new(Legacy::default());
        assert!(Notch::Normal.pace() < rival.pace() && rival.pace() < Notch::Full.pace());
        assert_eq!(rival.distance(), None);
        let far = Rival {
            gap: Some(HORN),
            ..rival.clone()
        };
        assert_eq!(far.distance(), None, "only the horn so far");
        let near = Rival {
            gap: Some(LAMP - 1.0),
            ..rival
        };
        assert!(near.distance().is_some());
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
