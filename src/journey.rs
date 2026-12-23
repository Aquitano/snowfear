//! Getting from stop to stop, tunnels, sleep and the cold.

use bevy::prelude::*;

use crate::{
    art::Art,
    cold::{Exposure, STORM_AFTER},
    effects::{Effects, Say},
    ground::Ground,
    interact::Action,
    iso::{Pos, project, unproject},
    menu::Menu,
    player::{Player, Stance, stand_up},
    run::{
        CROSSING_SECONDS, Destination, Ending, Intruder, Journey, LEG_SECONDS, NAMES, Run, Screen,
    },
    sky::daylight,
    stops::{AtStop, Stop, bounds, indoors, spawn_stop},
    strangers::{Stranger, new_stranger, spawn_stranger},
    train::{BELONGINGS, DOOR_Y, TRAIN_WIDTH},
    view::{Mood, Views, frame_two},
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
const WAKE_AT: f32 = 12.0;
/// Hours on the clock for each second at a stop.
const HOURS_PER_SECOND: f32 = 0.03;
/// While somebody is out in the storm and there are two of them, another stranger comes every so many seconds.
const STORM_STRANGER_EVERY: f32 = 22.0;
const STORM_STRANGERS: usize = 6;

#[derive(Resource, Default)]
pub struct Motion {
    /// Tiles per second.
    pub speed: f32,
    pub odometer: f32,
    /// How far the stop is from where it will be when the train stands. Negative while ahead.
    stop_offset: f32,
    /// Seconds since the first player got out. Going back in does not stop the storm.
    pub outside_for: f32,
    /// Something was close behind when a player got back in.
    pub followed: bool,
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

fn near_any(places: Vec<Vec2>) -> impl Fn(usize, usize) -> bool {
    move |belonging, spot| {
        let spot = BELONGINGS[belonging].spots[spot].tile;
        places.iter().any(|at| spot.distance(*at) < 1.5)
    }
}

pub fn travel(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut ground: ResMut<Ground>,
    mut say: MessageWriter<Say>,
    players: Query<&Pos, (With<Player>, Without<AtStop>)>,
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
                step_leg(&mut run, left, dt, &mut say, &players);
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
        step_leg(&mut run, left, dt, &mut say, &players);
    }
}

fn step_leg(
    run: &mut Run,
    left: f32,
    dt: f32,
    say: &mut MessageWriter<Say>,
    players: &Query<&Pos, (With<Player>, Without<AtStop>)>,
) {
    let Journey::Leg { to, .. } = run.journey else {
        return;
    };
    let after = left - dt;
    run.hour += Run::travel_hours(to) * dt / leg_seconds(to);
    for &tunnel in tunnels(to) {
        if left > tunnel && after <= tunnel {
            let was_loose = matches!(run.intruder, Some(Intruder::Loose { .. }));
            run.pass_tunnel(near_any(players.iter().map(|pos| pos.tile).collect()));
            let in_a_coat = matches!(
                run.intruder,
                Some(Intruder::Loose {
                    in_a_coat: true,
                    ..
                })
            );
            if in_a_coat && !was_loose {
                say.write(Say::new("The lights come back. Count yourselves."));
            }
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

/// The train leaves once everybody who can still be waited for is back aboard.
pub fn set_off(
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut motion: ResMut<Motion>,
    mut say: MessageWriter<Say>,
    blackout: Res<Blackout>,
    mut players: Query<(Entity, &mut Player, &mut Pos)>,
) {
    let docked = matches!(run.journey, Journey::Docked(_));
    let somebody_waits = players
        .iter()
        .any(|(_, player, _)| !player.aboard && player.stance != Stance::Lost);
    let somebody_is_in = players.iter().any(|(_, player, _)| player.aboard);
    let ready = docked && motion.outside_for > 0.0 && somebody_is_in && !somebody_waits;
    if !ready || blackout.is_running() {
        return;
    }
    for (entity, mut player, mut pos) in &mut players {
        if player.aboard {
            continue;
        }
        motion.followed = true;
        player.stance = Stance::Down { left: 0.0 };
        commands.entity(entity).insert(Action::HelpUp);
        let by_the_door = Vec2::new(TRAIN_WIDTH - 0.8, DOOR_Y);
        player.climb_in(&mut pos, by_the_door, Vec2::NEG_X);
        let name = NAMES[player.who];
        say.write(Say::new(format!(
            "The train moves. {name} is lying by the door. Nobody carried {name} in."
        )));
    }
    run.finish_trip(motion.followed);
}

pub fn run_blackout(
    mut commands: Commands,
    time: Res<Time>,
    mut blackout: ResMut<Blackout>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut players: Query<(Entity, &mut Player, &mut Pos)>,
) {
    let Some((at, wake)) = &mut blackout.running else {
        return;
    };
    let half = BLACKOUT_SECONDS / 2.0;
    let before = *at;
    *at += time.delta_secs().min(0.05);
    let (now, wake) = (*at, *wake);
    if before < half && now >= half {
        match wake {
            Wake::Rested => {
                if let Journey::Leg { to, left } = run.journey {
                    let places: Vec<Vec2> = players.iter().map(|(.., pos)| pos.tile).collect();
                    for _ in tunnels(to)
                        .iter()
                        .filter(|tunnel| (WAKE_AT..left).contains(*tunnel))
                    {
                        run.pass_tunnel(near_any(places.clone()));
                    }
                    let slept = left - left.min(WAKE_AT);
                    run.hour += Run::travel_hours(to) * slept / leg_seconds(to);
                    run.journey = Journey::Leg {
                        to,
                        left: left - slept,
                    };
                }
                for (_, mut player, _) in &mut players {
                    player.resting = false;
                    run.crew[player.who].frostbite = 0.0;
                    run.warm(player.who, f32::INFINITY);
                }
                say.write(Say::new(
                    "You sleep. The wheels change their note and you are awake again.",
                ));
            }
            Wake::FoundInTheSnow => {
                run.finish_trip(true);
                for (entity, mut player, mut pos) in &mut players {
                    let person = &mut run.crew[player.who];
                    person.bag.clear();
                    person.warmth = 45.0;
                    let apart = Vec2::NEG_Y * player.who as f32;
                    let by_the_door = Vec2::new(TRAIN_WIDTH - 0.8, DOOR_Y) + apart;
                    player.climb_in(&mut pos, by_the_door, Vec2::X);
                    stand_up(&mut commands, entity, &mut player);
                }
                say.write(Say::new(if run.is_together() {
                    "You both wake on the floor by the door. Your bags are gone. Neither of you carried the other."
                } else {
                    "You wake on the floor by the door. Your bag is gone. You do not remember climbing in."
                }));
            }
        }
    }
    if now >= BLACKOUT_SECONDS {
        blackout.running = None;
    }
}

/// The longer two people stay out in the storm, the more company they have.
pub fn send_strangers(
    mut commands: Commands,
    art: Res<Art>,
    time: Res<Time>,
    mut run: ResMut<Run>,
    motion: Res<Motion>,
    ground: Res<Ground>,
    players: Query<(&Player, &Pos)>,
    strangers: Query<&Stranger>,
) {
    let Journey::Docked(stop) = run.journey else {
        return;
    };
    let blowing = motion.outside_for - STORM_AFTER;
    let dt = time.delta_secs().min(0.05);
    let due = blowing > 0.0 && blowing.rem_euclid(STORM_STRANGER_EVERY) < dt;
    let outside: Vec<Vec2> = players
        .iter()
        .filter(|(player, _)| !player.aboard)
        .map(|(_, pos)| pos.tile)
        .collect();
    let already = strangers.iter().filter(|stranger| !stranger.aboard).count();
    if !run.is_together() || !due || outside.is_empty() || already >= STORM_STRANGERS {
        return;
    }
    let places = places_in_the_storm(&ground, stop, &outside);
    if let Some(tile) = run.rng.choice(&places) {
        let stranger = spawn_stranger(&mut commands, &art, *tile, new_stranger(false));
        commands.entity(stranger).insert(AtStop);
    }
}

/// Free tiles just out of sight of everybody.
fn places_in_the_storm(ground: &Ground, stop: Stop, outside: &[Vec2]) -> Vec<Vec2> {
    let area = bounds(stop);
    (area.min.y..=area.max.y)
        .flat_map(|y| (area.min.x + 2..=area.max.x).map(move |x| IVec2::new(x, y)))
        .filter(|cell| ground.is_open(*cell, false))
        .map(|cell| cell.as_vec2() + 0.5)
        .filter(|tile| {
            let nearest = outside
                .iter()
                .map(|at| at.distance(*tile))
                .fold(f32::INFINITY, f32::min);
            (7.0..11.0).contains(&nearest)
        })
        .collect()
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
    players: Query<(&Player, &Pos, &Exposure)>,
    mut mood: ResMut<Mood>,
    mut views: ResMut<Views>,
) {
    let dt = time.delta_secs().min(0.05);
    let title = *screen.get() == Screen::Title;
    let tunnel = tunnel_darkness(run.journey);
    mood.tunnel = tunnel;

    let storm = ((motion.outside_for - STORM_AFTER) / 8.0).clamp(0.0, 1.0);
    let dusk = Vec3::new(0.21, 0.30, 0.42) * (0.55 + 0.9 * daylight(run.hour));
    let dusk = dusk.lerp(Vec3::new(0.12, 0.17, 0.25), storm);
    let ambient = |aboard: bool| {
        let light = if aboard {
            Vec3::new(0.13, 0.18, 0.28)
        } else {
            dusk
        };
        light * (1.0 - tunnel * 0.97)
    };
    let mut crew: Vec<(usize, Vec2, bool, f32)> = players
        .iter()
        .map(|(player, pos, exposure)| {
            let at = project(pos.tile, 0.0);
            (player.who, at, player.aboard, exposure.ice)
        })
        .collect();
    crew.sort_by_key(|(who, ..)| *who);

    let goals = match crew.as_slice() {
        [(_, first, ..), (_, second, ..)] if !title => {
            let framing = frame_two(*first, *second, views.size);
            views.toward_second = framing.toward_second;
            framing.centers
        }
        [(_, alone, ..), ..] if !title => [*alone; 2],
        _ => [project(Vec2::new(6.0, -8.5), 0.0); 2],
    };
    for (view, (_, at, aboard, ice)) in views.eyes.iter_mut().zip(&crew) {
        view.player = *at;
        view.aboard = *aboard && !title;
        view.ambient = ambient(view.aboard);
        view.cold = *ice;
    }
    for (view, goal) in views.eyes.iter_mut().zip(goals) {
        let jump = unproject(view.center - goal).length() > 14.0;
        let follow = if jump || title {
            1.0
        } else {
            1.0 - (-7.0 * dt).exp()
        };
        view.center = view.center.lerp(goal, follow);
    }
    views.settle(crew.len() > 1 && !title);

    let settled = (mood.fade - dt * 2.6).max(0.0);
    mood.fade = blackout
        .darkness()
        .max(if blackout.is_running() { 0.0 } else { settled });
    effects.jolt = (effects.jolt - dt * 9.0).max(0.0);
    mood.shake = effects.jolt;
}

pub fn reset(
    mut motion: ResMut<Motion>,
    mut blackout: ResMut<Blackout>,
    mut ground: ResMut<Ground>,
    mut menu: ResMut<Menu>,
) {
    *menu = Menu::default();
    *motion = Motion {
        speed: TOP_SPEED,
        stop_offset: STOP_APPEARS_AT + 1.0,
        ..default()
    };
    *blackout = Blackout::default();
    *ground = Ground::default();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tunnel_leaves_the_places_next_to_either_player_alone() {
        let at = BELONGINGS[0].spots[0].tile;
        let far = at + Vec2::Y * 9.0;
        for crew in [[at, far], [far, at]] {
            assert!(near_any(crew.to_vec())(0, 0));
        }
        assert!(!near_any(vec![far, far])(0, 0));

        // Everything is next to somebody, so nothing can change.
        for seed in 0..20 {
            let mut run = Run::new(seed, 2);
            run.trips = 5;
            run.cars_open = 3;
            run.intruder = Some(Intruder::Aboard);
            run.pass_tunnel(|_, _| true);
            assert_eq!(run.intruder, Some(Intruder::Aboard));
            run.intruder = None;
            run.pass_tunnel(|_, _| true);
            assert!(run.shifted.is_empty());
        }
    }
}
