//! The station master's stamp book. The printed place names can change
//! without invalidating the short keys saved in the local trophy file.

use crate::stops::{Land, Stop};

pub struct Stamp {
    pub stop: Stop,
    pub key: &'static str,
    pub detail: &'static str,
}

const fn stamp(stop: Stop, key: &'static str, detail: &'static str) -> Stamp {
    Stamp { stop, key, detail }
}

use Stop::*;
pub const STAMPS: &[Stamp] = &[
    stamp(Halt, "kiln", "Small boots dried on the lip of the kiln."),
    stamp(
        ColdStore,
        "thaw",
        "The first clear pipe fed the public baths.",
    ),
    stamp(Yard, "rolling", "A row of spoons went through the rollers."),
    stamp(
        Signals,
        "switches",
        "One green lens is cut from a wine bottle.",
    ),
    stamp(Pit, "pit", "The cage came up with a pot of tea, still hot."),
    stamp(Village, "sap", "The ladder grew into the bark years ago."),
    stamp(
        Glasshouse,
        "nursery",
        "Someone wrote a name on every seed tin.",
    ),
    stamp(Timber, "mill", "A new oak spoke holds the old wheel true."),
    stamp(Lake, "ferry", "Two tickets. Both for the return crossing."),
    stamp(
        Camp,
        "airlift",
        "Last cargo on the manifest, a crate of pears.",
    ),
    stamp(
        Post,
        "mooring",
        "A wedding dress became the first parachute.",
    ),
    stamp(
        Express,
        "airmail",
        "Every letter in the sack is for the same house.",
    ),
    stamp(
        Parking,
        "terminus",
        "Fresh chalk gives a time for the next train.",
    ),
    stamp(
        Boulevard,
        "lux",
        "The film runs backwards on alternate nights.",
    ),
    stamp(
        TowerBlock,
        "market",
        "Here a hot drink cost a single brass button.",
    ),
    stamp(
        IceShelf,
        "ivory",
        "A climber carved steps in the longest tooth.",
    ),
    stamp(
        Caravan,
        "ribs",
        "The rib bones still carry traces of blue paint.",
    ),
    stamp(
        DrillCamp,
        "auger",
        "They stopped when the drill came up warm.",
    ),
    stamp(Laboratory, "sun", "One planet is a polished wooden bead."),
    stamp(Array, "dish", "At dusk they picked up their own voices."),
    stamp(Ward, "sleep", "Paper stars cover the glass above each bed."),
];

pub fn page(land: Land) -> impl Iterator<Item = &'static Stamp> {
    STAMPS.iter().filter(move |s| s.stop.land() == land)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stops::districts;

    #[test]
    fn every_case_has_one_collectible_and_one_stable_key() {
        for stop in Stop::ALL {
            let stamps = STAMPS.iter().filter(|s| s.stop == stop).count();
            assert_eq!(
                stamps,
                usize::from(districts::name(stop).is_some()),
                "{stop:?}"
            );
        }
        for item in STAMPS {
            assert_eq!(STAMPS.iter().filter(|s| s.key == item.key).count(), 1);
            assert!(item.key.bytes().all(|c| c.is_ascii_lowercase()));
        }
    }
}
