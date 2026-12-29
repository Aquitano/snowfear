//! The recordings. `assets/sound/list.json` says which of them belong to which sound.

use bevy::{platform::collections::HashMap, prelude::*};
use claxon::FlacReader;
use serde::Deserialize;

use super::Cue;
use crate::volume::Dial;

/// Samples per second of every recording.
pub const RATE: u32 = 32_000;

const LIST: &str = "list.json";

/// Name and content of the list and of everything it names.
static FILES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/sound.rs"));

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Sound {
    Bed(Bed),
    Cue(Cue),
    Joint(Room),
    Halt,
    Depart,
    TunnelMouth,
    Creak,
    Pipe,
    Ember,
    SnowStep,
    FloorStep,
    Heartbeat,
    Shiver,
    FarIce,
    Strain,
    StrangerStep,
    /// The same recordings as `FloorStep`, but it belongs to what is dangerous.
    StrangerFloorStep,
    StrangerLurks,
    StrangerNotices,
    StrangerReaches,
}

impl Sound {
    /// The row on the page of the sound that it belongs to.
    pub fn dial(self) -> Dial {
        match self {
            Sound::Bed(bed) => match bed {
                Bed::Rasp | Bed::Flare => Dial::Fights,
                Bed::Rumble
                | Bed::Wheels
                | Bed::Tunnel
                | Bed::Brakes
                | Bed::Steam
                | Bed::Fire
                | Bed::Beside => Dial::Train,
                Bed::Wind | Bed::FarWind | Bed::MuffledWind | Bed::Howl => Dial::Weather,
            },
            Sound::Cue(cue) => match cue {
                // Blows, whatever they land on, and everything that is out to get somebody.
                Cue::Swing
                | Cue::Hit
                | Cue::HitsCoal
                | Cue::HitsWood
                | Cue::HitsIron
                | Cue::Breaks
                | Cue::Shot(_)
                | Cue::Loads
                | Cue::Loaded
                | Cue::Clicks
                | Cue::Flesh
                | Cue::Dashes
                | Cue::Leaps
                | Cue::Lands
                | Cue::FlareLit
                | Cue::DoorGives
                | Cue::GlassBreaks
                | Cue::Grabbed
                | Cue::Collapse
                | Cue::Roars
                | Cue::StrangerFalls
                | Cue::CopyBurns
                | Cue::CopyRises
                | Cue::LostBelonging
                | Cue::Knocks
                | Cue::ScrapesGlass
                | Cue::FrameRattles
                | Cue::LampPasses
                | Cue::ThroatOpens
                | Cue::RiderBreathes
                | Cue::RiderBurns
                | Cue::RiderFalls
                | Cue::NeedleFalls
                | Cue::ColdFireBreaks
                | Cue::Counts => Dial::Fights,
                // This one and the other one, and the machines at the stops.
                Cue::Stoked
                | Cue::FireFlares
                | Cue::FireOut
                | Cue::LampsCatch
                | Cue::CarOpens
                | Cue::WheelTurns
                | Cue::LiftBell
                | Cue::ValveOpens
                | Cue::BoilerWarns
                | Cue::BoilerVents
                | Cue::BoilerBursts
                | Cue::Alarm
                | Cue::PowerDies
                | Cue::Winch
                | Cue::HornFar
                | Cue::HornNear
                | Cue::Horn
                | Cue::Whistle
                | Cue::Uncoupled
                | Cue::RadioSpeaks
                | Cue::Lurch => Dial::Train,
                // Ice, and what the cold does.
                Cue::IceBreaks | Cue::IceCracks | Cue::IceGives | Cue::IceGoes | Cue::Ticks => {
                    Dial::Weather
                }
                Cue::MenuOpen
                | Cue::MenuMove
                | Cue::MenuConfirm
                | Cue::MenuRefuse
                | Cue::MenuClose
                | Cue::Chalk
                | Cue::DroppedIn
                | Cue::Boom
                | Cue::Part(_)
                | Cue::Built
                | Cue::Bagged(_)
                | Cue::Stowed(_)
                | Cue::Emptied
                | Cue::RadiatorFills
                | Cue::Rests
                | Cue::Stamps
                | Cue::StepOut
                | Cue::StepIn
                | Cue::LookAt
                | Cue::Found
                | Cue::PickUp
                | Cue::Drop
                | Cue::Taken
                | Cue::EmberTaken
                | Cue::LevelUp => Dial::Small,
            },
            Sound::StrangerStep
            | Sound::StrangerFloorStep
            | Sound::StrangerLurks
            | Sound::StrangerNotices
            | Sound::StrangerReaches => Dial::Fights,
            Sound::Joint(_)
            | Sound::Halt
            | Sound::Depart
            | Sound::TunnelMouth
            | Sound::Creak
            | Sound::Pipe
            | Sound::Ember => Dial::Train,
            Sound::FarIce | Sound::Heartbeat | Sound::Shiver => Dial::Weather,
            Sound::SnowStep | Sound::FloorStep | Sound::Strain => Dial::Small,
        }
    }
}

