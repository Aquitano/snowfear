//! Getting from stop to stop: how fast the fire drives the train, tunnels, and the light outside.

use bevy::prelude::*;

use crate::{
    art::Art,
    bridge::Bridge,
    controls::{Button, Controls},
    dread::{Dread, Face},
    effects::{Banner, Effects, Say},
    eyes::Eyes,
    feed::{Done, Feeding},
    ground::Ground,
    haunt::{Haunt, Stolen},
    hud::Message,
    interact::{Action, Target},
    iso::Pos,
    menu::{Menu, MenuKind},
    mouse::Cursor,
    own::Own,
    party::Party,
    player::Player,
    ride::Ride,
    rival::OnRival,
    run::{Journey, LEG_SECONDS, Run, Screen},
    sky::{Sky, aurora, daylight},
    sound::{By, Cue, by},
    station, steps,
    stops::{AtStop, Land, SHOWS_FLARES_AT, Stop, ice_of, indoors, slim, spawn_stop},
    strangers::Stranger,
    train::{CAR_PITCH, CARS, nearest_door},
    turns::Others,
    view::{Focus, Mood, Outlook, TITLE_VIEW, WorldCamera, lean},
    volume::Volume,
};

/// Exactly one column of the light pass in each step, so the land glides evenly. A white fire drives
/// twice as fast.
pub const TOP_SPEED: f32 = 7.5;
/// How much of the red at the edge goes in a second. After a hard blow it takes half of one.
const BLOW_FADES: f32 = 2.0;
/// Tiles per second gained each second, first while the couplings run tight and then with all cars.
const TAKING_UP_SLACK: f32 = 0.3;
const PULLING_AWAY: f32 = 1.6;
const COUPLINGS_TIGHT_AT: f32 = 0.25;
const BRAKING_SECONDS: f32 = 6.0;
pub const ARRIVING: f32 = BRAKING_SECONDS + 4.0;
const STOP_APPEARS_AT: f32 = 46.0;
/// Seconds before arrival at which the mouth of a tunnel comes into view far ahead. Early enough for the
/// mountain to be gone before the stop is there.
const TUNNEL: f32 = LEG_SECONDS - 4.0;
pub const TUNNEL_LENGTH: f32 = 64.0;
/// Where its mouth begins, seen from the first car. The train drives towards smaller y.
const TUNNEL_FROM: f32 = -62.0;
/// Behind this place nobody sees its end any more.
const TUNNEL_GONE: f32 = 60.0;
/// Tiles over which it gets dark.
const DUSK: f32 = 7.0;
/// How far ahead the picture moves, so that one sees it coming.
const LOOKS_AHEAD: f32 = 5.0;
/// And so many tiles through a doorway, for whoever is this near to it.
const PEEKS: f32 = 2.2;
const PEEKS_WITHIN: f32 = 3.0;
const TUNNELS: f32 = 0.55;
/// Late dusk, when the lamps already count and the ruins still throw long shadows.
const TITLE_HOUR: f32 = 16.5;
/// Hours on the clock for each second at a stop.
const HOURS_PER_SECOND: f32 = 0.0125;
/// The sun does not go down before the second stop is over.
const WAITS_UNTIL: f32 = 16.4;
/// Hours at which the sun is about to go down, has gone, and is back.
const DUSK_AT: f32 = 16.2;
const NIGHT_AT: f32 = 17.4;
const DAWN_AT: f32 = 7.8;

#[derive(Resource, Default)]
pub struct Motion {
    /// Tiles per second.
    pub speed: f32,
    /// Tiles in this step.
    pub moved: f32,
    pub odometer: f32,
    /// How far the stop is from where it will be when the train stands. Negative while ahead.
    pub stop_offset: f32,
    /// The weather that the other train brings with it, 0 to 1.
    pub storm: f32,
    /// Where the mouth of the tunnel is through which this ride goes.
    pub tunnel: Option<f32>,
    /// The bridge on the way to the plant.
    pub bridge: Option<Bridge>,
    /// The player has had the middle of it.
    is_past_the_middle: bool,
    /// How dark the tunnel makes it where the player is, 0 to 1.
    pub darkness: f32,
}

