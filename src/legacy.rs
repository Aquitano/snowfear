//! What is left of a round when it is over. The next one meets it again: whoever died, or won, drives
//! the train behind.

use crate::{
    arms::Gun,
    run::{Ending, Run},
    wardrobe::Skin,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Legacy {
    pub rounds: u32,
    /// Rounds won. Each one makes the train behind stronger.
    pub line: u32,
    /// Who drives it now, and with which gun.
    pub skin: Option<Skin>,
    pub gun: Option<Gun>,
    pub best_level: u32,
    /// Rounds that somebody ended from the pause page. They are in `rounds` too.
    pub given_up: u32,
}

/// Stands for no skin and no gun on the way to another computer.
const NOBODY: u8 = u8::MAX;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Legacy {
    pub const LENGTH: usize = 2 + 4 * 4;

    pub fn after(run: &Run) -> Self {
        let has_won = matches!(run.ending, Some(Ending::TookTheSeat | Ending::TookTheCore));
        Self {
            rounds: run.legacy.rounds + 1,
            line: run.legacy.line + u32::from(has_won),
            skin: Some(run.skin()),
            gun: run.me.guns.last().map(|held| held.gun),
            best_level: run.legacy.best_level.max(run.level),
            given_up: run.legacy.given_up + u32::from(run.ending == Some(Ending::GaveUp)),
        }
    }

    pub fn write(self) -> String {
        let skin = self.skin.map_or(-1, |skin| skin as i32);
        let gun = self.gun.map_or(-1, |gun| gun as i32);
        let Self {
            rounds,
            line,
            best_level,
            given_up,
            ..
        } = self;
        format!("1 {rounds} {line} {skin} {gun} {best_level} {given_up}")
    }

    fn read(text: &str) -> Option<Self> {
        let numbers: Vec<i32> = text
            .split_whitespace()
            .map(|word| word.parse().ok())
            .collect::<Option<_>>()?;
        // Older records do not know how many were given up.
        let (&[1, rounds, line, skin, gun, best_level], more) = numbers.split_first_chunk()? else {
            return None;
        };
        let given_up = more.first().copied().unwrap_or(0);
        let at = |index: i32| usize::try_from(index).ok();
        Some(Self {
            rounds: rounds.try_into().ok()?,
            line: line.try_into().ok()?,
            skin: at(skin).and_then(|index| Skin::ALL.get(index)).copied(),
            gun: at(gun).and_then(|index| Gun::ALL.get(index)).copied(),
            best_level: best_level.try_into().ok()?,
            given_up: given_up.try_into().ok()?,
        })
    }

    /// For the way to another computer.
    pub fn pack(self) -> [u8; Self::LENGTH] {
        let skin = self.skin.map_or(NOBODY, |skin| skin as u8);
        let gun = self.gun.map_or(NOBODY, |gun| gun as u8);
        let mut bytes = [skin; Self::LENGTH];
        bytes[1] = gun;
        let numbers = [self.rounds, self.line, self.best_level, self.given_up];
        for (place, number) in bytes[2..].as_chunks_mut::<4>().0.iter_mut().zip(numbers) {
            place.copy_from_slice(&number.to_le_bytes());
        }
        bytes
    }

    /// Nobody has played so often, but whatever comes over the line must not be too much to count on.
    pub fn unpack(bytes: [u8; Self::LENGTH]) -> Self {
        const MOST: u32 = 9999;
        let number = |index: usize| {
            let at = 2 + 4 * index;
            let bytes = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
            u32::from_le_bytes(bytes).min(MOST)
        };
        Self {
            rounds: number(0),
            line: number(1),
            skin: Skin::ALL.get(usize::from(bytes[0])).copied(),
            gun: Gun::ALL.get(usize::from(bytes[1])).copied(),
            best_level: number(2),
            given_up: number(3),
        }
    }

    /// From the browser, if it keeps something for this page.
    #[cfg(target_arch = "wasm32")]
    pub fn load() -> Self {
        let kept = store().and_then(|store| store.get_item(KEY).ok().flatten());
        kept.and_then(|text| Self::read(&text)).unwrap_or_default()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn save(self) {
        if let Some(store) = store() {
            // A browser that keeps nothing only forgets the last round.
            let _ = store.set_item(KEY, &self.write());
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Self {
        std::env::var("SNOWFEAR_LEGACY")
            .ok()
            .and_then(|text| Self::read(&text))
            .unwrap_or_default()
    }

    /// The desktop game remembers it as long as it is open.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(self) {
        bevy::log::info!(
            "The next round begins with SNOWFEAR_LEGACY=\"{}\"",
            self.write()
        );
    }
}

#[cfg(target_arch = "wasm32")]
const KEY: &str = "snowfear-train-behind";

/// What the browser keeps for this page.
#[cfg(target_arch = "wasm32")]
pub fn store() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_written_can_be_read_again() {
        let legacy = Legacy {
            rounds: 4,
            line: 1,
            skin: Some(Skin::Hunter),
            gun: Some(Gun::Scattergun),
            best_level: 9,
            given_up: 2,
        };
        for legacy in [legacy, Legacy::default()] {
            assert_eq!(Legacy::read(&legacy.write()), Some(legacy));
            assert_eq!(Legacy::unpack(legacy.pack()), legacy);
        }
        let old = Legacy {
            given_up: 0,
            ..legacy
        };
        assert_eq!(Legacy::read("1 4 1 5 1 9"), Some(old), "from before");
        assert_eq!(Legacy::read("2 1 1 1 1 1"), None);
        assert_eq!(Legacy::read("nonsense"), None);
    }

    #[test]
    fn whoever_wins_drives_the_next_train() {
        let mut run = Run::new(1, Legacy::default());
        run.seat([Some(Skin::Miner), None, None, None]);
        run.ending = Some(Ending::Frozen);
        let lost = Legacy::after(&run);
        assert_eq!(
            (lost.rounds, lost.line, lost.skin),
            (1, 0, Some(Skin::Miner))
        );
        run.ending = Some(Ending::TookTheSeat);
        assert_eq!(Legacy::after(&run).line, 1);
        run.ending = Some(Ending::TookTheCore);
        assert_eq!(Legacy::after(&run).line, 1);
    }
}
