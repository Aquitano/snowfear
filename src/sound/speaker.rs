//! A small mixer that plays through Bevy. One stream carries every sound, so nothing piles up in
//! the world when there is no sound card.

use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_4, TAU},
    num::NonZero,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use bevy::{
    audio::{AddAudioSource, ChannelCount, Decodable, SampleRate, Source},
    prelude::*,
};

use super::{
    Level,
    library::{Clip, RATE},
    limit,
};

const MOST_VOICES: usize = 48;
/// Seconds in which a change of level is mostly done.
const SMOOTH: f32 = 0.05;

#[derive(Asset, TypePath, Clone, Default)]
pub struct Speaker(Arc<Mutex<Mixer>>);

#[derive(Default)]
struct Mixer {
    waves: HashMap<Clip, Arc<[f32]>>,
    voices: Vec<Voice>,
    master: f32,
    /// What `master` is on its way from.
    heard: f32,
}

struct Voice {
    clip: Clip,
    wave: Arc<[f32]>,
    at: f64,
    level: Level,
    /// Left, right and rate, on their way to `level`.
    heard: [f32; 3],
    filter: Option<LowPass>,
    looping: bool,
}

/// Two stages take the edge off the high notes. Open the filter gradually at a doorway.
struct LowPass {
    amount: f32,
    first: f32,
    second: f32,
}

impl LowPass {
    fn amount(hz: f32) -> f32 {
        if hz >= RATE as f32 / 2.0 {
            1.0
        } else {
            1.0 - (-TAU * hz / RATE as f32).exp()
        }
    }

    fn new(hz: f32) -> Self {
        Self {
            amount: Self::amount(hz),
            first: 0.0,
            second: 0.0,
        }
    }

    fn sample(&mut self, sample: f32, target: f32, follow: f32) -> f32 {
        self.amount += (target - self.amount) * follow;
        self.first += (sample - self.first) * self.amount;
        self.second += (self.first - self.second) * self.amount;
        self.second
    }
}

#[cfg(test)]
#[test]
fn a_wall_takes_the_edge_off_and_the_same_voice_clears_at_a_door() {
    let cutoff = |blocked| {
        Level::new(1.0, 0.0, 1.0)
            .behind_wall(blocked)
            .cutoff
            .unwrap()
    };
    let blocked = LowPass::amount(cutoff(true));
    let clear = LowPass::amount(cutoff(false));
    let mut filter = LowPass::new(cutoff(true));
    let mut energy = |hz: f32, aim| {
        (0..RATE / 2)
            .map(|i| {
                let sample = (TAU * hz * i as f32 / RATE as f32).sin();
                filter.sample(sample, aim, 0.001).powi(2)
            })
            .sum::<f32>()
    };
    let low = energy(180.0, blocked);
    let high = energy(4000.0, blocked);
    assert!(low > 100.0 * high);
    assert!(energy(4000.0, clear) > 0.8 * low);
}

impl Speaker {
    pub fn open(app: &mut App) -> Self {
        let speaker = Self::default();
        app.add_audio_source::<Speaker>();
        let stream = app
            .world_mut()
            .resource_mut::<Assets<Speaker>>()
            .add(speaker.clone());
        app.world_mut().spawn(AudioPlayer(stream));
        speaker.decode_ahead();
        speaker
    }

    /// Decodes everything before somebody needs it. No frame waits for that.
    fn decode_ahead(&self) {
        let mut speaker = self.clone();
        let sounds = std::thread::Builder::new().name("Sounds".into());
        // Without the thread each recording is decoded when it is first played.
        let _ = sounds.spawn(move || {
            for clip in Clip::all() {
                speaker.wave(clip);
            }
        });
    }

