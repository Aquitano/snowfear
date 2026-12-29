//! Decides what is heard, and how loud, from what is around the player.

use bevy::{platform::collections::HashMap, prelude::*};

use std::f32::consts::TAU;

use super::{
    Cue, Level, Speaker,
    library::{Bed, Library, Room, Sound},
};
use crate::{
    art::figures::TWO_STEPS, ground::Ground, iso::project, journey::TOP_SPEED, ride::RAIL_LENGTH,
    view::LEANS_UP_TO, volume::Dial,
};

/// Between the two bogies of a car, in tiles.
const BOGIES: f32 = 1.5;
const HEARING: f32 = 10.0;
/// Half of a wide picture and how far it leans, in its own pixels. Who is further away cannot be seen.
const PICTURE: Vec2 = Vec2::new(320.0 + LEANS_UP_TO.x, 180.0 + LEANS_UP_TO.y);
/// How far away something can lurk, in tiles, and the seconds between two such moments.
const LURKS_WITHIN: f32 = 18.0;
const LURKS_EVERY: f32 = 35.0;

/// What there is to hear, seen from the player.
#[derive(Default)]
pub struct Scene<'a> {
    /// Check the line to the listener only when a stranger makes a sound.
    pub listener: Option<(Vec2, &'a Ground)>,
    /// A tile to the right of the listener in the current view.
    pub right: Vec2,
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
    /// Its blow is about to come, and this is the moment to hit it.
    pub reaches: bool,
    /// It cannot show an opening, but is close enough to reach the player.
    pub at_arms_length: bool,
    /// Has not noticed the player.
    pub lurking: bool,
}

/// What the director remembers about somebody else's feet.
#[derive(Default)]
struct Trail {
    tile: Vec2,
    walked: f32,
    hunting: bool,
    reaches: bool,
    present: bool,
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
    /// The same gust swells the wind and hides distant sounds.
    gust: f32,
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

impl Scene<'_> {
    /// Distance sets the volume, bearing sets the balance. Ease through the middle
    /// within a tile so passing over a source doesn't snap it to the other ear.
    fn pan(&self, away: Vec2) -> f32 {
        0.8 * away.dot(self.right) / away.length().max(1.0)
    }

    fn train_pan(&self) -> f32 {
        self.pan(self.train) * 0.7
    }
}

impl Director {
    pub fn step(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        self.clock += dt;
        if scene.storm > 0.0 {
            self.gust = (2.2 * wander(self.clock, 9.5, 0.4) - 0.6).clamp(0.0, 1.0);
        }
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

    pub fn cue(&mut self, scene: &Scene, cue: Cue, away: Vec2, pitch: f32, speaker: &mut Speaker) {
        let far = 0.25 + 0.75 * near(away, 24.0);
        self.play(
            Sound::Cue(cue),
            Level::new(far, scene.pan(away), pitch),
            speaker,
        );
    }

    /// One of the versions of a sound, never quite as high as the last time.
    fn play(&mut self, sound: Sound, mut level: Level, speaker: &mut Speaker) {
        let Some((clip, volume)) = self.library.pick(sound, &mut self.rng) else {
            error_once!("There is no recording for {sound:?}");
            return;
        };
        // A scale only sounds like one if its notes are exact.
        level.rate = match sound {
            Sound::Cue(
                Cue::Part(_) | Cue::Built | Cue::Bagged(_) | Cue::Stowed(_) | Cue::Emptied,
            ) => level.rate,
            _ => self.about(level.rate, 0.03),
        };
        level.gain = level.gain * volume * self.gains[sound.dial() as usize];
        speaker.play(clip, level);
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
        let follow = 1.0 - (-dt / 0.18).exp();
        // Let a turn reach the ears faster than a change in volume.
        let turn = 1.0 - (-dt / 0.04).exp();
        for (bed, mut aim) in self.beds_for(scene) {
            aim.gain *= hush;
            let level = self.beds.entry(bed).or_insert(Level { gain: 0.0, ..aim });
            level.gain += (aim.gain - level.gain) * follow;
            level.pan += (aim.pan - level.pan) * turn;
            level.rate += (aim.rate - level.rate) * follow;
            level.cutoff = aim.cutoff;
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
        let side = scene.train_pan();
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
        let wind = open * calm.lerp(0.16 + 0.8 * self.gust, scene.storm);
        let walls = match (scene.aboard, scene.sheltered) {
            (true, _) => 0.16 * lull + 0.03,
            (_, true) => 0.3 * lull + 0.05 + 0.5 * scene.storm,
            _ => 0.0,
        };
        let wide = 0.35 + 0.45 * dark;
        let low = 1.0 - 0.13 * dark;
        let howl = 0.05 * open * dark * lull + (0.46 * open * self.gust + 0.06) * scene.storm;

        let source = |at: Option<Vec2>, gain: f32, reach: f32| {
            at.map_or(still(0.0), |away| {
                Level::new(gain * near(away, reach), scene.pan(away), 1.0)
            })
        };
        // The hull keeps some of the other train out.
        let hull = if scene.aboard { 0.6 } else { 1.0 };
        let beside = scene.beside.map_or(still(0.0), |away| {
            let gain = 0.5 * hull / (1.0 + (away.length() / 6.0).powi(2));
            Level::new(gain, scene.pan(away), 1.0)
        });
        let hunter = scene
            .strangers
            .iter()
            .filter(|walker| walker.hunting)
            .min_by(|a, b| a.away.length_squared().total_cmp(&b.away.length_squared()));
        let rasp = match hunter {
            Some(walker) => {
                let gain = 0.6 * near(walker.away, HEARING);
                self.stranger_level(scene, walker, gain, 1.0)
            }
            None => still(0.0).behind_wall(false),
        };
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
            (Bed::Rasp, rasp),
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
                    Level::new(gain, scene.train_pan(), rate),
                    speaker,
                );
            }
        }

