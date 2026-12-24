//! Getting from stop to stop: how fast the fire drives the train, tunnels, and the light outside.

use bevy::prelude::*;

use crate::{
    art::Art,
    dread::Dread,
    effects::{Banner, Effects, Say},
    feed::Feeding,
    ground::Ground,
    haunt::{Haunt, Stolen},
    hud::Message,
    iso::Pos,
    menu::Menu,
    own::Own,
    player::Player,
    ride::Ride,
    rival::OnRival,
    run::{Journey, LEG_SECONDS, Run, Screen},
    sky::{Sky, daylight},
    sound::{By, Cue, by},
    stops::{AtStop, indoors, spawn_stop},
    view::{Focus, Mood, Outlook, TITLE_VIEW},
};

/// Exactly one column of the light pass in each step, so the land glides evenly. A white fire drives
/// twice as fast.
pub const TOP_SPEED: f32 = 7.5;
/// Tiles per second gained each second, first while the couplings run tight and then with all cars.
const TAKING_UP_SLACK: f32 = 0.3;
const PULLING_AWAY: f32 = 1.6;
const COUPLINGS_TIGHT_AT: f32 = 0.25;
const BRAKING_SECONDS: f32 = 6.0;
const ARRIVING: f32 = BRAKING_SECONDS + 4.0;
const STOP_APPEARS_AT: f32 = 46.0;
pub const TUNNEL_SECONDS: f32 = 3.4;
/// Seconds before arrival at which the middle of the tunnel is reached.
pub const TUNNEL: f32 = LEG_SECONDS * 0.6;
/// Late dusk, when the lamps already count and the ruins still throw long shadows.
const TITLE_HOUR: f32 = 16.5;
/// Hours on the clock for each second at a stop.
const HOURS_PER_SECOND: f32 = 0.025;

