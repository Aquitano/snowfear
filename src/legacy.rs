//! What is left of a round when it is over. The next one meets it again: whoever died, or won, drives
//! the train behind.

mod progress;
pub mod rack;
pub use progress::Progress;

#[cfg(not(target_arch = "wasm32"))]
use std::{fs, io, path::Path};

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
    pub progress: Progress,
}

/// Stands for no skin and no gun on the way to another computer.
const NOBODY: u8 = u8::MAX;

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
impl Legacy {
    const HISTORY: usize = 2 + 4 * 4;
    pub const LENGTH: usize = Self::HISTORY + Progress::LENGTH;

    pub fn after(run: &Run) -> Self {
        run.legacy.with_round(run)
    }

    pub fn with_round(self, run: &Run) -> Self {
        let has_won = run.ending == Some(Ending::TookTheCore);
        Self {
            rounds: self.rounds.saturating_add(1),
            line: self.line.saturating_add(u32::from(has_won)),
            // Between steps each computer is looking at its own seat.
            skin: run.skins()[0],
            gun: run
                .person(0)
                .and_then(|host| host.guns.last())
                .map(|held| held.gun),
            best_level: self.best_level.max(run.top_level()),
            given_up: self
                .given_up
                .saturating_add(u32::from(run.ending == Some(Ending::GaveUp))),
            progress: self.progress.after(run),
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
        let progress = self.progress.pack().map(|byte| byte.to_string()).join(" ");
        format!("2 {rounds} {line} {skin} {gun} {best_level} {given_up} {progress}")
    }

    fn read(text: &str) -> Option<Self> {
        let numbers: Vec<i64> = text
            .split_whitespace()
            .map(|word| word.parse().ok())
            .collect::<Option<_>>()?;
        // Older records do not know how many were given up.
        let (&[version, rounds, line, skin, gun, best_level], more) =
            numbers.split_first_chunk()?;
        let progress = match (version, more) {
            (1, [] | [_]) => Progress::default(),
            (2, [_, ranks @ ..]) => {
                let bytes = ranks
                    .iter()
                    .copied()
                    .map(u8::try_from)
                    .collect::<Result<Vec<_>, _>>()
                    .ok()?;
                Progress::unpack(&bytes)?
            }
            _ => return None,
        };
        let given_up = more.first().copied().unwrap_or(0);
        let at = |index: i64| usize::try_from(index).ok();
        Some(Self {
            rounds: rounds.try_into().ok()?,
            line: line.try_into().ok()?,
            skin: at(skin).and_then(|index| Skin::ALL.get(index)).copied(),
            gun: at(gun).and_then(|index| Gun::ALL.get(index)).copied(),
            best_level: best_level.try_into().ok()?,
            given_up: given_up.try_into().ok()?,
            progress,
        })
    }

    /// For the way to another computer.
    pub fn pack(self) -> [u8; Self::LENGTH] {
        let skin = self.skin.map_or(NOBODY, |skin| skin as u8);
        let gun = self.gun.map_or(NOBODY, |gun| gun as u8);
        let mut bytes = [skin; Self::LENGTH];
        bytes[1] = gun;
        let numbers = [self.rounds, self.line, self.best_level, self.given_up];
        for (place, number) in bytes[2..Self::HISTORY]
            .as_chunks_mut::<4>()
            .0
            .iter_mut()
            .zip(numbers)
        {
            place.copy_from_slice(&number.to_le_bytes());
        }
        bytes[Self::HISTORY..].copy_from_slice(&self.progress.pack());
        bytes
    }

    /// Preserve the host's full history on every peer. Difficulty is capped in Rival.
    pub fn unpack(bytes: [u8; Self::LENGTH]) -> Option<Self> {
        let number = |index: usize| {
            let at = 2 + 4 * index;
            let bytes = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
            u32::from_le_bytes(bytes)
        };
        Some(Self {
            rounds: number(0),
            line: number(1),
            skin: Skin::ALL.get(usize::from(bytes[0])).copied(),
            gun: Gun::ALL.get(usize::from(bytes[1])).copied(),
            best_level: number(2),
            given_up: number(3),
            progress: Progress::unpack(&bytes[Self::HISTORY..])?,
        })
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
        if cfg!(test) {
            return Self::default();
        }
        if let Ok(text) = std::env::var("SNOWFEAR_LEGACY")
            && let Some(handed) = Self::read(&text)
        {
            if std::env::var_os(crate::update::FOLLOWS).is_some() {
                handed.save();
            }
            return handed;
        }
        crate::volume::folder()
            .and_then(|folder| fs::read_to_string(folder.join("legacy.txt")).ok())
            .and_then(|text| Self::read(&text))
            .unwrap_or_default()
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(self) {
        // A hand-set test round should never replace a real profile.
        let override_set = std::env::var_os("SNOWFEAR_LEGACY").is_some()
            && std::env::var_os(crate::update::FOLLOWS).is_none();
        if cfg!(test) || override_set {
            return;
        }
        if let Some(folder) = crate::volume::folder()
            && let Err(why) = self.save_in(&folder)
        {
            bevy::log::warn_once!("Cannot keep progress in {}: {why}", folder.display());
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn save_in(self, folder: &Path) -> io::Result<()> {
        use io::Write;
        fs::create_dir_all(folder)?;
        let temp = folder.join(format!("legacy-{}.tmp", std::process::id()));
        let mut file = fs::File::create(&temp)?;
        file.write_all(self.write().as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, folder.join("legacy.txt"))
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
    use crate::learn::{Card, Perk};

    #[test]
    fn what_is_written_can_be_read_again() {
        let legacy = Legacy {
            rounds: 4,
            line: 1,
            skin: Some(Skin::Hunter),
            gun: Some(Gun::Scattergun),
            best_level: 9,
            given_up: 2,
            progress: Progress::default(),
        };
        for legacy in [legacy, Legacy::default()] {
            assert_eq!(Legacy::read(&legacy.write()), Some(legacy));
            assert_eq!(Legacy::unpack(legacy.pack()), Some(legacy));
        }
        let old = Legacy {
            given_up: 0,
            ..legacy
        };
        assert_eq!(Legacy::read("1 4 1 5 1 9"), Some(old), "from before");
        assert_eq!(Legacy::read("1 4 1 5 1 9 2"), Some(legacy));
        let ranks = vec!["0"; Perk::ALL.len() * 2].join(" ");
        let marks = Legacy::read(&format!("2 4 1 5 1 9 2 30 {ranks}")).unwrap();
        assert_eq!(marks.progress.marks(), 30, "before there were upgrades");
        assert_eq!(marks.progress.rack.purse(), 30);
        assert_eq!(Legacy::read("2 1 1 1 1 1"), None);
        assert_eq!(Legacy::read("nonsense"), None);
    }

    #[test]
    fn long_histories_match_on_both_peers_without_unbounded_rival_waves() {
        let record = Legacy {
            rounds: 10_000,
            line: 100,
            ..Legacy::default()
        };
        let host = Legacy::read(&record.write()).unwrap();
        assert_eq!(Legacy::unpack(host.pack()), Some(host));
        assert_eq!(Run::new(1, host).rival.rank(), 6);
    }

    #[test]
    fn crew_keeps_a_departing_guests_cards_and_can_leave_slots_empty() {
        let mut run = Run::new(1, Legacy::default());
        run.seat([Some(Skin::Miner), Some(Skin::Hunter), None, None]);
        run.on_turn_of(1, |run| {
            run.take_ember();
            run.learn(Card::Perk(Perk::Skin));
        });
        run.leave(1);
        run.ending = Some(Ending::Frozen);
        let mut saved = Legacy::after(&run);
        assert_eq!(saved.progress.marks(), 1);
        assert!(saved.progress.toggle(Perk::Skin));
        let mut retry = Run::new(2, saved);
        retry.take_ember();
        retry.ending = Some(Ending::Killed);
        assert_eq!(Legacy::after(&retry).progress.used(), 0);
    }

    #[test]
    fn starting_ranks_are_bounded_and_never_earned_twice() {
        let mut run = Run::new(1, Legacy::default());
        run.learn(Card::Perk(Perk::Skin));
        run.ending = Some(Ending::Frozen);
        assert_eq!(Legacy::after(&run).progress, Progress::default());
        run.trips = 3;
        run.bosses_beaten.push(crate::stops::BossKind::Foundry);
        assert_eq!(Progress::earned(&run), 6);
        run.ending = Some(Ending::GaveUp);
        assert_eq!(Legacy::after(&run).progress, Progress::default());
        run.ending = Some(Ending::TookTheCore);
        assert_eq!(Progress::earned(&run), 11);
        let saved = Legacy::after(&run);
        assert_eq!(saved.progress.slots(), 2);
        assert_eq!(Legacy::unpack(saved.pack()), Some(saved));
        assert_eq!(Legacy::read(&saved.write()), Some(saved));
        let mut next = Run::new(2, saved);
        next.ending = Some(Ending::Killed);
        next.trips = 60;
        assert_eq!(Legacy::after(&next).progress.learned(Perk::Skin), 1);
        next.learn(Card::Perk(Perk::Skin));
        next.learn(Card::Perk(Perk::Skin));
        next.learn(Card::Perk(Perk::Blood));
        let full = Legacy::after(&next);
        assert_eq!(full.progress.slots(), 5);
        let mut veteran = Run::new(3, full);
        assert_eq!(veteran.me.warmth, 175.0);
        for _ in 0..40 {
            veteran.deal_cards();
            for perk in [Perk::Skin, Perk::Blood] {
                assert!(!veteran.me.cards.contains(&Card::Perk(perk)));
            }
        }
        let mut invalid = full.pack();
        invalid[Legacy::HISTORY + 1] = u8::MAX;
        assert_eq!(Legacy::unpack(invalid), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_desktop_save_can_replace_an_earlier_round() {
        let folder = std::env::temp_dir().join(format!("snowfear-legacy-{}", fastrand::u64(..)));
        Legacy::default().save_in(&folder).unwrap();
        let mut run = Run::new(2, Legacy::default());
        run.trips = 2;
        run.learn(Card::Perk(Perk::Hands));
        run.ending = Some(Ending::Killed);
        let saved = Legacy::after(&run);
        saved.save_in(&folder).unwrap();
        let text = fs::read_to_string(folder.join("legacy.txt")).unwrap();
        assert_eq!(Legacy::read(&text), Some(saved));
        fs::remove_dir_all(folder).unwrap();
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
        run.ending = Some(Ending::TookTheCore);
        assert_eq!(Legacy::after(&run).line, 1);
    }
}
