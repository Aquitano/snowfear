//! Getting from stop to stop, tunnels, sleep and the cold.

use bevy::prelude::*;

use crate::{
    art::Art,
    cold::STORM_AFTER,
    effects::{Effects, Say},
    ground::Ground,
    hud::Message,
    interact::Target,
    iso::Pos,
    menu::Menu,
    player::Player,
    run::{CROSSING_SECONDS, Destination, Ending, Journey, LEG_SECONDS, Run, Screen},
    sky::{Sky, daylight},
    stops::{AtStop, indoors, spawn_stop},
    train::{BELONGINGS, DOOR_Y, TRAIN_WIDTH},
    view::{Focus, Mood, Outlook, TITLE_VIEW},
};

pub const TOP_SPEED: f32 = 7.0;
/// Tiles per second gained each second, first while the couplings run tight and then with all cars.
const TAKING_UP_SLACK: f32 = 0.3;
const PULLING_AWAY: f32 = 1.1;
const COUPLINGS_TIGHT_AT: f32 = 0.25;
const BRAKING_SECONDS: f32 = 6.0;
const STOP_APPEARS_AT: f32 = 46.0;
pub const TUNNEL_SECONDS: f32 = 3.4;
/// Seconds before arrival at which the middle of a tunnel is reached.
const TUNNELS: [f32; 1] = [LEG_SECONDS * 0.6];
const CROSSING_TUNNELS: [f32; 2] = [CROSSING_SECONDS * 0.8, CROSSING_SECONDS * 0.4];
/// Late dusk, when the lamps already count and the ruins still throw long shadows.
const TITLE_HOUR: f32 = 16.5;
const WAKE_AT: f32 = 12.0;
/// Hours on the clock for each second at a stop.
const HOURS_PER_SECOND: f32 = 0.03;

#[derive(Resource, Default)]
pub struct Motion {
    /// Tiles per second.
    pub speed: f32,
    pub odometer: f32,
    /// How far the stop is from where it will be when the train stands. Negative while ahead.
    stop_offset: f32,
    /// Seconds since the player stepped out.
    pub outside_for: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    Rested,
    FoundInTheSnow,
}

/// Fades to black, changes something, and fades back.
#[derive(Resource, Default)]
pub struct Blackout {
    running: Option<(f32, Wake)>,
}

const BLACKOUT_SECONDS: f32 = 1.6;

impl Blackout {
    pub fn start(&mut self, wake: Wake) {
        self.running = Some((0.0, wake));
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    fn darkness(&self) -> f32 {
        self.running.map_or(0.0, |(at, _)| {
            (at.min(BLACKOUT_SECONDS - at) * 2.2).clamp(0.0, 1.0)
        })
    }
}

pub fn tunnels(to: Destination) -> &'static [f32] {
    match to {
        Destination::Stop(_) => &TUNNELS,
        Destination::Gap => &CROSSING_TUNNELS,
    }
}

pub fn leg_seconds(to: Destination) -> f32 {
    match to {
        Destination::Stop(_) => LEG_SECONDS,
        Destination::Gap => CROSSING_SECONDS,
    }
}

/// Distance still to go when the train brakes evenly over the last seconds.
fn distance_left(left: f32) -> f32 {
    if left < BRAKING_SECONDS {
        TOP_SPEED * left * left / (2.0 * BRAKING_SECONDS)
    } else {
        TOP_SPEED * (left - BRAKING_SECONDS / 2.0)
    }
}

pub fn near_player(at: Vec2) -> impl Fn(usize, usize) -> bool {
    move |belonging, spot| BELONGINGS[belonging].spots[spot].tile.distance(at) < 1.5
}

