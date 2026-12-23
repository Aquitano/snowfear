//! Getting from stop to stop, tunnels, sleep and the cold.

use bevy::prelude::*;

use crate::{
    art::Art,
    effects::{Effects, Say},
    ground::Ground,
    interact::{Menu, Target},
    iso::Pos,
    player::{BurningFlare, Player},
    run::{CROSSING_SECONDS, Destination, Ending, Journey, LEG_SECONDS, Run, Screen},
    stops::{AtStop, spawn_stop},
    strangers::Stranger,
    train::{BELONGINGS, DOOR_Y, TRAIN_WIDTH},
    view::{Focus, Mood},
};

const TOP_SPEED: f32 = 7.0;
const BRAKING_SECONDS: f32 = 6.0;
const STOP_APPEARS_AT: f32 = 46.0;
const TUNNEL_SECONDS: f32 = 3.4;
/// Seconds before arrival at which the middle of a tunnel is reached.
const TUNNELS: [f32; 1] = [LEG_SECONDS * 0.6];
const CROSSING_TUNNELS: [f32; 2] = [CROSSING_SECONDS * 0.8, CROSSING_SECONDS * 0.4];
const WAKE_AT: f32 = 12.0;

const STORM_AFTER: f32 = 100.0;
const COLD_PER_SECOND: f32 = 0.85;
const STORM_COLD: f32 = 1.8;
const WARM_UP_PER_SECOND: f32 = 14.0;

#[derive(Resource, Default)]
pub struct Motion {
    /// Tiles per second.
    pub speed: f32,
    pub odometer: f32,
    /// How far the stop is from where it will be when the train stands. Negative while ahead.
    stop_offset: f32,
    outside_for: f32,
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

const BLACKOUT_SECONDS: f32 = 3.0;

impl Blackout {
    pub fn start(&mut self, wake: Wake) {
        self.running = Some((0.0, wake));
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    fn darkness(&self) -> f32 {
        self.running.map_or(0.0, |(at, _)| {
            (at.min(BLACKOUT_SECONDS - at) * 1.4).clamp(0.0, 1.0)
        })
    }
}

fn tunnels(to: Destination) -> &'static [f32] {
    match to {
        Destination::Stop(_) => &TUNNELS,
        Destination::Gap => &CROSSING_TUNNELS,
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
        Journey::Docked(_) => motion.speed = 0.0,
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
            motion.speed = TOP_SPEED * (left / BRAKING_SECONDS).min(1.0);
            if ahead < STOP_APPEARS_AT && ground.stop.is_none() {
                motion.stop_offset = -ahead;
                ground.outside_blocked = spawn_stop(&mut commands, &art, &mut run, stop, -ahead);
                ground.stop = Some(stop);
                motion.odometer += motion.speed * dt;
                step_leg(&mut run, left, dt, &mut say, &player);
                return;
            }
            motion.stop_offset = -ahead;
        }
        _ => {
            motion.speed = (motion.speed + 1.6 * dt).min(TOP_SPEED);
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
                    run.journey = Journey::Leg {
                        to,
                        left: left.min(WAKE_AT),
                    };
                }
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

pub fn feel_the_cold(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut blackout: ResMut<Blackout>,
    mut say: MessageWriter<Say>,
    player: Single<(&Player, &Pos)>,
    flares: Query<&Pos, With<BurningFlare>>,
    strangers: Query<&Stranger>,
) {
    let dt = time.delta_secs().min(0.05);
    let (player, pos) = *player;
    if blackout.is_running() {
        return;
    }
    if player.aboard {
        motion.outside_for = 0.0;
        if run.warmth <= 0.0 {
            run.ending = Some(Ending::Taken);
        } else if !strangers.iter().any(|stranger| stranger.aboard) {
            run.warmth = (run.warmth + WARM_UP_PER_SECOND * dt).min(run.max_warmth());
        }
        return;
    }
    let before = motion.outside_for;
    motion.outside_for += dt;
    if before < STORM_AFTER && motion.outside_for >= STORM_AFTER {
        say.write(Say::new("The storm is here. Get back."));
    }
    let storm = if motion.outside_for > STORM_AFTER {
        STORM_COLD
    } else {
        1.0
    };
    let coat = if run.lined_coat { 0.65 } else { 1.0 };
    let by_a_flare = flares
        .iter()
        .any(|flare| flare.tile.distance(pos.tile) < 2.5);
    run.warmth += if by_a_flare {
        3.0
    } else {
        -COLD_PER_SECOND * storm * coat
    } * dt;
    run.warmth = run.warmth.min(run.max_warmth());
    if run.warmth <= 0.0 {
        run.warmth = 1.0;
        blackout.start(Wake::FoundInTheSnow);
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
    screen: Res<State<Screen>>,
    run: Res<Run>,
    motion: Res<Motion>,
    blackout: Res<Blackout>,
    mut effects: ResMut<Effects>,
    player: Query<(&Player, &Pos)>,
    mut mood: ResMut<Mood>,
    mut focus: ResMut<Focus>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let (aboard, at) = match player.single() {
        Ok((player, pos)) if !title => (player.aboard, pos.tile),
        _ => (false, Vec2::new(6.0, -8.5)),
    };
    let storm = ((motion.outside_for - STORM_AFTER) / 8.0).clamp(0.0, 1.0);
    let dusk = Vec3::new(0.21, 0.30, 0.42);
    let ambient = if aboard {
        Vec3::new(0.13, 0.18, 0.28)
    } else {
        dusk.lerp(Vec3::new(0.12, 0.17, 0.25), storm)
    };
    let tunnel = tunnel_darkness(run.journey);
    mood.tunnel = tunnel;
    mood.ambient = ambient * (1.0 - tunnel * 0.97);
    mood.cold = if title {
        0.0
    } else {
        ((70.0 - run.warmth) / 70.0).clamp(0.0, 1.0)
    };
    let settled = (mood.fade - dt * 1.2).max(0.0);
    mood.fade = blackout
        .darkness()
        .max(if blackout.is_running() { 0.0 } else { settled });
    effects.jolt = (effects.jolt - dt * 9.0).max(0.0);
    mood.shake = effects.jolt;

    let jump = focus.0.distance(at) > 14.0;
    let follow = if jump || title {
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
) {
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
