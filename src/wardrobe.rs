//! Who the players are this time. A look changes nothing but the picture.

use crate::dice::Dice;
use bevy::prelude::*;

use crate::run::SEATS;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Skin {
    Lineman,
    Officer,
    Trapper,
    Welder,
    Student,
    Hunter,
    Miner,
    Hiker,
    Drifter,
    // The place in this list is what is saved, so new ones come last.
    Fisher,
    Diver,
    Nurse,
    Conductor,
}

impl Skin {
    pub const ALL: [Skin; 13] = [
        Skin::Lineman,
        Skin::Officer,
        Skin::Trapper,
        Skin::Welder,
        Skin::Student,
        Skin::Hunter,
        Skin::Miner,
        Skin::Hiker,
        Skin::Drifter,
        Skin::Fisher,
        Skin::Diver,
        Skin::Nurse,
        Skin::Conductor,
    ];

    /// What the others call them, behind "the".
    pub fn name(self) -> &'static str {
        match self {
            Skin::Lineman => "lineman",
            Skin::Officer => "officer",
            Skin::Trapper => "trapper",
            Skin::Welder => "welder",
            Skin::Student => "student",
            Skin::Hunter => "hunter",
            Skin::Miner => "miner",
            Skin::Hiker => "hiker",
            Skin::Drifter => "drifter",
            Skin::Fisher => "fisher",
            Skin::Diver => "diver",
            Skin::Nurse => "nurse",
            Skin::Conductor => "conductor",
        }
    }
}

/// Remembers who was there last, so that somebody else comes next.
#[derive(Resource, Default)]
pub struct Wardrobe {
    worn: Option<Skin>,
    reserved: [Option<Skin>; SEATS],
}

impl Wardrobe {
    /// When another guest arrives, deal only the empty places. A new round deals everybody anew.
    pub fn keeping(reserved: [Option<Skin>; SEATS]) -> Self {
        Self {
            reserved,
            ..default()
        }
    }

    /// Somebody for each seat, and who drives the other train. That one is whoever played last, if
    /// anybody did. `people` are those who have been drawn. If they are too few, somebody comes twice.
    pub fn deal(
        &mut self,
        seed: u64,
        driver: Option<Skin>,
        people: &[Skin],
    ) -> ([Skin; SEATS], Skin) {
        let mut free = people.to_vec();
        fastrand::Rng::with_seed(seed).mix(&mut free);
        let reserved = std::mem::take(&mut self.reserved);
        free.retain(|skin| !reserved.contains(&Some(*skin)));
        // Who has not been there yet comes first.
        free.sort_by_key(|skin| (Some(*skin) == driver, Some(*skin) == self.worn));
        let mine = reserved[0]
            .or_else(|| free.first().copied())
            .unwrap_or(Skin::Lineman);
        let driver = driver
            .or_else(|| free.iter().copied().find(|skin| *skin != mine))
            .unwrap_or(mine);
        self.worn = Some(mine);
        free.retain(|skin| ![mine, driver].contains(skin));
        let mut others = free.into_iter();
        let crew = std::array::from_fn(|who| match who {
            0 => mine,
            _ => reserved[who].or_else(|| others.next()).unwrap_or(mine),
        });
        (crew, driver)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_meets_themselves_or_comes_twice_in_a_row() {
        let mut wardrobe = Wardrobe::default();
        let mut before = None;
        for seed in 0..200 {
            let (crew, other) = wardrobe.deal(seed, before, &Skin::ALL);
            let mine = crew[0];
            let all = [crew.as_slice(), &[other]].concat();
            let twice = (1..all.len()).any(|index| all[..index].contains(&all[index]));
            assert!(!twice, "{all:?}");
            assert!(before.is_none_or(|driver| driver == other && driver != mine));
            before = Some(mine);
        }
    }

    #[test]
    fn a_run_only_takes_people_who_have_been_drawn() {
        let mut wardrobe = Wardrobe::default();
        for seed in 0..20 {
            let few = [Skin::Lineman, Skin::Miner];
            let ([mine, ..], other) = wardrobe.deal(seed, None, &few);
            assert!(few.contains(&mine) && few.contains(&other) && mine != other);
            let alone = wardrobe.deal(seed, Some(Skin::Lineman), &[Skin::Lineman]);
            assert_eq!(alone, ([Skin::Lineman; SEATS], Skin::Lineman));
        }
    }
}
