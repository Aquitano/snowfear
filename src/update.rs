//! Newer versions of the game. When it starts it asks in the background whether there is one, and loads
//! it once the player wants it. Without a network it says nothing. A game made at home is no release:
//! it has no version and never asks.

// A page in a browser is always the newest one.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

#[cfg(not(target_arch = "wasm32"))]
mod fetch;
#[cfg(not(target_arch = "wasm32"))]
mod place;

use std::{
    fmt,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use bevy::prelude::*;
use serde::Deserialize;
use tokio::sync::oneshot;

/// Tells the new version that it follows an older one: there is something to clean up, and what the old
/// one remembers is in the environment.
pub const FOLLOWS: &str = "SNOWFEAR_FOLLOWS_AN_UPDATE";

/// The number of a release: the tag without its v.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Version([u8; 3]);

impl Version {
    /// The workflow that makes a release hands its tag over. Other tags than `v1.2.3` are for trying
    /// something out.
    pub fn here() -> Option<Self> {
        Self::read(option_env!("SNOWFEAR_RELEASE")?.strip_prefix('v')?)
    }

    pub fn read(text: &str) -> Option<Self> {
        let is_number = |it: &&str| it.bytes().all(|byte| byte.is_ascii_digit());
        let mut numbers = text
            .split('.')
            .map(|it| Some(it).filter(is_number)?.parse().ok());
        let mut next = || numbers.next().flatten();
        let version = Self([next()?, next()?, next()?]);
        numbers.next().is_none().then_some(version)
    }

    /// For the way to another computer.
    pub fn pack(version: Option<Self>) -> [u8; 3] {
        version.map_or([0; 3], |version| version.0)
    }

    pub fn unpack(bytes: [u8; 3]) -> Option<Self> {
        (bytes != [0; 3]).then_some(Self(bytes))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        let [first, second, third] = self.0;
        write!(to, "{first}.{second}.{third}")
    }
}

/// A newer version for this system.
#[derive(Clone, Debug)]
struct Release {
    version: Version,
    file: File,
}

#[derive(Deserialize, Clone, Debug)]
struct File {
    address: String,
    size: u64,
    sha256: String,
}

#[derive(Resource, Default)]
pub struct Updater {
    asks: Option<oneshot::Receiver<Option<Release>>>,
    found: Option<Release>,
    #[cfg(not(target_arch = "wasm32"))]
    load: Option<Load>,
    /// Bytes that have come so far.
    loaded: Arc<AtomicU64>,
    /// What the page says once nothing is loading any more.
    news: String,
}

/// Goes on in the background until the page is closed.
#[cfg(not(target_arch = "wasm32"))]
type Load = oneshot::Receiver<Result<place::Replaced, String>>;

/// Somebody with a newer version was on the line, so there is one.
static HAS_MET_A_NEWER_ONE: AtomicBool = AtomicBool::new(false);

pub fn has_met_a_newer_one() {
    HAS_MET_A_NEWER_ONE.store(true, Ordering::Relaxed);
}

impl Updater {
    /// The newer version, if there is one.
    pub fn offer(&self) -> Option<Version> {
        self.found.as_ref().map(|release| release.version)
    }

    /// What the page about it says.
    pub fn news(&self) -> String {
        let Some(release) = self.found.as_ref().filter(|_| self.news.is_empty()) else {
            return self.news.clone();
        };
        let megabytes = |bytes: u64| bytes as f32 / 1e6;
        let (loaded, size) = (self.loaded.load(Ordering::Relaxed), release.file.size);
        match loaded < size {
            true => format!(
                "Loading {}: {:.0} of {:.0} MB",
                release.version,
                megabytes(loaded).floor(),
                megabytes(size).ceil()
            ),
            false => "Checking the new version ...".into(),
        }
    }

    /// How much of it is here, 0 to 1, while it is loading.
    pub fn share(&self) -> Option<f32> {
        let release = self.found.as_ref().filter(|_| self.news.is_empty())?;
        let loaded = self.loaded.load(Ordering::Relaxed);
        Some((loaded as f32 / release.file.size.max(1) as f32).min(1.0))
    }

    /// The player wants it.
    pub fn start(&mut self) {
        self.news.clear();
        self.loaded = default();
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(release) = self.found.clone() {
            self.load = Some(fetch::load(release, self.loaded.clone()));
        }
    }

    #[cfg(test)]
    pub fn offering(version: &str) -> Self {
        let file = File {
            address: "https://localhost:1/nothing".into(),
            size: 40_000_000,
            sha256: String::new(),
        };
        let version = Version::read(version).unwrap();
        Self {
            found: Some(Release { version, file }),
            ..default()
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::{keep_up, say_version, tidy_up, wake_up};

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use std::time::Duration;

    use super::*;
    use crate::{
        menu::{Menu, MenuKind},
        party::Party,
        run::Run,
        volume::Volume,
    };

    /// `snowfear --version` only says what it is, for the workflow and for the version before it.
    pub fn say_version() -> bool {
        let is_asked = std::env::args().nth(1).is_some_and(|it| it == "--version");
        if is_asked {
            let version = Version::here().map_or("none".into(), |it| it.to_string());
            println!("{version} {}", env!("SNOWFEAR_BUILD"));
        }
        is_asked
    }

    pub fn wake_up(mut updater: ResMut<Updater>) {
        if Version::here().is_some() {
            updater.asks = fetch::ask();
        }
    }

    /// Takes the version before this one away, but only once this one has shown its title page for a
    /// while. If it breaks before that, the old one is still there.
    pub fn tidy_up(time: Res<Time<Real>>, mut shown_for: Local<Duration>) {
        const LONG_ENOUGH: Duration = Duration::from_secs(10);
        if *shown_for >= LONG_ENOUGH {
            return;
        }
        // A long halt is no time in which anything was shown.
        *shown_for += time.delta().min(Duration::from_millis(100));
        if *shown_for >= LONG_ENOUGH && Version::here().is_some() {
            std::thread::spawn(place::clean_up);
        }
    }

    /// The new version starts only while the page about it is open, so never in a round. Whoever leaves
    /// the page just as it gets to its place finds it there the next time they open the game.
    pub fn keep_up(
        mut updater: ResMut<Updater>,
        menu: Res<Menu>,
        run: Res<Run>,
        volume: Res<Volume>,
        mut party: ResMut<Party>,
        mut exit: MessageWriter<AppExit>,
    ) {
        let is_busy = updater.asks.is_some() || updater.load.is_some();
        if !is_busy && HAS_MET_A_NEWER_ONE.swap(false, Ordering::Relaxed) {
            updater.asks = fetch::ask();
        }
        match updater.asks.as_mut().map(oneshot::Receiver::try_recv) {
            None | Some(Err(oneshot::error::TryRecvError::Empty)) => {}
            Some(answer) => {
                updater.asks = None;
                if let Ok(Some(release)) = answer {
                    updater.found = Some(release);
                }
            }
        }
        if updater.load.is_some() && menu.kind != Some(MenuKind::Update) {
            updater.load = None;
        }
        let Some(ended) = updater.load.as_mut().map(oneshot::Receiver::try_recv) else {
            return;
        };
        let ended = match ended {
            Err(oneshot::error::TryRecvError::Empty) => return,
            Err(_) => Err("Something went wrong. You still have the old version.".into()),
            Ok(ended) => ended,
        };
        updater.load = None;
        // The disk only has how loud it is, and maybe not even that, so the next one gets it from this one.
        let legacy = party.own_legacy().map_or(run.legacy, |own| *own);
        let memory = [
            ("SNOWFEAR_LEGACY", legacy.write()),
            ("SNOWFEAR_SOUND", volume.write()),
        ];
        updater.news = match ended.and_then(|new| new.start(memory)) {
            Ok(()) => {
                exit.write(AppExit::Success);
                "Starting it ...".into()
            }
            Err(why) => why,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_and_compared_by_number() {
        let read = |text| Version::read(text);
        assert!(read("0.10.0") > read("0.9.9") && read("1.0.0") > read("0.255.255"));
        assert_eq!(read("0.4.1").unwrap().to_string(), "0.4.1");
        for nonsense in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.x",
            "+1.2.3",
            " 1.2.3",
            "0.4.1-try",
            "0.256.0",
        ] {
            assert_eq!(read(nonsense), None, "{nonsense}");
        }
        for version in [read("0.4.1"), None] {
            assert_eq!(Version::unpack(Version::pack(version)), version);
        }
    }
}
