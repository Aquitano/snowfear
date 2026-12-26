//! How loud the game is. The browser keeps it for the next time, and a new version gets it from the old one.

use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Loudness {
    Off,
    Low,
    #[default]
    Normal,
    Loud,
}

impl Loudness {
    pub const ALL: [Loudness; 4] = [
        Loudness::Off,
        Loudness::Low,
        Loudness::Normal,
        Loudness::Loud,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Loudness::Off => "off",
            Loudness::Low => "low",
            Loudness::Normal => "normal",
            Loudness::Loud => "loud",
        }
    }

    /// Against normal.
    pub fn gain(self) -> f32 {
        match self {
            Loudness::Off => 0.0,
            Loudness::Low => 0.4,
            Loudness::Normal => 1.0,
            Loudness::Loud => 1.7,
        }
    }

    /// A step up or down. It stops at both ends.
    pub fn step(self, by: i32) -> Self {
        let last = Self::ALL.len() as i32 - 1;
        Self::ALL[(self as i32 + by).clamp(0, last) as usize]
    }

    /// The next one, and off again after the loudest.
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }
}

#[derive(Resource, Default)]
pub struct Volume {
    pub now: Loudness,
    /// What it goes back to when it is no longer muted.
    before: Loudness,
}

impl Volume {
    pub fn set(&mut self, to: Loudness) {
        self.now = to;
        if to != Loudness::Off {
            self.before = to;
        }
        self.save();
    }

    pub fn mute(&mut self) {
        self.set(match self.now {
            Loudness::Off => self.before,
            _ => Loudness::Off,
        });
    }

    pub fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        let kept = crate::legacy::store().and_then(|store| store.get_item(KEY).ok().flatten());
        #[cfg(not(target_arch = "wasm32"))]
        let kept = std::env::var("SNOWFEAR_SOUND").ok();
        let now = Loudness::ALL
            .into_iter()
            .find(|loudness| kept.as_deref() == Some(loudness.name()))
            .unwrap_or_default();
        let before = match now {
            Loudness::Off => Loudness::default(),
            _ => now,
        };
        Self { now, before }
    }

    #[cfg(target_arch = "wasm32")]
    fn save(&self) {
        if let Some(store) = crate::legacy::store() {
            // A browser that keeps nothing is as loud as ever the next time.
            let _ = store.set_item(KEY, self.now.name());
        }
    }

    /// The desktop game remembers it as long as it is open.
    #[cfg(not(target_arch = "wasm32"))]
    fn save(&self) {}
}

#[cfg(target_arch = "wasm32")]
const KEY: &str = "snowfear-sound";

/// M works everywhere, also while a page is open.
pub fn mute(keys: Res<ButtonInput<KeyCode>>, mut volume: ResMut<Volume>) {
    if keys.just_pressed(KeyCode::KeyM) {
        volume.mute();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_mutes_gets_the_same_loudness_back() {
        let mut volume = Volume::default();
        volume.set(Loudness::Low);
        volume.mute();
        assert_eq!(volume.now, Loudness::Off);
        volume.mute();
        assert_eq!(volume.now, Loudness::Low);
    }
}
