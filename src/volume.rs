//! What each player sets for themselves: how loud the game is, everything together and each kind of
//! sound, and whether the picture shakes. It is kept for the next time, in a small file or by the
//! browser. The rules know nothing about it.

use std::path::PathBuf;

use bevy::prelude::*;

use crate::{
    sound::{By, Cue, by},
    update::FOLLOWS,
};

/// What has a row of its own on the page. Which sound belongs where is in `Sound::dial`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dial {
    All,
    Fights,
    Train,
    Weather,
    Small,
}

impl Dial {
    pub const ALL: [Dial; 5] = [
        Dial::All,
        Dial::Fights,
        Dial::Train,
        Dial::Weather,
        Dial::Small,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Dial::All => "All sound",
            Dial::Fights => "Fights",
            Dial::Train => "Train",
            Dial::Weather => "Wind and weather",
            Dial::Small => "Small sounds",
        }
    }

    /// A short one of its kind, to hear how loud it is now.
    pub fn sample(self) -> By {
        by(match self {
            Dial::All => Cue::Found,
            Dial::Fights => Cue::Hit,
            Dial::Train => Cue::WheelTurns,
            Dial::Weather => Cue::Ticks,
            Dial::Small => Cue::Taken,
        })
    }
}

/// How much louder each step is than the usual one, and what it is called.
const STEPS: [(f32, &str); 11] = [
    (0.0, "off"),
    (0.05, "1"),
    (0.12, "2"),
    (0.25, "3"),
    (0.4, "4"),
    (0.55, "5"),
    (0.75, "6"),
    (1.0, "7"),
    (1.2, "8"),
    (1.45, "9"),
    (1.7, "10"),
];
pub const LOUDEST: u8 = STEPS.len() as u8 - 1;
const USUAL: u8 = 7;

#[derive(Resource)]
pub struct Volume {
    /// The step of each dial.
    steps: [u8; Dial::ALL.len()],
    /// What M brings back.
    before: u8,
    /// Whether blows, shots and the cold shake the picture.
    pub shakes: bool,
    /// Without it nothing is kept.
    kept_in: Option<PathBuf>,
}

impl Default for Volume {
    fn default() -> Self {
        Self {
            steps: [USUAL; _],
            before: USUAL,
            shakes: true,
            kept_in: None,
        }
    }
}

impl Volume {
    pub fn step(&self, dial: Dial) -> u8 {
        self.steps[dial as usize]
    }

    pub fn name(&self, dial: Dial) -> &'static str {
        STEPS[usize::from(self.step(dial))].1
    }

    pub fn gain(&self, dial: Dial) -> f32 {
        STEPS[usize::from(self.step(dial))].0
    }

    pub fn set(&mut self, dial: Dial, to: u8) {
        self.steps[dial as usize] = to;
        if dial == Dial::All && to > 0 {
            self.before = to;
        }
        self.save();
    }

    /// Louder or quieter. It stops at both ends.
    pub fn turn(&mut self, dial: Dial, by: i32) {
        let to = i32::from(self.step(dial)) + by;
        self.set(dial, to.clamp(0, LOUDEST.into()) as u8);
    }

    /// One louder, and off after the loudest.
    pub fn next(&mut self, dial: Dial) {
        self.set(dial, (self.step(dial) + 1) % (LOUDEST + 1));
    }

    pub fn shake(&mut self, shakes: bool) {
        self.shakes = shakes;
        self.save();
    }

    fn mute(&mut self) {
        let to = match self.step(Dial::All) {
            0 => self.before,
            _ => 0,
        };
        self.set(Dial::All, to);
    }

    pub fn load() -> Self {
        // The tests leave alone what the player has.
        let place = place_of("sound.txt").filter(|_| !cfg!(test));
        let handed = std::env::var("SNOWFEAR_SOUND").ok();
        let follows = std::env::var_os(FOLLOWS).is_some();
        Self::open(place, handed.as_deref(), follows)
    }

    /// What the version before this one hands over is kept. Otherwise `SNOWFEAR_SOUND` is only for this
    /// once, and so is everything that is changed after it.
    fn open(place: Option<PathBuf>, handed: Option<&str>, follows: bool) -> Self {
        let mut volume = Self::default();
        if let Some(text) = place.as_ref().and_then(read) {
            volume.take(&text);
        }
        volume.kept_in = place;
        if handed.is_some_and(|text| volume.take(text)) {
            match follows {
                true => volume.save(),
                false => volume.kept_in = None,
            }
        }
        volume
    }

    pub fn write(&self) -> String {
        let [all, fights, train, weather, small] = self.steps;
        let (before, shakes) = (self.before, u8::from(self.shakes));
        format!("2 {all} {fights} {train} {weather} {small} {before} {shakes}")
    }

    /// Up to 0.4 there was only one loudness, and it had a name. The first version with numbers did not say
    /// whether the picture shakes. Anything unknown changes nothing.
    fn take(&mut self, text: &str) -> bool {
        let old = match text.trim() {
            "off" => Some(0),
            "low" => Some(4),
            "normal" => Some(USUAL),
            "loud" => Some(LOUDEST),
            _ => None,
        };
        if let Some(all) = old {
            self.steps[0] = all;
            self.before = if all > 0 { all } else { USUAL };
            return true;
        }
        let numbers: Option<Vec<u8>> = text
            .split_whitespace()
            .map(|word| word.parse().ok().filter(|step| *step <= LOUDEST))
            .collect();
        (self.steps, self.before, self.shakes) = match numbers.as_deref() {
            Some(&[1, a, b, c, d, e, before @ 1..=LOUDEST]) => {
                ([a, b, c, d, e], before, self.shakes)
            }
            Some(&[2, a, b, c, d, e, before @ 1..=LOUDEST, shakes @ 0..=1]) => {
                ([a, b, c, d, e], before, shakes == 1)
            }
            _ => return false,
        };
        true
    }

    fn save(&self) {
        if let Some(place) = &self.kept_in {
            write(place, &self.write());
        }
    }
}

