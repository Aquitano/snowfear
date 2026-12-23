//! What every sound is built from: noise, filters, struck things and grit.

use std::f32::consts::{FRAC_PI_2, TAU};

/// Samples per second of every sound. Nothing in the game sounds above 16 kHz.
pub const RATE: u32 = 32_000;

pub type Wave = Vec<f32>;

pub struct Noise(fastrand::Rng);

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self(fastrand::Rng::with_seed(seed))
    }

    pub fn next(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// 0 to 1.
    pub fn unit(&mut self) -> f32 {
        self.0.f32()
    }
}

/// A state variable filter. It stays stable while it is tuned.
#[derive(Default)]
pub struct Filter {
    damping: f32,
    a: [f32; 3],
    held: [f32; 2],
}

impl Filter {
    pub fn new(hz: f32, q: f32) -> Self {
        let mut filter = Self::default();
        filter.tune(hz, q);
        filter
    }

    pub fn tune(&mut self, hz: f32, q: f32) {
        let g = (std::f32::consts::PI * hz / RATE as f32).tan();
        self.damping = 1.0 / q;
        let first = 1.0 / (1.0 + g * (g + self.damping));
        self.a = [first, g * first, g * g * first];
    }

    fn step(&mut self, x: f32) -> [f32; 2] {
        let [a, b, c] = self.a;
        // Never quite silent, since processors are slow with the tiniest numbers.
        let rest = x + 1e-18 - self.held[1];
        let band = a * self.held[0] + b * rest;
        let low = self.held[1] + b * self.held[0] + c * rest;
        self.held = [2.0 * band - self.held[0], 2.0 * low - self.held[1]];
        [low, band]
    }

    pub fn low(&mut self, x: f32) -> f32 {
        self.step(x)[0]
    }

    pub fn band(&mut self, x: f32) -> f32 {
        self.step(x)[1] * self.damping
    }

    pub fn high(&mut self, x: f32) -> f32 {
        let [low, band] = self.step(x);
        x - self.damping * band - low
    }
}

pub fn render(seconds: f32, mut at: impl FnMut(f32) -> f32) -> Wave {
    let count = (seconds * RATE as f32) as usize;
    (0..count).map(|i| at(i as f32 / RATE as f32)).collect()
}

/// Noise for a bed. What moves slowly is worked out once a millisecond, since it costs the most.
pub fn blow<const N: usize>(
    seed: u64,
    seconds: f32,
    slow: impl Fn(f32) -> [f32; N],
    mut sound: impl FnMut(f32, [f32; N]) -> f32,
) -> Wave {
    let mut noise = Noise::new(seed);
    let mut now = slow(0.0);
    let mut count = 0;
    render(seconds, |t| {
        if count % 32 == 0 {
            now = slow(t);
        }
        count += 1;
        sound(noise.next(), now)
    })
}

/// Wanders between 0 and 1 and takes long to come back to the same place.
pub fn wander(t: f32, period: f32, phase: f32) -> f32 {
    let turn = |share: f32, shift: f32| (TAU * t / (period * share) + phase * shift).sin();
    0.5 + 0.25 * turn(1.0, 1.0) + 0.15 * turn(0.387, 2.3) + 0.1 * turn(0.171, 4.1)
}

/// Rises over `attack` seconds, then dies away. After `decay` seconds a third is left.
pub fn pluck(t: f32, attack: f32, decay: f32) -> f32 {
    (t / attack).min(1.0) * (-(t - attack).max(0.0) / decay).exp()
}

/// Rises and falls once between 0 and `seconds`.
pub fn swell(t: f32, seconds: f32) -> f32 {
    (std::f32::consts::PI * (t / seconds).clamp(0.0, 1.0)).sin()
}

/// Something solid that is hit. Each mode is a pitch, how long it rings and how loud.
pub fn strike(modes: &[(f32, f32, f32)]) -> Wave {
    let longest = modes.iter().map(|mode| mode.1).fold(0.0, f32::max);
    render(longest * 6.0, |t| {
        let ring: f32 = modes
            .iter()
            .map(|(hz, decay, gain)| gain * (-t / decay).exp() * (TAU * hz * t).sin())
            .sum();
        ring * (t * 1500.0).min(1.0)
    })
}

/// Noise around one pitch with an envelope.
pub fn hiss(seed: u64, seconds: f32, hz: f32, q: f32, envelope: impl Fn(f32) -> f32) -> Wave {
    let (mut noise, mut filter) = (Noise::new(seed), Filter::new(hz, q));
    render(seconds, |t| filter.band(noise.next()) * envelope(t))
}

/// Many small breaks in a row, as in snow, embers or splinters. `density` is breaks per second.
pub fn grit(
    seed: u64,
    seconds: f32,
    decay: f32,
    (hz, q): (f32, f32),
    density: impl Fn(f32) -> f32,
) -> Wave {
    let mut filter = Filter::new(hz, q);
    let fade = (-1.0 / (decay * RATE as f32)).exp();
    let mut energy = 0.0;
    let mut breaks = Noise::new(seed + 1000);
    blow(
        seed,
        seconds,
        |t| [density(t)],
        |white, [density]| {
            energy *= fade;
            if breaks.unit() * (RATE as f32) < density {
                energy += breaks.unit().powi(3);
            }
            filter.band(white * energy)
        },
    )
}