impl Motion {
    pub fn is_in_a_tunnel(&self) -> bool {
        self.darkness > 0.5
    }

    /// The mouth of a tunnel comes into view far ahead.
    pub fn meet_a_tunnel(&mut self) {
        self.tunnel = Some(TUNNEL_FROM);
        self.is_past_the_middle = false;
    }

    /// How far inside the tunnel a place is, 0 to 1.
    fn darkness_at(&self, y: f32) -> f32 {
        let Some(mouth) = self.tunnel else { return 0.0 };
        let behind_the_mouth = (mouth - y) / DUSK;
        let before_the_end = (y - (mouth - TUNNEL_LENGTH)) / DUSK;
        behind_the_mouth.min(before_the_end).clamp(0.0, 1.0)
    }
}

/// Rounded so that sums of it stay exact. Everything that moves along with the land then keeps its
/// distance to it.
fn exact(tiles: f32) -> f32 {
    (tiles * 1024.0).round() / 1024.0
}

/// Distance still to go when the train brakes evenly over the last seconds.
fn distance_left(left: f32) -> f32 {
    if left < BRAKING_SECONDS {
        TOP_SPEED * left * left / (2.0 * BRAKING_SECONDS)
    } else {
        TOP_SPEED * (left - BRAKING_SECONDS / 2.0)
    }
}

/// How fast the time to the next stop passes. The last bit always takes as long as it takes.
fn pace(run: &Run, left: f32) -> f32 {
    let share = ((left - ARRIVING) / 4.0).clamp(0.0, 1.0);
    1.0 + (run.pace() - 1.0) * share
}

/// Seconds that a whole ride takes at this pace.
pub fn ride_lasts(pace: f32) -> f32 {
    ARRIVING + (LEG_SECONDS - ARRIVING) / pace
}

/// Hours on the clock from one stop to the next. Nights go by faster than days.
pub fn hours_to(to: Stop, hour: f32) -> f32 {
    to.hours() * if daylight(hour) == 0.0 { 2.0 } else { 1.0 }
}

/// Seconds until the next stop, if the fire goes on like this.
pub fn arrives_in(run: &Run) -> Option<f32> {
    let Journey::Leg { left, .. } = run.journey else {
        return None;
    };
    let last_bit = left.min(ARRIVING);
    let before = left - last_bit;
    match run.pace() {
        _ if before == 0.0 => Some(last_bit),
        0.0 => None,
        pace => Some(last_bit + before / pace),
    }
}