/// What sounds all the time and only gets louder or quieter.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Bed {
    Rumble,
    Wheels,
    Tunnel,
    Brakes,
    Steam,
    Fire,
    Flare,
    Wind,
    /// Heard on the other side, so the wind is as wide as the land.
    FarWind,
    MuffledWind,
    Howl,
    Rasp,
    /// The other train while it runs alongside.
    Beside,
}

/// Where a rail joint is heard from.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Deserialize)]
pub enum Room {
    Car,
    Open,
    Tunnel,
}

/// One recording, by its place in `FILES`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Clip(usize);

impl Clip {
    /// All of them. Those that run on come first, since they start by themselves as soon as they
    /// are ready, and the others can also be decoded when they are needed.
    pub fn all() -> impl Iterator<Item = Clip> {
        let having = |runs_on: bool| {
            (0..FILES.len())
                .filter(move |&at| FILES[at].0 != LIST && FILES[at].0.contains("_loop") == runs_on)
                .map(Clip)
        };
        having(true).chain(having(false))
    }

    fn named(name: &str) -> Option<Self> {
        FILES.iter().position(|(file, _)| *file == name).map(Clip)
    }

    /// The samples. A broken file is silent.
    pub fn decode(self) -> Vec<f32> {
        let (name, file) = FILES[self.0];
        FlacReader::new(file)
            .and_then(|mut reader| {
                let samples = reader.samples();
                samples
                    .map(|sample| sample.map(|sample| sample as f32 / 32_768.0))
                    .collect()
            })
            .unwrap_or_else(|error| {
                error!("{name} cannot be played: {error}");
                Vec::new()
            })
    }
}

#[derive(Deserialize)]
struct List {
    sounds: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    sound: Sound,
    files: Vec<String>,
    volume: f32,
}

/// The versions of one sound.
struct Takes {
    clips: Vec<Clip>,
    volume: f32,
    last: usize,
}

pub struct Library(HashMap<Sound, Takes>);

impl Default for Library {
    fn default() -> Self {
        let list = Clip::named(LIST).map_or(&[][..], |Clip(at)| FILES[at].1);
        let sounds = serde_json::from_slice(list).map_or_else(
            |error| {
                error!("The list of sounds cannot be read: {error}");
                Vec::new()
            },
            |list: List| list.sounds,
        );
        let takes = sounds.into_iter().map(|entry| {
            let clips = entry.files.iter().filter_map(|name| Clip::named(name));
            let takes = Takes {
                clips: clips.collect(),
                volume: entry.volume,
                last: 0,
            };
            (entry.sound, takes)
        });
        Self(takes.collect())
    }
}

impl Library {
    /// One of its versions, but never the same twice in a row, and how loud to play it.
    pub fn pick(&mut self, sound: Sound, rng: &mut fastrand::Rng) -> Option<(Clip, f32)> {
        let takes = self.0.get_mut(&sound)?;
        let others = takes.clips.len().saturating_sub(1);
        if others > 0 {
            takes.last = (takes.last + 1 + rng.usize(..others)) % takes.clips.len();
        }
        Some((*takes.clips.get(takes.last)?, takes.volume))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_in_the_list_can_be_played() {
        let list = Clip::named(LIST).map(|Clip(at)| FILES[at].1);
        let list: List = serde_json::from_slice(list.expect("a list")).expect("known sounds");
        for entry in list.sounds {
            assert!(!entry.files.is_empty(), "{:?} has no file", entry.sound);
            for name in &entry.files {
                let clip = Clip::named(name).unwrap_or_else(|| panic!("{name} is missing"));
                let info = FlacReader::new(FILES[clip.0].1)
                    .expect("a FLAC file")
                    .streaminfo();
                assert_eq!((info.sample_rate, info.channels), (RATE, 1), "{name}");
                assert_eq!(clip.decode().len() as u64, info.samples.unwrap(), "{name}");
            }
        }
    }

    #[test]
    fn no_version_comes_twice_in_a_row() {
        let (mut library, mut rng) = (Library::default(), fastrand::Rng::with_seed(1));
        let mut picks = (0..60).map(|_| library.pick(Sound::Cue(Cue::Boom), &mut rng).unwrap().0);
        let mut last = picks.next().unwrap();
        let mut heard = std::collections::HashSet::from([last]);
        for clip in picks {
            assert_ne!(clip, last);
            heard.insert(clip);
            last = clip;
        }
        assert_eq!(heard.len(), 3);
    }
}