/// Something that sticks and slips: wood under load, a hinge, brakes.
pub fn creak(seed: u64, seconds: f32, modes: &[(f32, f32)], pulses: impl Fn(f32) -> f32) -> Wave {
    let mut noise = Noise::new(seed);
    let mut bodies: Vec<Filter> = modes.iter().map(|&(hz, q)| Filter::new(hz, q)).collect();
    let mut phase = 0.0;
    render(seconds, |t| {
        phase += pulses(t) * (1.0 + 0.5 * noise.next()) / RATE as f32;
        let push = if phase >= 1.0 {
            phase -= 1.0;
            0.6 + 0.4 * noise.unit()
        } else {
            0.0
        };
        let body: f32 = bodies.iter_mut().map(|body| body.band(push)).sum();
        body * swell(t, seconds)
    })
}

/// Lays sounds over each other. Each part is where it starts, how loud it peaks, and the sound.
pub fn layer<const N: usize>(parts: [(f32, f32, Wave); N]) -> Wave {
    let mut mixed = Wave::new();
    for (start, gain, mut wave) in parts {
        set_peak(&mut wave, 1.0);
        add(&mut mixed, start, gain, &wave);
    }
    mixed
}

pub fn add(mixed: &mut Wave, start: f32, gain: f32, wave: &[f32]) {
    let start = (start * RATE as f32) as usize;
    mixed.resize(mixed.len().max(start + wave.len()), 0.0);
    for (into, sample) in mixed[start..].iter_mut().zip(wave) {
        *into += gain * sample;
    }
}

fn shape(mut wave: Wave, mut each: impl FnMut(f32) -> f32) -> Wave {
    for sample in &mut wave {
        *sample = each(*sample);
    }
    wave
}

/// The same sound through a wall.
pub fn muffle(wave: Wave, hz: f32) -> Wave {
    let mut filter = Filter::new(hz, 0.7);
    shape(wave, |x| filter.low(x))
}

/// Puts a sound into a hard room. `wet` is how loud the room is against the sound.
pub fn echo(wave: Wave, seconds: f32, hz: f32, wet: f32) -> Wave {
    let tail = wave.len() + (seconds * RATE as f32) as usize;
    let mut room = vec![0.0; tail];
    for delay in [1187, 1433, 1627, 1913, 2239] {
        let back = 0.001_f32.powf(delay as f32 / (seconds * RATE as f32));
        let mut line = vec![0.0_f32; delay];
        let mut filter = Filter::new(hz, 0.6);
        for (i, into) in room.iter_mut().enumerate() {
            let out = filter.low(line[i % delay]);
            line[i % delay] = wave.get(i).copied().unwrap_or(0.0) + out * back;
            *into += out / 5.0;
        }
    }
    for delay in [211, 547] {
        let mut line = vec![0.0_f32; delay];
        for (i, sample) in room.iter_mut().enumerate() {
            let held = line[i % delay];
            let into = *sample + 0.6 * held;
            line[i % delay] = into;
            *sample = held - 0.6 * into;
        }
    }
    let peak = loudest(&room).max(1e-6);
    let dry = loudest(&wave);
    for (i, sample) in room.iter_mut().enumerate() {
        *sample = *sample * wet * dry / peak + wave.get(i).copied().unwrap_or(0.0);
    }
    room
}

/// Makes a sound that can repeat: its end fades into its own beginning.
pub fn seamless(mut wave: Wave, overlap: f32) -> Wave {
    let overlap = (overlap * RATE as f32) as usize;
    let length = wave.len() - overlap;
    for i in 0..overlap {
        let (rise, fall) = (i as f32 / overlap as f32 * FRAC_PI_2).sin_cos();
        wave[i] = wave[i] * rise + wave[length + i] * fall;
    }
    wave.truncate(length);
    wave
}

fn loudest(wave: &[f32]) -> f32 {
    wave.iter().fold(0.0, |most, x| x.abs().max(most))
}

fn set_peak(wave: &mut [f32], peak: f32) {
    let gain = peak / loudest(wave).max(1e-6);
    for sample in wave {
        *sample *= gain;
    }
}

/// Takes out what no speaker can play and makes a sound as loud as every other one. A loop is
/// measured as a whole, anything else where it is loudest.
pub fn finish(wave: Wave, looping: bool) -> Wave {
    let mut rumble = Filter::new(28.0, 0.7);
    if looping {
        // So that the filter is in the same state at both ends of the loop.
        for &sample in &wave {
            rumble.high(sample);
        }
    }
    let mut wave = shape(wave, |x| rumble.high(x));
    let window = if looping {
        wave.len()
    } else {
        RATE as usize / 25
    };
    // Small speakers and ears both miss the deepest part, so it does not count as loud.
    let mut audible = Filter::new(140.0, 0.7);
    let power = wave
        .chunks(window)
        .map(|part| part.iter().map(|&x| audible.high(x).powi(2)).sum::<f32>() / window as f32)
        .fold(0.0, f32::max);
    let gain = (0.1 / power.sqrt().max(1e-6)).min(0.9 / loudest(&wave).max(1e-6));
    let count = wave.len();
    for (i, sample) in wave.iter_mut().enumerate() {
        let end = if looping {
            1.0
        } else {
            ((count - i) as f32 / 320.0).min(1.0)
        };
        *sample *= gain * end;
    }
    wave
}