#[derive(Resource, Default)]
pub struct Motion {
    /// Tiles per second.
    pub speed: f32,
    /// Tiles in this step.
    pub moved: f32,
    pub odometer: f32,
    /// How far the stop is from where it will be when the train stands. Negative while ahead.
    stop_offset: f32,
    /// The weather that the other train brings with it, 0 to 1.
    pub storm: f32,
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

pub fn burn_down(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut cues: MessageWriter<By>,
    mut say: MessageWriter<Say>,
) {
    let before = run.heat;
    run.cool_down(time.delta_secs().min(0.05));
    if before > 0.0 && run.heat == 0.0 {
        cues.write(by(Cue::FireOut));
        say.write(Say::new(
            "The fire is out. It gets cold, and the train crawls.",
        ));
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
    mut say: MessageWriter<Say>,
    mut banner: ResMut<Banner>,
    player: Single<&Pos, (With<Player>, Without<AtStop>)>,
    mut stop_parts: Query<(Entity, &mut Pos), With<AtStop>>,
) {
    let dt = time.delta_secs().min(0.05);
    let before = motion.stop_offset;
    let is_held_up = run.rival.phase.is_some();
    match run.journey {
        Journey::Docked(_) => {
            motion.speed = 0.0;
            run.hour += HOURS_PER_SECOND * dt;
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
                let (blocked, cover) = spawn_stop(&mut commands, &art, &mut run, to, -ahead);
                (ground.outside_blocked, ground.cover) = (blocked, cover);
                ground.stop = Some(to);
                motion.moved = exact(motion.speed * dt);
                motion.odometer += motion.moved;
                step_leg(&mut run, dt, &mut dread, &mut say, &mut banner, player.tile);
                return;
            }
            motion.stop_offset = -ahead;
        }
        _ => {
            let wanted = TOP_SPEED
                * match run.journey {
                    Journey::Leg { left, .. } if !is_held_up => pace(&run, left),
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
    if !is_held_up {
        step_leg(&mut run, dt, &mut dread, &mut say, &mut banner, player.tile);
    }
}

fn step_leg(
    run: &mut Run,
    dt: f32,
    dread: &mut Dread,
    say: &mut MessageWriter<Say>,
    banner: &mut Banner,
    at: Vec2,
) {
    let Journey::Leg { to, left } = run.journey else {
        return;
    };
    let after = left - dt * pace(run, left);
    run.hour += to.hours() * (left - after) / LEG_SECONDS;
    if left > TUNNEL && after <= TUNNEL {
        let was_wrong_fire = matches!(run.haunt(), Some(Haunt::Fire { .. }));
        run.pass_tunnel(|place| place.distance(at) < 1.5);
        if !was_wrong_fire && matches!(run.haunt(), Some(Haunt::Fire { .. })) {
            say.write(Say::new("The stove hisses."));
        }
        dread.pass_tunnel(run);
    }
    if after > 0.0 {
        run.journey = Journey::Leg { to, left: after };
        return;
    }
    let eaten = run.feed_intruder();
    run.journey = Journey::Docked(to);
    run.rival.gap = run.rival.gap.max(16.0);
    run.deal_forks();
    banner.show(to.name(), to.about());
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

pub fn finish(
    run: Res<Run>,
    mut left: Local<f32>,
    time: Res<Time<Real>>,
    mut screen: ResMut<NextState<Screen>>,
) {
    if run.ending.is_none() {
        *left = 1.6;
        return;
    }
    // Long enough to see what happened.
    *left -= time.delta_secs();
    if *left <= 0.0 {
        screen.set(Screen::Over);
    }
}

/// How far into a tunnel the train is, 0 to 1.
pub fn tunnel_darkness(journey: Journey) -> f32 {
    let Journey::Leg { left, .. } = journey else {
        return 0.0;
    };
    ((TUNNEL_SECONDS / 2.0 - (left - TUNNEL).abs()) * 3.0).clamp(0.0, 1.0)
}

pub fn set_mood(
    time: Res<Time>,
    (screen, outlook): (Res<State<Screen>>, Res<Outlook>),
    run: Res<Run>,
    motion: Res<Motion>,
    own: Res<Own>,
    mut effects: ResMut<Effects>,
    mut mood: ResMut<Mood>,
    mut focus: ResMut<Focus>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let at = outlook.0.unwrap_or(own.tile);
    let hour = if title { TITLE_HOUR } else { run.hour };
    let tunnel = tunnel_darkness(run.journey);
    let outside = 1.0 - tunnel * 0.98;
    effects.dark = (effects.dark - dt).max(0.0);
    let flickers = effects.dark > 0.0 && (time.elapsed_secs() * 21.0).sin() > -0.7;
    mood.tunnel = if flickers { 1.0 } else { tunnel };
    mood.sky = Sky::at(hour).clouded(motion.storm).dimmed(outside);
    let lamps_out = if flickers { 0.35 } else { 1.0 };
    mood.indoors = Vec3::new(0.07, 0.08, 0.12).lerp(Vec3::new(0.10, 0.13, 0.19), daylight(hour))
        * outside
        * lamps_out;
    mood.fade = (mood.fade - dt * 2.6).max(0.0);
    effects.jolt = (effects.jolt - dt * 16.0).max(0.0);
    effects.kick *= (-18.0 * dt).exp();
    mood.shake = effects.jolt.min(14.0);
    mood.push = effects.kick;

    let jump = focus.0.distance(at) > 14.0;
    let follow = if jump || outlook.is_changed() {
        1.0
    } else {
        1.0 - (-7.0 * dt).exp()
    };
    focus.0 = focus.0.lerp(at, follow);
}

pub fn reset(
    mut commands: Commands,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut ride: ResMut<Ride>,
    mut effects: ResMut<Effects>,
    mut banner: ResMut<Banner>,
    mut dread: ResMut<Dread>,
    mut feeding: ResMut<Feeding>,
    mut menu: ResMut<Menu>,
    mut outlook: ResMut<Outlook>,
    mut message: ResMut<Message>,
    parts: Query<Entity, With<OnRival>>,
) {
    for entity in &parts {
        commands.entity(entity).try_despawn();
    }
    outlook.0 = Some(TITLE_VIEW);
    message.clear();
    *menu = Menu::default();
    *ride = Ride::default();
    *effects = Effects::default();
    *banner = Banner::default();
    *dread = Dread::default();
    *feeding = Feeding::default();
    *motion = Motion {
        speed: TOP_SPEED,
        stop_offset: STOP_APPEARS_AT + 1.0,
        ..default()
    };
    *ground = Ground::default();
}