/// Where each system wants the settings of a program.
#[cfg(not(target_arch = "wasm32"))]
pub fn folder() -> Option<PathBuf> {
    let folder = if cfg!(windows) {
        PathBuf::from(std::env::var_os("APPDATA")?)
    } else if cfg!(target_os = "macos") {
        std::env::home_dir()?.join("Library/Application Support")
    } else {
        let set = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from);
        set.filter(|folder| folder.is_absolute())
            .or_else(|| Some(std::env::home_dir()?.join(".config")))?
    };
    Some(folder.join("Snowfear"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn place_of(name: &str) -> Option<PathBuf> {
    Some(folder()?.join(name))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn read(place: &PathBuf) -> Option<String> {
    std::fs::read_to_string(place).ok()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn write(place: &PathBuf, text: &str) {
    let folder = place.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(why) = folder.and_then(|()| std::fs::write(place, text)) {
        warn_once!("The settings cannot be kept in {}: {why}", place.display());
    }
}

/// The name under which the browser keeps it.
#[cfg(target_arch = "wasm32")]
pub fn place_of(name: &str) -> Option<PathBuf> {
    let name = name.split('.').next()?;
    Some(format!("snowfear-{name}").into())
}

#[cfg(target_arch = "wasm32")]
pub fn read(place: &PathBuf) -> Option<String> {
    crate::legacy::store()?.get_item(place.to_str()?).ok()?
}

#[cfg(target_arch = "wasm32")]
pub fn write(place: &PathBuf, text: &str) {
    if let (Some(store), Some(key)) = (crate::legacy::store(), place.to_str()) {
        // A browser that keeps nothing is as loud as ever the next time.
        let _ = store.set_item(key, text);
    }
}

/// M works everywhere, also while a page is open.
pub fn mute(keys: Res<ButtonInput<KeyCode>>, mut volume: ResMut<Volume>) {
    if keys.just_pressed(KeyCode::KeyM) {
        volume.mute();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file of its own for each test. It goes away with it.
    struct Kept(PathBuf);

    impl Kept {
        fn new(name: &str) -> Self {
            let folder = format!("snowfear-{name}-{}", std::process::id());
            Self(std::env::temp_dir().join(folder).join("sound.txt"))
        }

        fn open(&self, handed: Option<&str>, follows: bool) -> [u8; 5] {
            Volume::open(Some(self.0.clone()), handed, follows).steps
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    #[test]
    fn what_is_set_is_still_there_the_next_time() {
        let kept = Kept::new("next-time");
        let mut volume = Volume::open(Some(kept.0.clone()), None, false);
        assert!(Dial::ALL.iter().all(|dial| volume.gain(*dial) == 1.0));
        volume.set(Dial::All, 3);
        volume.set(Dial::Weather, 0);
        volume.mute();
        let mut volume = Volume::open(Some(kept.0.clone()), None, false);
        assert_eq!(volume.steps, [0, 7, 7, 0, 7]);
        volume.mute();
        volume.shake(false);
        assert_eq!(kept.open(None, false), [3, 7, 7, 0, 7]);
        assert!(!Volume::open(Some(kept.0.clone()), None, false).shakes);
    }

    #[test]
    fn a_file_from_before_the_picture_could_be_still_keeps_its_loudness() {
        let kept = Kept::new("older");
        std::fs::create_dir_all(kept.0.parent().unwrap()).unwrap();
        std::fs::write(&kept.0, "1 3 7 2 0 7 3").unwrap();
        let volume = Volume::open(Some(kept.0.clone()), None, false);
        assert_eq!((volume.steps, volume.shakes), ([3, 7, 2, 0, 7], true));
    }

    #[test]
    fn a_broken_file_does_no_harm() {
        let kept = Kept::new("broken");
        std::fs::create_dir_all(kept.0.parent().unwrap()).unwrap();
        for nonsense in [
            "",
            "1 2 3",
            "1 7 7 7 7 7 11",
            "1 7 7 7 7 7 0",
            "2 1 1 1 1 1 1",
            "1 1 1 1 1 1 1 1",
            "2 1 1 1 1 1 1 2",
            "\0",
        ] {
            std::fs::write(&kept.0, nonsense).unwrap();
            assert_eq!(kept.open(None, false), [7; 5], "{nonsense:?}");
        }
        // A folder can neither be read nor written like a file.
        let folder = kept.0.parent().map(Into::into);
        let mut volume = Volume::open(folder, None, false);
        volume.set(Dial::Train, 2);
        assert_eq!(volume.step(Dial::Train), 2);
    }

    #[test]
    fn only_an_update_changes_what_is_kept_from_outside() {
        let kept = Kept::new("handed");
        Volume::open(Some(kept.0.clone()), None, false).set(Dial::Train, 2);
        let mut quiet = Volume::open(Some(kept.0.clone()), Some("off"), false);
        assert_eq!(quiet.step(Dial::All), 0);
        quiet.set(Dial::Fights, 9);
        assert_eq!(kept.open(None, false), [7, 7, 2, 7, 7]);
        assert_eq!(kept.open(Some("low"), true), [4, 7, 2, 7, 7]);
        assert_eq!(kept.open(None, false), [4, 7, 2, 7, 7]);
        let newer = Volume::default().write();
        assert_eq!(kept.open(Some(&newer), true), [7; 5]);
    }
}
