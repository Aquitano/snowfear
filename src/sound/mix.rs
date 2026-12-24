//! Decides what is heard, and how loud, from what is around the player.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    Cue, Level, Speaker,
    synth::wander,
    waves::{Bed, Room, Sound},
};
use crate::{arms::Gun, art::figures::TWO_STEPS, journey::TOP_SPEED, ride::RAIL_LENGTH};

/// Between the two bogies of a car, in tiles.
const BOGIES: f32 = 1.5;
const HEARING: f32 = 10.0;
/// Where a stranger reaches for the player, in tiles.
const ARMS_LENGTH: f32 = 1.05;

/// What there is to hear, seen from the player.
#[derive(Default)]
pub struct Scene {
    pub paused: bool,
    /// 1 = nothing gets through: a black screen, or the run is over.
    pub asleep: f32,
    pub aboard: bool,
    pub speed: f32,
    /// Tiles of rail that have passed under the player.
    pub rail: f32,
    pub tunnel: f32,
    /// From the player to the nearest side of the train.
    pub train: Vec2,
    pub sheltered: bool,
    pub storm: f32,
    pub daylight: f32,
    pub warmth: f32,
    pub stride: f32,
    pub fire: Option<Vec2>,
    pub flare: Option<Vec2>,
    pub work: Option<Work>,
    /// How hot the stove is, 0 to 1.
    pub heat: f32,
    /// How close the boiler is to bursting, 0 to 1.
    pub pressure: f32,
    pub strangers: Vec<Walker>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Work {
    Pry,
}

pub struct Walker {
    pub who: Entity,
    pub away: Vec2,
    /// Where it stands, so that its steps can be counted.
    pub tile: Vec2,
    pub hunting: bool,
}

/// What the director remembers about somebody else's feet.
#[derive(Default)]
struct Trail {
    tile: Vec2,
    walked: f32,
    hunting: bool,
    /// Seconds until it may make the same noise again.
    quiet: f32,
}

#[derive(Default)]
pub struct Director {
    rng: fastrand::Rng,
    clock: f32,
    beds: HashMap<Bed, Level>,
    speed: f32,
    rail: f32,
    tunnel: f32,
    /// Tiles per second lost each second.
    slowing: f32,
    same_speed_for: f32,
    braking: f32,
    step: u32,
    until_breath: f32,
    until_beat: f32,
    until_work: f32,
    trails: HashMap<Entity, Trail>,
}

/// How much is left of a sound after some tiles.
fn near(away: Vec2, reach: f32) -> f32 {
    (1.0 - away.length() / reach).max(0.0).powf(1.5)
}

/// Where on the screen something is, for the ears.
pub fn pan(away: Vec2) -> f32 {
    ((away.x - away.y) / 9.0).clamp(-0.8, 0.8)
}

impl Director {
    pub fn step(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        self.clock += dt;
        self.hold_beds(scene, dt, speaker);
        if !scene.paused {
            self.roll(scene, speaker);
            self.creak(scene, dt, speaker);
            self.walk(scene, dt, speaker);
            self.shiver(scene, dt, speaker);
            self.follow_strangers(scene, dt, speaker);
        }
        self.speed = scene.speed;
        self.rail = scene.rail;
        self.tunnel = scene.tunnel;
    }

    pub fn cue(&mut self, cue: Cue, away: Vec2, pitch: f32, speaker: &mut Speaker) {
        let far = 0.25 + 0.75 * near(away, 24.0);
        let level = Level::new(loudness(cue) * far, pan(away), self.about(pitch, 0.02));
        speaker.play(Sound::Cue(cue), level);
    }