    fn mixer(&self) -> MutexGuard<'_, Mixer> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wave(&mut self, clip: Clip) -> Arc<[f32]> {
        if let Some(wave) = self.mixer().waves.get(&clip) {
            return wave.clone();
        }
        let wave: Arc<[f32]> = clip.decode().into();
        self.mixer().waves.insert(clip, wave.clone());
        wave
    }

    pub fn play(&mut self, clip: Clip, level: Level) {
        let wave = self.wave(clip);
        self.mixer().start(clip, wave, level, false);
    }

    /// Changes how a bed sounds. It starts as soon as it is both needed and decoded.
    pub fn hold(&mut self, clip: Clip, level: Level) {
        let mut mixer = self.mixer();
        if let Some(voice) = mixer.voices.iter_mut().find(|voice| voice.clip == clip) {
            voice.level = level;
        } else if level.gain > 0.0
            && let Some(wave) = mixer.waves.get(&clip).cloned()
        {
            mixer.start(clip, wave, level, true);
        }
    }

    pub fn set_master(&mut self, gain: f32) {
        self.mixer().master = gain;
    }
}

impl Mixer {
    fn start(&mut self, clip: Clip, wave: Arc<[f32]>, level: Level, looping: bool) {
        if self.voices.len() >= MOST_VOICES {
            return;
        }
        let [left, right] = level.sides();
        self.voices.push(Voice {
            clip,
            wave,
            at: 0.0,
            filter: level.cutoff.map(LowPass::new),
            level,
            heard: if looping {
                [0.0, 0.0, level.rate]
            } else {
                [left, right, level.rate]
            },
            looping,
        });
    }

    fn mix(&mut self, out: &mut [[f32; 2]]) {
        let follow = 1.0 - (-1.0 / (SMOOTH * RATE as f32)).exp();
        out.fill([0.0; 2]);
        self.voices.retain_mut(|voice| voice.mix(out, follow));
        for frame in out {
            self.heard += (self.master - self.heard) * follow;
            *frame = frame.map(|x| limit(x * self.heard));
        }
    }
}

impl Level {
    /// How loud it is on the left and on the right.
    fn sides(self) -> [f32; 2] {
        let (right, left) = ((self.pan + 1.0) * FRAC_PI_4).sin_cos();
        [left * self.gain, right * self.gain]
    }
}

impl Voice {
    /// Returns whether there is more to come.
    fn mix(&mut self, out: &mut [[f32; 2]], follow: f32) -> bool {
        let [left, right] = self.level.sides();
        let aims = [left, right, self.level.rate];
        let target = self.level.cutoff.map_or(1.0, LowPass::amount);
        let length = self.wave.len();
        for frame in out {
            let index = self.at as usize;
            if index >= length {
                return false;
            }
            let part = (self.at - index as f64) as f32;
            let next = match index + 1 {
                next if next < length => self.wave[next],
                _ if self.looping => self.wave[0],
                _ => 0.0,
            };
            let sample = self.wave[index] + (next - self.wave[index]) * part;
            let sample = match &mut self.filter {
                Some(filter) => filter.sample(sample, target, follow),
                None => sample,
            };
            for (heard, aim) in self.heard.iter_mut().zip(aims) {
                *heard += (aim - *heard) * follow;
            }
            frame[0] += sample * self.heard[0];
            frame[1] += sample * self.heard[1];
            self.at += self.heard[2] as f64;
            if self.looping && self.at >= length as f64 {
                self.at -= length as f64;
            }
        }
        true
    }
}

/// The end of the wire: hands the mixed sound to the sound card, a block at a time.
pub struct Stream {
    speaker: Speaker,
    block: Vec<[f32; 2]>,
    at: usize,
}

const BLOCK: usize = 256;

impl Decodable for Speaker {
    type Decoder = Stream;

    fn decoder(&self) -> Stream {
        Stream {
            speaker: self.clone(),
            block: vec![[0.0; 2]; BLOCK],
            at: BLOCK * 2,
        }
    }
}

impl Iterator for Stream {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.at == BLOCK * 2 {
            self.speaker.mixer().mix(&mut self.block);
            self.at = 0;
        }
        let sample = self.block[self.at / 2][self.at % 2];
        self.at += 1;
        Some(sample)
    }
}

impl Source for Stream {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        const { NonZero::new(2).unwrap() }
    }

    fn sample_rate(&self) -> SampleRate {
        const { NonZero::new(RATE).unwrap() }
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}
