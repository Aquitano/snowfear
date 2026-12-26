//! Decides what is heard, and how loud, from what is around the player.

use bevy::{platform::collections::HashMap, prelude::*};

use std::f32::consts::TAU;

use super::{
    Cue, Level, Speaker,
    library::{Bed, Library, Room, Sound},
};
use crate::{
    art::figures::TWO_STEPS, iso::project, journey::TOP_SPEED, ride::RAIL_LENGTH,
    view::LEANS_UP_TO, volume::Dial,
};

/// Between the two bogies of a car, in tiles.
const BOGIES: f32 = 1.5;
const HEARING: f32 = 10.0;
/// Where a stranger reaches for the player, in tiles.
const ARMS_LENGTH: f32 = 1.05;
/// Half of a wide picture and how far it leans, in its own pixels. Who is further away cannot be seen.
const PICTURE: Vec2 = Vec2::new(214.0 + LEANS_UP_TO.x, 120.0 + LEANS_UP_TO.y);
/// How far away something can lurk, in tiles, and the seconds between two such moments.
const LURKS_WITHIN: f32 = 18.0;
const LURKS_EVERY: f32 = 35.0;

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
    /// To the other train, while it is in the picture.
    pub beside: Option<Vec2>,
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
    /// Has not noticed the player.
    pub lurking: bool,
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
    /// How loud the player wants each kind of sound.
    pub gains: [f32; Dial::ALL.len()],
    /// Only for the ear. The world has its own.
    rng: fastrand::Rng,
    library: Library,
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
    until_lurk: f32,
    trails: HashMap<Entity, Trail>,
}

/// How much is left of a sound after some tiles.
fn near(away: Vec2, reach: f32) -> f32 {
    (1.0 - away.length() / reach).max(0.0).powf(1.5)
}