    fn hold_beds(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        // On a fast screen the train keeps its speed for some pictures and then changes it at once.
        self.same_speed_for += dt;
        if scene.speed != self.speed {
            self.slowing = (self.speed - scene.speed) / self.same_speed_for.max(0.001);
            self.same_speed_for = 0.0;
        } else if self.same_speed_for > 0.1 {
            self.slowing = 0.0;
        }
        let braking = if scene.speed > 0.0 {
            (self.slowing / 0.8).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.braking += (braking - self.braking) * (dt / 0.35).min(1.0);
        let hush = if scene.paused {
            0.04
        } else {
            (1.0 - scene.asleep) * if scene.warmth < 15.0 { 0.65 } else { 1.0 }
        };
        for (bed, mut aim) in self.beds_for(scene) {
            aim.gain *= hush;
            let level = self.beds.entry(bed).or_insert(Level { gain: 0.0, ..aim });
            let follow = 1.0 - (-dt / 0.18).exp();
            level.gain += (aim.gain - level.gain) * follow;
            level.pan += (aim.pan - level.pan) * follow;
            level.rate += (aim.rate - level.rate) * follow;
            speaker.hold(Sound::Bed(bed), *level);
        }
    }

    fn beds_for(&self, scene: &Scene) -> [(Bed, Level); 12] {
        let still = |gain| Level::new(gain, 0.0, 1.0);
        let moving = (scene.speed / TOP_SPEED).clamp(0.0, 1.0);
        let pull = moving.powf(0.7);
        let side = pan(scene.train) * 0.7;
        let train = 1.0 / (1.0 + (scene.train.length() / 4.5).powi(2));
        let (rumble, wheels, steam) = if scene.aboard {
            (
                0.3 + 0.15 * scene.tunnel,
                0.08 + 0.35 * scene.tunnel,
                0.035 * (1.0 - moving) + 0.5 * scene.pressure.powi(2),
            )
        } else {
            (
                0.4 * train,
                0.35 * train,
                0.42 * train * (1.0 - 0.5 * moving),
            )
        };

        // The wind takes long breaths, and there are times when it hardly blows.
        let lull = (1.5 * wander(self.clock, 23.0, 1.0) - 0.2).max(0.12);
        let dark = 1.0 - scene.daylight;
        let open = if scene.aboard || scene.sheltered {
            0.0
        } else {
            1.0
        };
        let calm = 0.42 * lull * (1.0 - 0.4 * dark);
        let wind = open * calm.lerp(0.55 + 0.3 * lull, scene.storm);
        let walls = match (scene.aboard, scene.sheltered) {
            (true, _) => 0.16 * lull + 0.03,
            (_, true) => 0.3 * lull + 0.05 + 0.5 * scene.storm,
            _ => 0.0,
        };
        let wide = 0.35 + 0.45 * dark;
        let low = 1.0 - 0.13 * dark;
        let howl = 0.05 * open * dark * lull + (0.34 * open + 0.06) * scene.storm;

        let source = |at: Option<Vec2>, gain: f32, reach: f32| {
            at.map_or(still(0.0), |away| {
                Level::new(gain * near(away, reach), pan(away), 1.0)
            })
        };
        let hunter = scene
            .strangers
            .iter()
            .filter(|walker| walker.hunting)
            .min_by(|a, b| a.away.length().total_cmp(&b.away.length()))
            .map(|walker| walker.away);
        [
            (
                Bed::Rumble,
                Level::new(rumble * pull, side, 0.72 + 0.28 * moving),
            ),
            (
                Bed::Wheels,
                Level::new(wheels * pull, side, 0.6 + 0.4 * moving),
            ),
            (Bed::Tunnel, still(0.55 * scene.tunnel * pull)),
            (
                Bed::Brakes,
                Level::new(
                    self.braking * (scene.speed / 1.2).min(1.0) * 0.3,
                    side,
                    0.8 + 0.25 * moving,
                ),
            ),
            (
                Bed::Steam,
                Level::new(steam, side, 1.0 + 0.6 * moving + 0.5 * scene.pressure),
            ),
            (Bed::Fire, source(scene.fire, 0.12 + 0.36 * scene.heat, 7.0)),
            (Bed::Flare, source(scene.flare, 0.4, 14.0)),
            (Bed::Wind, Level::new(wind, -wide, low)),
            (Bed::FarWind, Level::new(wind * 0.8, wide, low)),
            (Bed::MuffledWind, still(walls)),
            (Bed::Howl, Level::new(howl, 0.25, low)),
            (Bed::Rasp, source(hunter, 0.6, HEARING)),
        ]
    }

    /// The rails, tunnels, and the train that stops and starts.
    fn roll(&mut self, scene: &Scene, speaker: &mut Speaker) {
        let awake = 1.0 - scene.asleep;
        let moving = (scene.speed / TOP_SPEED).clamp(0.0, 1.0);
        let (room, loud) = if !scene.aboard {
            (
                Room::Open,
                0.8 / (1.0 + (scene.train.length() / 4.5).powi(2)),
            )
        } else if scene.tunnel > 0.5 {
            (Room::Tunnel, 0.95)
        } else {
            (Room::Car, 0.9)
        };
        // Stepping from car to car or starting over is no travel.
        let rolled = (0.0..2.0).contains(&(scene.rail - self.rail));
        for (offset, share, rate) in [(0.0, 1.0, 1.0), (BOGIES, 0.72, 0.94)] {
            let joints = |rail: f32| ((rail - offset) / RAIL_LENGTH).floor();
            if rolled && scene.speed > 0.0 && joints(scene.rail) > joints(self.rail) {
                let gain = self.about(loud * share, 0.12) * (0.35 + 0.65 * moving) * awake;
                let rate = self.about(rate, 0.02);
                speaker.play(
                    Sound::Joint(room),
                    Level::new(gain, pan(scene.train) * 0.7, rate),
                );
            }
        }

        let jolt = Level::new(if scene.aboard { 0.8 } else { 0.4 } * awake, 0.0, 1.0);
        if scene.speed == 0.0 && (0.001..2.0).contains(&self.speed) {
            speaker.play(Sound::Halt, jolt);
        }
        if self.speed == 0.0 && (0.001..1.0).contains(&scene.speed) {
            speaker.play(Sound::Depart, jolt);
        }
        if scene.aboard && self.tunnel < 0.05 && scene.tunnel >= 0.05 {
            speaker.play(Sound::TunnelMouth, jolt);
        }
    }

    /// Small noises that mean nothing. They come whether or not anything is wrong.
    fn creak(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let awake = 1.0 - scene.asleep;
        let mut by_chance = |rng: &mut fastrand::Rng, every: f32, sound, most: f32, pan: f32| {
            if rng.f32() * every < dt {
                let level = Level::new(
                    most * (0.35 + 0.65 * rng.f32()) * awake,
                    pan,
                    0.9 + 0.2 * rng.f32(),
                );
                speaker.play(sound, level);
            }
        };
        let rng = &mut self.rng;
        let (n, side) = (rng.u8(..), rng.f32() * 1.6 - 0.8);
        if scene.aboard {
            let every = if scene.speed > 0.5 { 8.0 } else { 22.0 };
            by_chance(rng, every, Sound::Creak(n % 3), 0.3, side);
            by_chance(rng, 45.0, Sound::Pipe, 0.2, side);
        } else if scene.storm < 0.5 {
            by_chance(rng, 30.0 + 25.0 * scene.daylight, Sound::FarIce, 0.22, side);
        }
        if let Some(fire) = scene.fire {
            let close = near(fire, 7.0);
            by_chance(
                rng,
                0.7 / close.max(0.01),
                Sound::Ember(n % 4),
                0.4 * close,
                pan(fire),
            );
        }
    }

    fn walk(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let step = (scene.stride / (TWO_STEPS / 2.0)) as u32;
        if step != self.step && scene.stride > 0.0 && step > 0 {
            // One foot comes down harder than the other.
            let share = if step.is_multiple_of(2) { 1.0 } else { 0.5 };
            let n = self.rng.u8(0..4);
            let (sound, gain) = if scene.aboard {
                (Sound::FloorStep(n), 0.3)
            } else if scene.sheltered {
                (Sound::FloorStep(n), 0.38)
            } else {
                (Sound::SnowStep(n), 0.5)
            };
            let level = Level::new(self.about(gain * share, 0.2), 0.0, self.about(1.0, 0.06));
            speaker.play(sound, level);
        }
        self.step = step;

        self.until_work = (self.until_work - dt).max(0.0);
        match scene.work {
            None => self.until_work = 0.0,
            Some(work) if self.until_work == 0.0 => {
                let sound = match work {
                    Work::Pry => Sound::Strain,
                };
                speaker.play(sound, Level::new(0.4, 0.0, self.about(1.0, 0.08)));
                self.until_work = 0.36;
            }
            Some(_) => {}
        }
    }

    /// What the body does on its own once it gets too cold.
    fn shiver(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let awake = 1.0 - scene.asleep;
        self.until_breath -= dt;
        self.until_beat -= dt;
        let freezing = ((35.0 - scene.warmth) / 20.0).clamp(0.0, 1.0);
        if freezing > 0.0 && self.until_breath <= 0.0 {
            let gain = (0.14 + 0.16 * freezing) * awake;
            speaker.play(
                Sound::Shiver,
                Level::new(self.about(gain, 0.15), 0.0, self.about(1.0, 0.06)),
            );
            self.until_breath = self.about(5.0 - 2.2 * freezing, 0.15);
        }
        let numb = ((15.0 - scene.warmth) / 15.0).clamp(0.0, 1.0);
        if numb > 0.0 && self.until_beat <= 0.0 {
            speaker.play(
                Sound::Heartbeat,
                Level::new((0.45 + 0.4 * numb) * awake, 0.0, 1.0),
            );
            // The colder, the slower.
            self.until_beat = 0.95 + 0.6 * numb;
        }
    }

    fn follow_strangers(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        self.trails
            .retain(|who, _| scene.strangers.iter().any(|walker| walker.who == *who));
        for walker in &scene.strangers {
            let close = near(walker.away, HEARING);
            let side = pan(walker.away);
            let trail = self.trails.entry(walker.who).or_insert(Trail {
                tile: walker.tile,
                ..default()
            });
            trail.walked += trail.tile.distance(walker.tile).min(0.5);
            trail.tile = walker.tile;
            trail.quiet = (trail.quiet - dt).max(0.0);
            let rate = 0.92 + 0.16 * self.rng.f32();
            if trail.walked > 0.95 {
                trail.walked = 0.0;
                let (sound, rate) = if scene.aboard {
                    (Sound::FloorStep(0), rate * 0.72)
                } else {
                    (Sound::StrangerStep, rate)
                };
                let gain = if walker.hunting { 0.8 } else { 0.35 };
                speaker.play(sound, Level::new(gain * close, side, rate));
            }
            let at_arms_length = walker.hunting && walker.away.length() < ARMS_LENGTH;
            if trail.quiet == 0.0 && at_arms_length {
                speaker.play(Sound::StrangerReaches, Level::new(0.8, side, rate));
                trail.quiet = 1.4;
            } else if trail.quiet == 0.0 && walker.hunting && !trail.hunting {
                speaker.play(
                    Sound::StrangerNotices,
                    Level::new(0.35 + 0.4 * close, side, rate),
                );
                trail.quiet = 3.0;
            }
            trail.hunting = walker.hunting;
        }
    }

    /// The same again, but never exactly.
    fn about(&mut self, value: f32, spread: f32) -> f32 {
        value * (1.0 + spread * (self.rng.f32() * 2.0 - 1.0))
    }
}

fn loudness(cue: Cue) -> f32 {
    match cue {
        Cue::MenuMove => 0.07,
        Cue::MenuOpen | Cue::MenuClose | Cue::MenuConfirm | Cue::MenuRefuse => 0.13,
        Cue::LookAt | Cue::RadioSpeaks => 0.2,
        Cue::WheelTurns => 0.55,
        Cue::LampsCatch | Cue::ValveOpens => 0.6,
        Cue::BoilerWarns | Cue::BoilerVents => 0.85,
        Cue::BoilerBursts => 1.25,
        Cue::Counted | Cue::Loads | Cue::Clicks | Cue::Chalk => 0.35,
        Cue::FireOut | Cue::Swing | Cue::Dashes | Cue::Taken | Cue::EmberTaken => 0.4,
        Cue::PickUp | Cue::Found | Cue::Drop | Cue::Loaded | Cue::Leaps | Cue::Stoked => 0.5,
        Cue::DroppedIn | Cue::Flesh | Cue::HitsCoal | Cue::HitsWood | Cue::HitsIron => 0.65,
        Cue::StepOut
        | Cue::StepIn
        | Cue::LostBelonging
        | Cue::Lurch
        | Cue::Lands
        | Cue::HornFar => 0.75,
        Cue::FlareLit
        | Cue::CopyBurns
        | Cue::CarOpens
        | Cue::Stamps
        | Cue::Breaks
        | Cue::Whistle
        | Cue::Knocks
        | Cue::Shot(Gun::Organ) => 0.8,
        Cue::Hit | Cue::StrangerFalls | Cue::Collapse | Cue::LevelUp | Cue::GlassBreaks => 0.95,
        Cue::DoorGives | Cue::CopyRises | Cue::Roars | Cue::Shot(Gun::Nailer) => 1.0,
        Cue::Grabbed | Cue::Uncoupled | Cue::Boom | Cue::Horn | Cue::Shot(_) => 1.25,
    }
}
