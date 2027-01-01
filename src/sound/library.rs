//! The recordings. `assets/sound/list.json` says which of them belong to which sound.

use bevy::prelude::*;
use serde::Deserialize;

use super::Cue;
use crate::volume::Dial;

/// Name and content of the list and of everything it names.
pub static FILES: kit_sound::Files = include!(concat!(env!("OUT_DIR"), "/sound.rs"));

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

/// Which recordings belong to each sound.
#[derive(Deref, DerefMut)]
pub struct Library(kit_sound::Library<Sound>);

impl Default for Library {
    fn default() -> Self {
        Self(kit_sound::Library::of(FILES))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_in_the_list_can_be_played() {
        let problems = kit_sound::Library::<Sound>::problems(FILES);
        assert!(problems.is_empty(), "{problems:#?}");
    }
}
