//! Who the players are this time. A look changes nothing but the picture.

use bevy::prelude::*;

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
}

impl Skin {
    pub const ALL: [Skin; 9] = [
        Skin::Lineman,
        Skin::Officer,
        Skin::Trapper,
        Skin::Welder,
        Skin::Student,
        Skin::Hunter,
        Skin::Miner,
        Skin::Hiker,
        Skin::Drifter,
    ];
}

/// Remembers who was there last, so that somebody else comes next.
#[derive(Resource, Default)]
pub struct Wardrobe {
    worn: Option<Skin>,
}

impl Wardrobe {
    /// Who plays, and who drives the other train. That one is whoever played last, if anybody did.
    /// `people` are those who have been drawn. If they are too few, somebody comes twice.
    pub fn deal(&mut self, seed: u64, driver: Option<Skin>, people: &[Skin]) -> [Skin; 2] {
        let mut free = people.to_vec();
        fastrand::Rng::with_seed(seed).shuffle(&mut free);
        // Who has not been there yet comes first.
        free.sort_by_key(|skin| (Some(*skin) == driver, Some(*skin) == self.worn));
        let mine = free.first().copied().unwrap_or(Skin::Lineman);
        let other = driver.or(free.get(1).copied()).unwrap_or(mine);
        self.worn = Some(mine);
        [mine, other]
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
            let [mine, other] = wardrobe.deal(seed, before, &Skin::ALL);
            assert_ne!(mine, other);
            assert!(before.is_none_or(|driver| driver == other && driver != mine));
            before = Some(mine);
        }
    }

    #[test]
    fn a_run_only_takes_people_who_have_been_drawn() {
        let mut wardrobe = Wardrobe::default();
        for seed in 0..20 {
            let few = [Skin::Lineman, Skin::Miner];
            let [mine, other] = wardrobe.deal(seed, None, &few);
            assert!(few.contains(&mine) && few.contains(&other) && mine != other);
            let alone = wardrobe.deal(seed, Some(Skin::Lineman), &[Skin::Lineman]);
            assert_eq!(alone, [Skin::Lineman; 2]);
        }
    }
}