        let jolt = Level::new(
            if scene.aboard { 0.8 } else { 0.4 } * awake,
            scene.train_pan(),
            1.0,
        );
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
        } else if scene.storm < 0.5 || (!scene.sheltered && self.gust < 0.2) {
            let every = 30.0 + 25.0 * scene.daylight;
            self.by_chance(dt / every, Sound::FarIce, 0.22 * awake, side, speaker);
        }
        if let Some(fire) = scene.fire {
            let close = near(fire, 7.0);
            let most = 0.4 * close * awake;
            self.by_chance(
                dt * close / 0.7,
                Sound::Ember,
                most,
                scene.pan(fire),
                speaker,
            );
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

    fn stranger_level(&self, scene: &Scene, walker: &Walker, mut gain: f32, rate: f32) -> Level {
        // The first two tiles are always audible. Only exposed listeners hear the gust.
        if scene.storm > 0.0 && !scene.aboard && !scene.sheltered {
            let distant = ((walker.away.length() - 2.0) / 4.0).clamp(0.0, 1.0);
            let wind = scene.storm * self.gust * self.gains[Dial::Weather as usize].min(1.0);
            gain *= 1.0 - 0.78 * distant * wind;
        }
        let blocked = gain > 0.0
            && scene
                .listener
                .is_some_and(|(at, ground)| !ground.is_clear(at, walker.tile));
        Level::new(gain, scene.pan(walker.away), rate).behind_wall(blocked)
    }

    fn follow_strangers(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let mut trails = std::mem::take(&mut self.trails);
        for walker in &scene.strangers {
            let close = near(walker.away, HEARING);
            let side = scene.pan(walker.away);
            let trail = trails.entry(walker.who).or_insert(Trail {
                tile: walker.tile,
                ..default()
            });
            trail.present = true;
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
                let step = self.stranger_level(scene, walker, gain * close, rate);
                self.play(sound, step, speaker);
            }
            if walker.reaches && !trail.reaches {
                let level = Level::new(0.8 * close, side, rate);
                self.play(Sound::StrangerReaches, level, speaker);
                trail.quiet = 1.4;
            } else if walker.at_arms_length && trail.quiet == 0.0 {
                self.play(Sound::StrangerReaches, Level::new(0.8, side, rate), speaker);
                trail.quiet = 1.4;
            } else if trail.quiet == 0.0 && walker.hunting && !trail.hunting {
                self.play(
                    Sound::StrangerNotices,
                    self.stranger_level(scene, walker, 0.35 + 0.4 * close, rate),
                    speaker,
                );
                trail.quiet = 3.0;
            }
            (trail.hunting, trail.reaches) = (walker.hunting, walker.reaches);
        }
        // Keep only walkers heard this frame, then clear the mark for the next one.
        trails.retain(|_, trail| std::mem::take(&mut trail.present));
        self.trails = trails;
    }

    /// Somebody who is close, cannot be seen and has not noticed anything. It happens rarely.
    fn lurk(&mut self, scene: &Scene, dt: f32, speaker: &mut Speaker) {
        let lurker = scene
            .strangers
            .iter()
            .filter(|walker| walker.lurking && walker.away.length() < LURKS_WITHIN)
            .filter(|walker| project(walker.away, 0.0).abs().cmpgt(PICTURE).any())
            .min_by(|a, b| a.away.length_squared().total_cmp(&b.away.length_squared()));
        self.until_lurk -= dt;
        let Some(walker) = lurker else {
            // The next one does not give itself away at once.
            self.until_lurk = self.until_lurk.max(6.0);
            return;
        };
        if self.until_lurk <= 0.0 {
            let away = walker.away;
            let gain = (0.3 + 0.5 * near(away, LURKS_WITHIN)) * (1.0 - scene.asleep);
            self.play(
                Sound::StrangerLurks,
                self.stranger_level(scene, walker, gain, 1.0),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{eyes::Eyes, sound::right_of_picture};
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    fn hunter(away: Vec2) -> Walker {
        Walker {
            who: Entity::PLACEHOLDER,
            away,
            tile: Vec2::splat(12.5) + away,
            hunting: true,
            reaches: false,
            at_arms_length: false,
            lurking: false,
        }
    }

    #[test]
    fn opening_the_door_clears_the_rasp_without_moving_it() {
        let director = Director::default();
        let mut ground = Ground::default();
        let door = IVec2::new(13, 12);
        ground.cover.insert(door);
        let rasp = |ground: &Ground| {
            let scene = Scene {
                listener: Some((Vec2::splat(12.5), ground)),
                strangers: vec![hunter(Vec2::X * 2.0)],
                right: Vec2::X,
                ..default()
            };
            director
                .beds_for(&scene)
                .into_iter()
                .find(|(bed, _)| *bed == Bed::Rasp)
                .unwrap()
                .1
        };
        let muffled = rasp(&ground);
        ground.unblock(door);
        let clear = rasp(&ground);
        assert!(muffled.gain < clear.gain && muffled.cutoff.unwrap() < clear.cutoff.unwrap());
        assert_eq!(muffled.pan, clear.pan);
    }

    #[test]
    fn a_gust_hides_distant_steps_only_in_the_open() {
        let mut director = Director::default();
        director.gains.fill(1.0);
        let mut scene = Scene {
            right: Vec2::X,
            storm: 1.0,
            ..default()
        };
        let walker = hunter(6.0 * Vec2::X);
        let clear = director.stranger_level(&scene, &walker, 1.0, 1.0);
        director.gust = 1.0;
        let masked = director.stranger_level(&scene, &walker, 1.0, 1.0);
        assert!(masked.gain < clear.gain * 0.25);
        assert_eq!(masked.pan, clear.pan);
        let close = hunter(Vec2::X);
        assert_eq!(
            director.stranger_level(&scene, &close, 1.0, 1.0).gain,
            clear.gain
        );
        scene.sheltered = true;
        assert_eq!(
            director.stranger_level(&scene, &walker, 1.0, 1.0).gain,
            clear.gain
        );
        scene.sheltered = false;
        director.gains[Dial::Weather as usize] = 0.0;
        assert_eq!(
            director.stranger_level(&scene, &walker, 1.0, 1.0).gain,
            clear.gain
        );
    }

    #[test]
    fn a_flare_moves_between_ears_as_the_camera_turns() {
        let director = Director::default();
        let flare = |eyes, yaw| {
            let camera = Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, yaw, -0.5, 0.0));
            let scene = Scene {
                right: right_of_picture(eyes, &camera),
                flare: Some(3.0 * Vec2::X),
                ..default()
            };
            director
                .beds_for(&scene)
                .into_iter()
                .find(|(bed, _)| *bed == Bed::Flare)
                .unwrap()
                .1
        };
        let right = flare(Eyes::Own, 0.0);
        let ahead = flare(Eyes::Own, -FRAC_PI_2);
        let left = flare(Eyes::Own, -PI);
        assert!(right.pan > 0.7 && left.pan < -0.7);
        assert!(ahead.pan.abs() < 0.001);
        assert_eq!(left.gain, right.gain);
        let overhead = flare(Eyes::Above, -PI);
        assert!((overhead.pan - flare(Eyes::Own, FRAC_PI_4).pan).abs() < 0.001);
    }

    #[test]
    fn close_sounds_follow_the_flat_picture_and_cross_the_middle_smoothly() {
        let scene = Scene {
            right: right_of_picture(Eyes::Above, &Transform::IDENTITY),
            ..default()
        };
        for away in [Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y] {
            assert_eq!(scene.pan(away).signum(), project(away, 0.0).x.signum());
            assert!(scene.pan(away).abs() > 0.5);
            assert_eq!(scene.pan(away), scene.pan(away * 8.0));
        }
        assert_eq!(scene.pan(Vec2::ONE), 0.0);
        assert_eq!(scene.pan(Vec2::ZERO), 0.0);
        assert!(scene.pan(Vec2::X * 0.01).abs() < 0.01);
    }
}