pub fn travel(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut dread: ResMut<Dread>,
    mut effects: ResMut<Effects>,
    mut say: MessageWriter<Say>,
    mut banner: ResMut<Banner>,
    mut cues: MessageWriter<By>,
    players: Query<(&Player, &Pos), Without<AtStop>>,
    mut stop_parts: Query<(Entity, &mut Pos), With<AtStop>>,
) {
    let dt = time.delta_secs().min(0.05);
    // The first of two finds the middle of the tunnel for both.
    let mut people: Vec<(usize, Vec2)> = players.iter().map(|it| (it.0.who, it.1.tile)).collect();
    people.sort_by_key(|(who, _)| *who);
    let Some(&(_, first)) = people.first() else {
        return;
    };
    let before = motion.stop_offset;
    // Neither beside the other train nor in a tunnel without an end does the stop come closer.
    let is_held_up = run.rival.phase.is_some() || run.throat.is_some();
    match run.journey {
        Journey::Docked(_) => {
            motion.speed = 0.0;
            let slows = if run.trips < 2 {
                (WAITS_UNTIL - run.hour).clamp(0.0, 1.0)
            } else {
                1.0
            };
            run.hour += HOURS_PER_SECOND * slows * dt;
        }
        Journey::Leg { to, left } if left < ARRIVING => {
            let ahead = exact(distance_left(left));
            // The last stop may still be around.
            if motion.stop_offset > 0.0 && ground.stop.take().is_some() {
                for (entity, _) in &stop_parts {
                    commands.entity(entity).despawn();
                }
            }
            motion.speed = TOP_SPEED * ((left + dt / 2.0) / BRAKING_SECONDS).min(1.0);
            if ahead < STOP_APPEARS_AT && ground.stop.is_none() {
                motion.stop_offset = -ahead;
                ground.indoors = indoors(to);
                ground.ice = ice_of(to);
                let (blocked, cover) = spawn_stop(&mut commands, &art, &mut run, to, -ahead);
                (ground.outside_blocked, ground.cover) = (blocked, cover);
                ground.slim = slim(to);
                ground.stop = Some(to);
                ground.doors.clear();
                if to == Stop::Station {
                    station::set_up(&mut commands, &art, &mut run, &mut ground, -ahead);
                }
                motion.moved = exact(motion.speed * dt);
                motion.odometer += motion.moved;
                step_leg(&mut run, &mut motion, dt, &mut say, &mut banner);
                ground.is_door_open = run.is_docked();
                return;
            }
            motion.stop_offset = -ahead;
        }
        _ => {
            let wanted = TOP_SPEED
                * match run.journey {
                    Journey::Leg { left, .. } if run.rival.phase.is_none() => pace(&run, left),
                    _ => 1.0,
                };
            let pull = if motion.speed < COUPLINGS_TIGHT_AT {
                TAKING_UP_SLACK
            } else {
                PULLING_AWAY
            };
            motion.speed = if motion.speed < wanted {
                (motion.speed + pull * dt).min(wanted)
            } else {
                (motion.speed - 1.5 * dt).max(wanted)
            };
            motion.stop_offset += exact(motion.speed * dt);
            if motion.stop_offset > STOP_APPEARS_AT && ground.stop.is_some() {
                ground.stop = None;
                for (entity, _) in &stop_parts {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
    let moved = motion.stop_offset - before;
    motion.moved = if ground.stop.is_some() {
        moved
    } else {
        exact(motion.speed * dt)
    };
    motion.odometer += motion.moved;
    if moved != 0.0 {
        for (_, mut pos) in &mut stop_parts {
            pos.tile.y += moved;
        }
    }
    if let Some(before) = motion.tunnel {
        let now = before + motion.moved;
        motion.tunnel = Some(now);
        let middle = first.y + TUNNEL_LENGTH / 2.0;
        // The player walks too, so the middle can jump over the place where it was a step ago.
        if now >= middle && !motion.is_past_the_middle {
            motion.is_past_the_middle = true;
            pass_the_dark(&mut run, &mut dread, &mut say, &people);
        }
        if now > TUNNEL_GONE + TUNNEL_LENGTH {
            motion.tunnel = None;
        }
    }
    let was_dark = motion.darkness;
    motion.darkness = motion.darkness_at(first.y);
    if !is_held_up {
        let had_a_tunnel = motion.tunnel.is_some();
        step_leg(&mut run, &mut motion, dt, &mut say, &mut banner);
        if !had_a_tunnel && motion.tunnel.is_some() {
            cues.write(by(Cue::Whistle));
        }
    }
    ground.is_door_open = run.is_docked();
    if was_dark < 0.1 && motion.darkness >= 0.1 {
        effects.jolt(3.0);
    }
}

/// Whoever rests gets up to shovel when the fire lasts no longer than this. With more cars not even
/// a full stove lasts for a whole ride.
const RESTS_UNTIL: f32 = 8.0;
const FIRE_IS_LOW: &str = "The fire is low";
const BRIDGE_IS_THERE: &str = "Not until the bridge is behind you";

/// What speaks against resting now.
pub fn why_no_rest(run: &Run, motion: &Motion, player: &Player) -> Option<&'static str> {
    let lasts = run.fire_lasts();
    Some(match arrives_in(run) {
        _ if player.is_threatened => "Not while something is in here",
        _ if run.rival.is_heard() => "Not with that horn behind you",
        _ if run.me.is_wounded => "Burn the wound shut first",
        _ if run.is_draughty => "Shut the window first",
        _ if run.throat.is_some() => "Not in this tunnel",
        _ if run.drill == crate::pit::Drill::IceAhead => "Ice ahead",
        _ if motion.bridge.is_some_and(|it| it.keeps_awake()) => BRIDGE_IS_THERE,
        Some(left) if lasts >= left.min(RESTS_UNTIL) => return None,
        _ => FIRE_IS_LOW,
    })
}

/// Sitting down at the route table under way, and getting up again when the stop comes or something
/// happens.
pub fn rest(
    controls: Res<Controls>,
    menu: Res<Menu>,
    run: Res<Run>,
    motion: Res<Motion>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut players: Query<(&mut Player, &Target)>,
    faces: Query<(), With<Face>>,
    mut warmth: Local<f32>,
) {
    let is_colder = run.me.warmth < std::mem::replace(&mut *warmth, run.me.warmth);
    let is_under_way = matches!(run.journey, Journey::Leg { .. });
    for (mut player, target) in &mut players {
        let refused = why_no_rest(&run, &motion, &player).filter(|_| is_under_way);
        let is_disturbed = menu.is_open() || !faces.is_empty() || run.ending.is_some();
        if player.is_resting {
            let gets_up = controls.is_anything_new() || is_disturbed || is_colder;
            player.is_resting = is_under_way && refused.is_none() && !gets_up;
            if let Some(why @ (FIRE_IS_LOW | BRIDGE_IS_THERE)) = refused {
                say.write(Say::new(format!("{why}.")));
            }
            continue;
        }
        let sits_down = is_under_way
            && target.action == Some(Action::RouteTable)
            && controls.of(Button::Use).just
            && !is_disturbed;
        if !sits_down {
            continue;
        }
        if let Some(why) = refused {
            say.write(Say::new(format!("{why}.")));
            cues.write(by(Cue::MenuRefuse));
            continue;
        }
        player.is_resting = true;
        cues.write(by(Cue::Rests));
    }
}

/// A single whistle for the whole train, even if two people pull at once.
pub fn whistle(
    time: Res<Time>,
    mut run: ResMut<Run>,
    controls: Res<Controls>,
    menu: Res<Menu>,
    others: Res<Others>,
    mut cues: MessageWriter<By>,
    mut say: MessageWriter<Say>,
    mut strangers: Query<(&mut Stranger, &Pos)>,
) {
    if !run.is_docked() || run.ending.is_some() {
        run.whistle = 0.0;
        return;
    }
    run.whistle = (run.whistle - time.delta_secs()).max(0.0);
    if run.whistle > 0.0 {
        return;
    }
    // After hands the first seat's controls are here, then the others in seat order.
    let hands = std::iter::once((&*controls, &*menu))
        .chain(others.of(&run).map(|place| (&place.controls, &place.menu)));
    let caller = run.taken().zip(hands).find_map(|(who, (keys, page))| {
        let person = run.person(who)?;
        (keys.of(Button::Whistle).just
            && !page.is_open()
            && !person.is_out
            && person.fallen.is_none())
        .then_some(who)
    });
    let Some(who) = caller else { return };
    run.whistle = 8.0;
    cues.write(by(Cue::Whistle));
    say.write(Say::new(format!(
        "The {} whistles. All aboard!",
        run.name(who)
    )));
    for (mut other, at) in &mut strangers {
        let platform = nearest_door(at.tile.y) + Vec2::X;
        if !other.aboard && !other.is_a_visitor() && at.tile.distance(platform) < 8.0 {
            other.call_to(platform, run.whistle);
        }
    }
}

/// Time runs faster while everybody rests.
pub fn agree_to_rest(
    party: Res<Party>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    players: Query<&Player>,
    mut before: Local<usize>,
) {
    let resting = players.iter().filter(|player| player.is_resting);
    let resting: Vec<usize> = resting.map(|player| player.who).collect();
    let is_resting = !resting.is_empty() && resting.len() == players.iter().len();
    if run.is_resting != is_resting {
        run.is_resting = is_resting;
    }
    let count = resting.len();
    if run.resting != count {
        run.resting = count;
    }
    if count != std::mem::replace(&mut *before, count)
        && let Some(some) = run.who_rests()
    {
        let awake: Vec<usize> = run.taken().filter(|who| !resting.contains(who)).collect();
        say.write(Say::new(match (&resting[..], &awake[..]) {
            (_, [last]) if *last != party.me => {
                format!("Time runs faster once the {} rests too.", run.name(*last))
            }
            ([first], _) if *first != party.me => format!(
                "The {} rests. Sit down at the route table too.",
                run.name(*first)
            ),
            ([_], _) => "Time runs faster once all of you rest.".into(),
            _ if awake.contains(&party.me) => {
                format!("{some}. Sit down at the route table too.")
            }
            _ => format!("{some}."),
        }));
    }
}

/// Whatever is aboard unseen uses the middle of a tunnel.
fn pass_the_dark(
    run: &mut Run,
    dread: &mut Dread,
    say: &mut MessageWriter<Say>,
    people: &[(usize, Vec2)],
) {
    let was_wrong_fire = matches!(run.haunt(), Some(Haunt::Fire { .. }));
    run.pass_tunnel(|place| people.iter().any(|(_, at)| place.distance(*at) < 1.5));
    if !was_wrong_fire && matches!(run.haunt(), Some(Haunt::Fire { .. })) {
        say.write(Say::new("The stove hisses."));
    }
    dread.pass_tunnel(run);
}

fn step_leg(
    run: &mut Run,
    motion: &mut Motion,
    dt: f32,
    say: &mut MessageWriter<Say>,
    banner: &mut Banner,
) {
    let Journey::Leg { to, left } = run.journey else {
        return;
    };
    // The way counts, not the clock, so a train that stands does not arrive.
    let passes = if left < ARRIVING {
        dt
    } else {
        dt * motion.speed / TOP_SPEED
    };
    let after = left - passes;
    run.hour += hours_to(to, run.hour) * passes / LEG_SECONDS;
    let is_the_place = left > TUNNEL && after <= TUNNEL;
    if is_the_place && to == Stop::Station {
        motion.bridge = Some(Bridge::ahead(TUNNEL_FROM, motion.odometer));
    } else if is_the_place && !run.rival.is_hunting() {
        let is_the_first = run.tunnels == 0 && run.trips > 0;
        // Nothing shortens the last ride.
        let is_short = to != Stop::Station && motion.tunnel.is_none();
        if is_short && run.drill.ready(run.trips) {
            run.drill.meet_ice();
        } else if is_the_first || run.rng.f32() < TUNNELS {
            motion.meet_a_tunnel();
        }
    }
    if after > 0.0 {
        run.journey = Journey::Leg { to, left: after };
        return;
    }
    let eaten = run.feed_intruder();
    run.journey = Journey::Docked(to);
    run.deal_forks();
    if !run.tries.touring {
        banner.name_place(to.name(), to.about());
    }
    if let Some(land) = run.start.filter(|_| run.trips == 0) {
        let [_, finds, gun, _] = land.promises();
        say.write(Say::new(format!("{}. {finds} {gun}", land.name())));
    }
    if run.trips == SHOWS_FLARES_AT {
        say.write(Say::new("A flare burns out there."));
    }
    match eaten {
        Stolen { coal: 0, wood: 0 } => {}
        Stolen { coal: 0, wood } => {
            say.write(Say::new(format!("{wood} wood missing.")));
        }
        Stolen { coal, .. } => {
            say.write(Say::new(format!("{coal} coal missing.")));
        }
    }
}

/// The night has a sign ahead, and so has its end.
pub fn watch_the_sun(
    run: Res<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut before: Local<f32>,
) {
    let was = std::mem::replace(&mut *before, run.hour);
    let has_passed = |at: f32| {
        let days = |hour: f32| ((hour - at) / 24.0).floor();
        run.hour - was < 1.0 && days(run.hour) > days(was)
    };
    if has_passed(DUSK_AT) {
        cues.write(by(Cue::Whistle));
        say.write(Say::new("The sun goes down."));
    }
    if has_passed(NIGHT_AT) {
        say.write(Say::new("It is night."));
    }
    if has_passed(DAWN_AT) && run.trips > 0 {
        say.write(Say::new("The sun comes up."));
    }
}

/// Seconds from the end of a round to its last screen, long enough to see what happened.
pub const SEES_THE_END: f32 = 1.6;

pub fn finish(run: Res<Run>, mut left: Local<f32>, mut screen: ResMut<NextState<Screen>>) {
    if run.ending.is_none() {
        *left = SEES_THE_END;
        return;
    }
    *left -= steps::SECONDS;
    if *left <= 0.0 {
        screen.set(Screen::Over);
    }
}

/// How high the sun and the moon stand through one's own eyes, and what is left there of their way up.
const LOWEST: f32 = 0.2;
const STILL_RISES: f32 = 0.27;

pub fn set_mood(
    time: Res<Time>,
    (screen, outlook, eyes): (Res<State<Screen>>, Res<Outlook>, Res<Eyes>),
    volume: Res<Volume>,
    run: Res<Run>,
    motion: Res<Motion>,
    own: Res<Own>,
    ground: Res<Ground>,
    cursor: Res<Cursor>,
    camera: Option<Single<&Transform, With<WorldCamera>>>,
    mut effects: ResMut<Effects>,
    mut mood: ResMut<Mood>,
    mut focus: ResMut<Focus>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let at = outlook.0.unwrap_or(own.tile);
    let hour = if title { TITLE_HOUR } else { run.hour };
    let tunnel = motion.darkness_at(own.tile.y);
    // Some stops lie so deep that the day gets darker on the way in.
    let near = 1.0 - (motion.stop_offset.abs() / STOP_APPEARS_AT).min(1.0);
    let there = ground.stop.map_or(1.0, |stop| stop.daylight());
    let shade = 1.0.lerp(there, near * daylight(hour));
    let outside = (1.0 - tunnel * 0.9) * shade * (1.0 - mood.roofed * 0.94);
    mood.tunnel = tunnel;
    for (car, lamps) in mood.lamps.iter_mut().enumerate() {
        let wanted = if title || run.is_lit(car) { 1.0 } else { 0.0 };
        let now = *lamps;
        // They stutter when they catch, and go out like something that cools down.
        let stutters = wanted > now && now < 0.9 && (time.elapsed_secs() * 31.0).sin() < 0.1;
        let speed = if wanted > now { 5.0 } else { 3.0 };
        if !stutters {
            *lamps = now + (wanted - now) * (speed * dt).min(1.0);
        }
    }
    let mut flickers = 1.0;
    if effects.flicker > 0.0 {
        effects.flicker -= dt;
        let at = time.elapsed_secs();
        let is_dark = (at * 17.0).sin() + (at * 11.0).sin() > 0.1;
        for (car, lamps) in mood.lamps.iter_mut().enumerate() {
            if run.is_lit(car) {
                *lamps = if is_dark { 0.0 } else { 1.0 };
            }
        }
        // By day the lamps alone would not be missed, so the whole room goes dark with them.
        flickers = if is_dark { 0.3 } else { 1.25 };
    }
    mood.sky = Sky::at(hour).clouded(motion.storm).dimmed(outside);
    let latitude = match run.journey {
        Journey::Leg { to, .. } | Journey::Docked(to) => match to.land() {
            Land::Ice => 1.,
            Land::Institute => 0.87,
            Land::Woods => 0.62,
            Land::Waste => 0.44,
            Land::City | Land::Works => 0.,
        },
        Journey::Rolling => 0.,
    };
    mood.aurora = aurora(hour, motion.storm) * latitude * outside * (1. - tunnel);
    // Long shadows. Somebody on the ground sees them from the side, where they look shorter than from above.
    let (lowest, still_rises) = match *eyes {
        Eyes::Above => (0.24, 0.45),
        Eyes::Own => (LOWEST, STILL_RISES),
    };
    mood.sky.from.z = lowest + mood.sky.from.z * still_rises;
    mood.indoors = Vec3::new(0.07, 0.08, 0.12).lerp(Vec3::new(0.10, 0.13, 0.19), daylight(hour))
        * outside
        * flickers;
    mood.fade = (mood.fade - dt * 2.6).max(0.0);
    effects.jolt = (effects.jolt - dt * 16.0).max(0.0);
    effects.kick *= (-18.0 * dt).exp();
    // From above the whole picture jumps, and half of that is enough.
    let share = match *eyes {
        _ if !volume.shakes => 0.0,
        Eyes::Above => 0.5,
        Eyes::Own => 1.0,
    };
    (mood.shake, mood.push) = (effects.jolt.min(14.0) * share, effects.kick * share);
    let left = effects.blow.length() - BLOW_FADES * dt;
    effects.blow = effects.blow.clamp_length_max(left.max(0.0));
    mood.blow = effects.blow;

    let jump = focus.0.distance(at) > 14.0;
    let follow = if jump || outlook.is_changed() {
        1.0
    } else {
        1.0 - (-7.0 * dt).exp()
    };
    // A tunnel is seen before it swallows the train. Whoever has a window to shut needs a still picture.
    let mouth = motion.tunnel.filter(|_| !run.is_draughty);
    let near = mouth.map_or(0.0, |mouth| {
        let from = mouth - at.y;
        ((from + 48.0) / 10.0)
            .min((4.0 - from) / 10.0)
            .clamp(0.0, 1.0)
    });
    // In a doorway one looks through it. The next car lies behind the edge of the picture otherwise.
    let doorway = (at.y / CAR_PITCH).round().clamp(1.0, (CARS - 1) as f32) * CAR_PITCH - 0.3;
    let is_aboard = own.player.aboard && outlook.0.is_none();
    let peeks = 1.0 - (at.y - doorway).abs() / PEEKS_WITHIN;
    let ahead = if is_aboard {
        peeks.max(0.0) * PEEKS
    } else {
        0.0
    };
    // Outside one shoots farther than the picture reaches, so it leans to where one points.
    let is_outside = !own.player.aboard && outlook.0.is_none();
    let leans = camera
        .zip(cursor.place())
        .filter(|_| is_outside)
        .map_or(Vec2::ZERO, |(camera, place)| {
            lean(place - camera.translation.truncate())
        });
    let lift = match run.journey {
        // The scenic ride looks over the far wall, centring the view on
        // the border crossing. Ease back into the car before the platform.
        Journey::Leg { left, .. } if is_aboard && run.tries.touring => {
            crate::iso::unproject(Vec2::new(-62., 53.), 0.)
                * ((left - ARRIVING) / 1.5).clamp(0., 1.)
        }
        Journey::Docked(Stop::Station) if is_outside => station::look_up(&run, at),
        Journey::Docked(stop) if is_outside && crate::stops::boss_kind(stop).is_some() => {
            crate::stops::arenas::look_up(&run, at)
        }
        Journey::Docked(stop) if is_outside => {
            crate::stops::districts::look_up(stop, at)
                + crate::stops::fronts::look_up(stop, at, run.tries.touring)
        }
        _ => Vec2::ZERO,
    };
    let looks_at = at + leans + lift + Vec2::Y * (ahead - LOOKS_AHEAD * near);
    focus.0 = focus.0.lerp(looks_at, follow);
}

pub fn reset(
    mut commands: Commands,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut ride: ResMut<Ride>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut dread: ResMut<Dread>,
    (mut feeding, mut done): (ResMut<Feeding>, ResMut<Done>),
    (mut menu, mut others): (ResMut<Menu>, ResMut<Others>),
    mut outlook: ResMut<Outlook>,
    mut message: ResMut<Message>,
    parts: Query<Entity, With<OnRival>>,
) {
    for entity in &parts {
        commands.entity(entity).try_despawn();
    }
    outlook.0 = Some(TITLE_VIEW);
    message.clear();
    menu.open(MenuKind::Title);
    for place in others.all() {
        place.forget();
        place.menu.open(MenuKind::Title);
    }
    *ride = Ride::default();
    *effects = Effects::default();
    *banner = Banner::default();
    *dread = Dread::default();
    *feeding = Feeding::default();
    done.0.clear();
    *motion = Motion {
        speed: TOP_SPEED,
        stop_offset: STOP_APPEARS_AT + 1.0,
        ..default()
    };
    *ground = Ground::default();
}
