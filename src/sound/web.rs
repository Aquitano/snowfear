//! Plays through the browser's own mixer. It runs beside the page, so the sound stays whole when a
//! frame takes long.

use std::collections::HashMap;

use bevy::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextOptions, AudioContextState,
    AudioParam, BiquadFilterNode, GainNode, StereoPannerNode,
};

use super::{
    Level,
    library::{Clip, RATE},
    limit,
};

/// Seconds in which a change of level is mostly done.
const SMOOTH: f64 = 0.05;

/// Without a graph the browser has no sound, and the game stays silent.
#[derive(Default)]
pub struct Speaker {
    graph: Option<Graph>,
    waves: HashMap<Clip, AudioBuffer>,
    beds: HashMap<Clip, Voice>,
    master: f32,
}

struct Graph {
    context: AudioContext,
    master: GainNode,
}

struct Voice {
    source: AudioBufferSourceNode,
    filter: Option<BiquadFilterNode>,
    gain: GainNode,
    pan: StereoPannerNode,
    level: Level,
}

impl Speaker {
    pub fn open(_app: &mut App) -> Self {
        Self {
            graph: Graph::open()
                .inspect_err(|error| warn!("No sound in this browser: {error:?}"))
                .ok(),
            ..default()
        }
    }

    /// Decodes a recording before it is needed.
    pub fn prepare(&mut self, clip: Clip) {
        let Some(graph) = &self.graph else { return };
        if !self.waves.contains_key(&clip)
            && let Ok(buffer) = graph.buffer(&clip.decode())
        {
            self.waves.insert(clip, buffer);
        }
    }

    pub fn play(&mut self, clip: Clip, level: Level) {
        // Before the first key or click nothing is heard, and nothing may wait for it either.
        if !self.graph.as_ref().is_some_and(Graph::is_running) {
            return;
        }
        self.prepare(clip);
        if let (Some(graph), Some(wave)) = (&self.graph, self.waves.get(&clip)) {
            // Without a voice this one sound is missing, which is no reason to stop.
            let _ = graph.start(wave, level, false);
        }
    }

    /// Changes how a bed sounds. It starts as soon as it is both needed and decoded.
    pub fn hold(&mut self, clip: Clip, level: Level) {
        let Some(graph) = &self.graph else { return };
        if let Some(voice) = self.beds.get_mut(&clip) {
            graph.glide(voice, level);
        } else if level.gain > 0.0
            && let Some(wave) = self.waves.get(&clip)
            && let Ok(voice) = graph.start(wave, level, true)
        {
            self.beds.insert(clip, voice);
        }
    }

    pub fn set_master(&mut self, gain: f32) {
        if gain != self.master
            && let Some(graph) = &self.graph
        {
            graph.aim(&graph.master.gain(), gain);
            self.master = gain;
        }
    }
}

impl Graph {
    fn open() -> Result<Self, JsValue> {
        let options = AudioContextOptions::new();
        options.set_sample_rate(RATE as f32);
        let context = AudioContext::new_with_context_options(&options)?;
        let master = context.create_gain()?;
        master.gain().set_value(0.0);
        // The shaper cuts off at 1, so it works at half level and doubles at the end.
        let half = context.create_gain()?;
        half.gain().set_value(0.5);
        let limiter = context.create_wave_shaper()?;
        let mut curve: Vec<f32> = (-1024..=1024).map(|i| limit(i as f32 / 512.0)).collect();
        limiter.set_curve_opt_f32_slice(Some(&mut curve));
        master
            .connect_with_audio_node(&half)?
            .connect_with_audio_node(&limiter)?
            .connect_with_audio_node(&context.destination())?;
        follow_the_page(&context)?;
        Ok(Self { context, master })
    }

    fn is_running(&self) -> bool {
        self.context.state() == AudioContextState::Running
    }

    fn buffer(&self, wave: &[f32]) -> Result<AudioBuffer, JsValue> {
        let buffer = self
            .context
            .create_buffer(1, wave.len() as u32, RATE as f32)?;
        buffer.copy_to_channel(wave, 0)?;
        Ok(buffer)
    }

    fn start(&self, wave: &AudioBuffer, level: Level, looping: bool) -> Result<Voice, JsValue> {
        let voice = Voice {
            source: self.context.create_buffer_source()?,
            filter: level
                .cutoff
                .map(|_| self.context.create_biquad_filter())
                .transpose()?,
            gain: self.context.create_gain()?,
            pan: self.context.create_stereo_panner()?,
            level,
        };
        voice.source.set_buffer(Some(wave));
        voice.source.set_loop(looping);
        voice.source.playback_rate().set_value(level.rate);
        voice.pan.pan().set_value(level.pan);
        if looping {
            voice.gain.gain().set_value(0.0);
            self.aim(&voice.gain.gain(), level.gain);
        } else {
            voice.gain.gain().set_value(level.gain);
        }
        if let (Some(filter), Some(hz)) = (&voice.filter, level.cutoff) {
            // Web Audio biquads start in low-pass mode.
            filter.frequency().set_value(hz);
            filter.q().set_value(-3.0);
            voice.source.connect_with_audio_node(filter)?;
            filter.connect_with_audio_node(&voice.gain)?;
        } else {
            voice.source.connect_with_audio_node(&voice.gain)?;
        }
        voice
            .gain
            .connect_with_audio_node(&voice.pan)?
            .connect_with_audio_node(&self.master)?;
        voice.source.start()?;
        Ok(voice)
    }

    fn glide(&self, voice: &mut Voice, level: Level) {
        // Every aim is kept by the browser until it is reached, so only changes one can hear count.
        let differs = |from: f32, to: f32| (from - to).abs() > 0.02 * from.abs().max(0.001);
        if voice.level.cutoff != level.cutoff
            && let (Some(filter), Some(hz)) = (&voice.filter, level.cutoff)
        {
            self.aim(&filter.frequency(), hz);
            voice.level.cutoff = level.cutoff;
        }
        if differs(voice.level.gain, level.gain) {
            self.aim(&voice.gain.gain(), level.gain);
            voice.level.gain = level.gain;
        }
        if (voice.level.pan - level.pan).abs() > 0.02 {
            self.aim(&voice.pan.pan(), level.pan);
            voice.level.pan = level.pan;
        }
        if differs(voice.level.rate, level.rate) {
            self.aim(&voice.source.playback_rate(), level.rate);
            voice.level.rate = level.rate;
        }
    }

    fn aim(&self, param: &AudioParam, value: f32) {
        // It only fails for times and values that cannot come up here.
        let _ = param.set_target_at_time(value, self.context.current_time(), SMOOTH);
    }
}

/// Browsers allow sound after the first key or click. A page nobody sees stays quiet.
fn follow_the_page(context: &AudioContext) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;
    let (context, page) = (context.clone(), document.clone());
    let follow = Closure::<dyn FnMut()>::new(move || {
        let _ = if page.hidden() {
            context.suspend()
        } else {
            context.resume()
        };
    });
    let listener = follow.as_ref().unchecked_ref();
    for gesture in ["keydown", "pointerdown"] {
        window.add_event_listener_with_callback_and_bool(gesture, listener, true)?;
    }
    document.add_event_listener_with_callback("visibilitychange", listener)?;
    follow.forget();
    Ok(())
}