pub fn travel(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut say: MessageWriter<Say>,
    player: Query<&Pos, (With<Player>, Without<AtStop>)>,
    mut stop_parts: Query<(Entity, &mut Pos), With<AtStop>>,
) {
    let dt = time.delta_secs().min(0.05);
    let before = motion.stop_offset;
    match run.journey {
        Journey::Docked(_) => {
            motion.speed = 0.0;
            run.hour += HOURS_PER_SECOND * dt;
        }
        Journey::Leg {
            to: Destination::Stop(stop),
            left,
        } if left < BRAKING_SECONDS + 4.0 => {
            let ahead = distance_left(left);
            // After a nap right behind the last stop, that one may still be around.
            if motion.stop_offset > 0.0 && ground.stop.take().is_some() {
                for (entity, _) in &stop_parts {
                    commands.entity(entity).despawn();
                }
            }
            motion.speed = TOP_SPEED * ((left + dt / 2.0) / BRAKING_SECONDS).min(1.0);
            if ahead < STOP_APPEARS_AT && ground.stop.is_none() {
                motion.stop_offset = -ahead;
                ground.indoors = indoors(stop);
                ground.outside_blocked = spawn_stop(&mut commands, &art, &mut run, stop, -ahead);
                ground.stop = Some(stop);
                motion.odometer += motion.speed * dt;
                step_leg(&mut run, left, dt, &mut say, &player);
                return;
            }
            motion.stop_offset = -ahead;
        }
        _ => {
            let pull = if motion.speed < COUPLINGS_TIGHT_AT {
                TAKING_UP_SLACK
            } else {
                PULLING_AWAY
            };
            motion.speed = (motion.speed + pull * dt).min(TOP_SPEED);
            motion.stop_offset += motion.speed * dt;
            if motion.stop_offset > STOP_APPEARS_AT && ground.stop.is_some() {
                ground.stop = None;
                for (entity, _) in &stop_parts {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
    motion.odometer += motion.speed * dt;
    let moved = motion.stop_offset - before;
    if moved != 0.0 {
        for (_, mut pos) in &mut stop_parts {
            pos.tile.y += moved;
        }
    }
    if let Journey::Leg { left, .. } = run.journey {
        step_leg(&mut run, left, dt, &mut say, &player);
    }
}

fn step_leg(
    run: &mut Run,
    left: f32,
    dt: f32,
    say: &mut MessageWriter<Say>,
    player: &Query<&Pos, (With<Player>, Without<AtStop>)>,
) {
    let Journey::Leg { to, .. } = run.journey else {
        return;
    };
    let after = left - dt;
    run.hour += Run::travel_hours(to) * dt / leg_seconds(to);
    for &tunnel in tunnels(to) {
        if left > tunnel && after <= tunnel {
            let at = player.single().map_or(Vec2::ZERO, |pos| pos.tile);
            run.pass_tunnel(near_player(at));
        }
    }
    if after > 0.0 {
        run.journey = Journey::Leg { to, left: after };
        return;
    }
    match to {
        Destination::Stop(stop) => {
            let eaten = run.feed_intruder();
            run.journey = Journey::Docked(stop);
            say.write(Say::new(match eaten {
                0 => format!("{}. The train stands.", stop.name()),
                _ => format!(
                    "{}. The tender is {eaten} coal lighter than you left it.",
                    stop.name()
                ),
            }));
        }
        Destination::Gap => {
            run.ending = Some(if run.intruder.is_none() {
                Ending::CrossedAlone
            } else {
                Ending::CrossedTogether
            });
        }
    }
}

pub fn run_blackout(
    time: Res<Time>,
    mut blackout: ResMut<Blackout>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    player: Single<(&mut Player, &mut Pos)>,
) {
    let Some((at, wake)) = &mut blackout.running else {
        return;
    };
    let half = BLACKOUT_SECONDS / 2.0;
    let before = *at;
    *at += time.delta_secs().min(0.05);
    let (now, wake) = (*at, *wake);
    if before < half && now >= half {
        let (mut player, mut pos) = player.into_inner();
        match wake {
            Wake::Rested => {
                if let Journey::Leg { to, left } = run.journey {
                    for _ in tunnels(to)
                        .iter()
                        .filter(|tunnel| (WAKE_AT..left).contains(*tunnel))
                    {
                        run.pass_tunnel(near_player(pos.tile));
                    }
                    let slept = left - left.min(WAKE_AT);
                    run.hour += Run::travel_hours(to) * slept / leg_seconds(to);
                    run.journey = Journey::Leg {
                        to,
                        left: left - slept,
                    };
                }
                run.frostbite = 0.0;
                run.warmth = run.max_warmth();
                say.write(Say::new(
                    "You sleep. The wheels change their note and you are awake again.",
                ));
            }
            Wake::FoundInTheSnow => {
                run.bag.clear();
                run.finish_trip(true);
                run.warmth = 45.0;
                player.aboard = true;
                player.facing = Vec2::X;
                pos.tile = Vec2::new(TRAIN_WIDTH - 0.8, DOOR_Y);
                say.write(Say::new(
                    "You wake on the floor by the door. Your bag is gone. You do not remember climbing in.",
                ));
            }
        }
    }
    if now >= BLACKOUT_SECONDS {
        blackout.running = None;
    }
}

pub fn finish(run: Res<Run>, blackout: Res<Blackout>, mut screen: ResMut<NextState<Screen>>) {
    if run.ending.is_some() && !blackout.is_running() {
        screen.set(Screen::Over);
    }
}

/// How far into a tunnel the train is, 0 to 1.
fn tunnel_darkness(journey: Journey) -> f32 {
    let Journey::Leg { to, left } = journey else {
        return 0.0;
    };
    let nearest = tunnels(to)
        .iter()
        .map(|tunnel| (left - tunnel).abs())
        .fold(f32::INFINITY, f32::min);
    ((TUNNEL_SECONDS / 2.0 - nearest) * 3.0).clamp(0.0, 1.0)
}

pub fn set_mood(
    time: Res<Time>,
    (screen, outlook): (Res<State<Screen>>, Res<Outlook>),
    run: Res<Run>,
    motion: Res<Motion>,
    blackout: Res<Blackout>,
    mut effects: ResMut<Effects>,
    player: Query<&Pos, With<Player>>,
    mut mood: ResMut<Mood>,
    mut focus: ResMut<Focus>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let at = match (outlook.0, player.single()) {
        (None, Ok(pos)) => pos.tile,
        (outlook, _) => outlook.unwrap_or(TITLE_VIEW),
    };
    let storm = ((motion.outside_for - STORM_AFTER) / 8.0).clamp(0.0, 1.0);
    let hour = if title { TITLE_HOUR } else { run.hour };
    let tunnel = tunnel_darkness(run.journey);
    let outside = 1.0 - tunnel * 0.98;
    mood.tunnel = tunnel;
    mood.sky = Sky::at(hour).clouded(storm).dimmed(outside);
    mood.indoors =
        Vec3::new(0.07, 0.08, 0.12).lerp(Vec3::new(0.10, 0.13, 0.19), daylight(hour)) * outside;
    let settled = (mood.fade - dt * 2.6).max(0.0);
    mood.fade = blackout
        .darkness()
        .max(if blackout.is_running() { 0.0 } else { settled });
    effects.jolt = (effects.jolt - dt * 9.0).max(0.0);
    mood.shake = effects.jolt;

    let jump = focus.0.distance(at) > 14.0;
    let follow = if jump || outlook.is_changed() {
        1.0
    } else {
        1.0 - (-7.0 * dt).exp()
    };
    focus.0 = focus.0.lerp(at, follow);
}

pub fn reset(
    mut motion: ResMut<Motion>,
    mut blackout: ResMut<Blackout>,
    mut ground: ResMut<Ground>,
    mut menu: ResMut<Menu>,
    mut target: ResMut<Target>,
    mut outlook: ResMut<Outlook>,
    mut message: ResMut<Message>,
) {
    outlook.0 = Some(TITLE_VIEW);
    message.clear();
    *menu = Menu::default();
    *target = Target::default();
    *motion = Motion {
        speed: TOP_SPEED,
        stop_offset: STOP_APPEARS_AT + 1.0,
        ..default()
    };
    *blackout = Blackout::default();
    *ground = Ground::default();
}
