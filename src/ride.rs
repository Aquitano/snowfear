//! How the train moves on its rails, for everything that stands in it.

use bevy::prelude::*;

use crate::{
    iso::Layer,
    journey::{Motion, TOP_SPEED, tunnel_darkness},
    run::Run,
    sound::{By, Cue},
};

pub const RAIL_LENGTH: f32 = 9.0;

const LURCH_SECONDS: f32 = 0.2;
/// How long a copy takes to notice that the train has moved.
const LATE_SECONDS: f32 = 0.2;
/// A change of pull this sudden, in tiles per second squared, goes through the whole train.
const JERK: f32 = 0.5;
/// Tiles of track from one set of points to the next, and to the first one behind a tunnel.
const POINTS_APART: f32 = 130.0;
const POINTS_AFTER_TUNNEL: f32 = 25.0;

/// How fast a hanging lamp swings, in radians per second, and how fast it comes to rest.
const LAMP_SWING: f32 = 2.8;
const LAMP_REST: f32 = 0.7;
const LURCH_PUSH: f32 = 1.3;

#[derive(Resource, Default)]
pub struct Ride {
    /// How far the train and everything planted in it is lifted, in pixels.
    pub heave: f32,
    /// The same for a copy, which follows a beat late.
    pub late_heave: f32,
    /// Where the hanging lamps swing, -1 to 1.
    pub sway: f32,
    swing: f32,
    /// Counts down through the lurch of the train, then through that of a copy.
    lurch: f32,
    since_points: f32,
    speed: f32,
    pull: f32,
    /// In this step.
    pub lurched: bool,
}

impl Ride {
    /// How far something is lifted along with the train, in pixels.
    pub fn lift(&self, layer: Layer, late: bool) -> f32 {
        match layer {
            Layer::Train | Layer::TrainFront if late => self.late_heave,
            Layer::Train | Layer::TrainFront => self.heave,
            _ => 0.0,
        }
    }
}

/// Only pretends to be planted in the train.
#[derive(Component)]
pub struct Late;

/// The whole train lurches at once: over points, and when it starts, brakes or stops.
pub fn feel_the_rails(
    time: Res<Time>,
    motion: Res<Motion>,
    mut run: ResMut<Run>,
    mut ride: ResMut<Ride>,
    mut cues: MessageWriter<By>,
) {
    let dt = time.delta_secs().min(0.05);
    ride.lurched = false;
    if dt == 0.0 {
        return;
    }
    let pull = (motion.speed - ride.speed) / dt;
    let jerked = (pull - ride.pull).abs() > JERK && motion.speed < TOP_SPEED;
    ride.speed = motion.speed;
    ride.pull = pull;

    ride.since_points += motion.speed * dt;
    if tunnel_darkness(run.journey) > 0.0 {
        ride.since_points = POINTS_APART - POINTS_AFTER_TUNNEL;
    }
    let points = ride.since_points > POINTS_APART;
    if points {
        ride.since_points = -run.rng.f32() * 40.0;
    }

    ride.lurch = (ride.lurch - dt).max(0.0);
    if (jerked || points) && ride.lurch == 0.0 {
        ride.lurch = LATE_SECONDS + LURCH_SECONDS;
        ride.swing += LURCH_PUSH;
        ride.lurched = true;
        cues.write_batch((0..run.crew.len()).map(|who| By(who, Cue::Lurch)));
    }
    ride.heave = f32::from(ride.lurch > LATE_SECONDS);
    ride.late_heave = f32::from(ride.lurch > 0.0 && ride.lurch <= LURCH_SECONDS);

    let bend = (motion.odometer / 23.0).sin() * (motion.odometer / 61.0).sin();
    let hangs_at = bend * 0.25 * motion.speed / TOP_SPEED - pull.clamp(-2.0, 2.0) * 0.12;
    ride.swing += ((hangs_at - ride.sway) * LAMP_SWING * LAMP_SWING - ride.swing * LAMP_REST) * dt;
    ride.sway = (ride.sway + ride.swing * dt).clamp(-1.0, 1.0);
}