/// Wanders between 0 and 1 and takes long to come back to the same place.
fn wander(t: f32, period: f32, phase: f32) -> f32 {
    let turn = |share: f32, shift: f32| (TAU * t / (period * share) + phase * shift).sin();
    0.5 + 0.25 * turn(1.0, 1.0) + 0.15 * turn(0.387, 2.3) + 0.1 * turn(0.171, 4.1)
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
            self.lurk(scene, dt, speaker);
        }
        self.speed = scene.speed;
        self.rail = scene.rail;
        self.tunnel = scene.tunnel;
    }

    pub fn cue(&mut self, cue: Cue, away: Vec2, pitch: f32, speaker: &mut Speaker) {
        let far = 0.25 + 0.75 * near(away, 24.0);
        self.play(Sound::Cue(cue), Level::new(far, pan(away), pitch), speaker);
    }

    /// One of the versions of a sound, never quite as high as the last time.
    fn play(&mut self, sound: Sound, level: Level, speaker: &mut Speaker) {
        let Some((clip, volume)) = self.library.pick(sound, &mut self.rng) else {
            error_once!("There is no recording for {sound:?}");
            return;
        };
        // A scale only sounds like one if its notes are exact.
        let rate = match sound {
            Sound::Cue(
                Cue::Part(_) | Cue::Built | Cue::Bagged(_) | Cue::Stowed(_) | Cue::Emptied,
            ) => level.rate,
            _ => self.about(level.rate, 0.03),
        };
        let gain = level.gain * volume * self.gains[sound.dial() as usize];
        speaker.play(clip, Level::new(gain, level.pan, rate));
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
            let sound = Sound::Bed(bed);
            if let Some((clip, volume)) = self.library.pick(sound, &mut self.rng) {
                let gain = level.gain * volume * self.gains[sound.dial() as usize];
                speaker.hold(clip, Level { gain, ..*level });
            }
        }
    }

    fn beds_for(&self, scene: &Scene) -> [(Bed, Level); 13] {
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
        // The hull keeps some of the other train out.
        let hull = if scene.aboard { 0.6 } else { 1.0 };
        let beside = scene.beside.map_or(still(0.0), |away| {
            let gain = 0.5 * hull / (1.0 + (away.length() / 6.0).powi(2));
            Level::new(gain, pan(away), 1.0)
        });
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
            (Bed::Beside, beside),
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
                self.play(
                    Sound::Joint(room),
                    Level::new(gain, pan(scene.train) * 0.7, rate),
                    speaker,
                );
            }
        }

        let jolt = Level::new(if scene.aboard { 0.8 } else { 0.4 } * awake, 0.0, 1.0);
        if scene.speed == 0.0 && (0.001..2.0).contains(&self.speed) {
            self.play(Sound::Halt, jolt, speaker);
        }
        if self.speed == 0.0 && (0.001..1.0).contains(&scene.speed) {
            self.play(Sound::Depart, jolt, speaker);
        }
        if scene.aboard && self.tunnel < 0.05 && scene.tunnel >= 0.05 {
            self.play(Sound::TunnelMouth, jolt, speaker);
        }
    }

    /// Small noises that mean nothing. They come whether or not anything is wrong.
    fn creak(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let awake = 1.0 - scene.asleep;
        let side = self.rng.f32() * 1.6 - 0.8;
        if scene.aboard {
            let every = if scene.speed > 0.5 { 8.0 } else { 22.0 };
            self.by_chance(dt / every, Sound::Creak, 0.3 * awake, side, speaker);
            self.by_chance(dt / 45.0, Sound::Pipe, 0.2 * awake, side, speaker);
        } else if scene.storm < 0.5 {
            let every = 30.0 + 25.0 * scene.daylight;
            self.by_chance(dt / every, Sound::FarIce, 0.22 * awake, side, speaker);
        }
        if let Some(fire) = scene.fire {
            let close = near(fire, 7.0);
            let most = 0.4 * close * awake;
            self.by_chance(dt * close / 0.7, Sound::Ember, most, pan(fire), speaker);
        }
    }

    fn by_chance(&mut self, chance: f32, sound: Sound, most: f32, pan: f32, speaker: &mut Speaker) {
        if self.rng.f32() < chance {
            let gain = most * (0.35 + 0.65 * self.rng.f32());
            let level = Level::new(gain, pan, self.about(1.0, 0.1));
            self.play(sound, level, speaker);
        }
    }

    fn walk(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let step = (scene.stride / (TWO_STEPS / 2.0)) as u32;
        if step != self.step && scene.stride > 0.0 && step > 0 {
            // One foot comes down harder than the other.
            let share = if step.is_multiple_of(2) { 1.0 } else { 0.5 };
            let (sound, gain) = if scene.aboard {
                (Sound::FloorStep, 0.3)
            } else if scene.sheltered {
                (Sound::FloorStep, 0.38)
            } else {
                (Sound::SnowStep, 0.5)
            };
            let level = Level::new(self.about(gain * share, 0.2), 0.0, self.about(1.0, 0.06));
            self.play(sound, level, speaker);
        }
        self.step = step;

        self.until_work = (self.until_work - dt).max(0.0);
        match scene.work {
            None => self.until_work = 0.0,
            Some(work) if self.until_work == 0.0 => {
                let sound = match work {
                    Work::Pry => Sound::Strain,
                };
                let level = Level::new(0.4, 0.0, self.about(1.0, 0.08));
                self.play(sound, level, speaker);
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
            let level = Level::new(self.about(gain, 0.15), 0.0, self.about(1.0, 0.06));
            self.play(Sound::Shiver, level, speaker);
            self.until_breath = self.about(5.0 - 2.2 * freezing, 0.15);
        }
        let numb = ((15.0 - scene.warmth) / 15.0).clamp(0.0, 1.0);
        if numb > 0.0 && self.until_beat <= 0.0 {
            self.play(
                Sound::Heartbeat,
                Level::new((0.45 + 0.4 * numb) * awake, 0.0, 1.0),
                speaker,
            );
            // The colder, the slower.
            self.until_beat = 0.95 + 0.6 * numb;
        }
    }

    fn follow_strangers(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let mut trails = std::mem::take(&mut self.trails);
        trails.retain(|who, _| scene.strangers.iter().any(|walker| walker.who == *who));
        for walker in &scene.strangers {
            let close = near(walker.away, HEARING);
            let side = pan(walker.away);
            let trail = trails.entry(walker.who).or_insert(Trail {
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
                    (Sound::StrangerFloorStep, rate * 0.72)
                } else {
                    (Sound::StrangerStep, rate)
                };
                let gain = if walker.hunting { 0.8 } else { 0.35 };
                self.play(sound, Level::new(gain * close, side, rate), speaker);
            }
            let at_arms_length = walker.hunting && walker.away.length() < ARMS_LENGTH;
            if trail.quiet == 0.0 && at_arms_length {
                self.play(Sound::StrangerReaches, Level::new(0.8, side, rate), speaker);
                trail.quiet = 1.4;
            } else if trail.quiet == 0.0 && walker.hunting && !trail.hunting {
                self.play(
                    Sound::StrangerNotices,
                    Level::new(0.35 + 0.4 * close, side, rate),
                    speaker,
                );
                trail.quiet = 3.0;
            }
            trail.hunting = walker.hunting;
        }
        self.trails = trails;
    }

    /// Somebody who is close, cannot be seen and has not noticed anything. It happens rarely.
    fn lurk(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let lurker = scene
            .strangers
            .iter()
            .filter(|walker| walker.lurking && walker.away.length() < LURKS_WITHIN)
            .map(|walker| walker.away)
            .filter(|away| project(*away, 0.0).abs().cmpgt(PICTURE).any())
            .min_by(|a, b| a.length().total_cmp(&b.length()));
        self.until_lurk -= dt;
        let Some(away) = lurker else {
            // The next one does not give itself away at once.
            self.until_lurk = self.until_lurk.max(6.0);
            return;
        };
        if self.until_lurk <= 0.0 {
            let gain = (0.3 + 0.5 * near(away, LURKS_WITHIN)) * (1.0 - scene.asleep);
            self.play(
                Sound::StrangerLurks,
                Level::new(gain, pan(away), 1.0),
                speaker,
            );
            self.until_lurk = self.about(LURKS_EVERY, 0.4);
        }
    }

    /// The same again, but never exactly.
    fn about(&mut self, value: f32, spread: f32) -> f32 {
        value * (1.0 + spread * (self.rng.f32() * 2.0 - 1.0))
    }
}
