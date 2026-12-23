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
    worn: Vec<Skin>,
}

impl Wardrobe {
    /// A different look for each player, and none from the time before as long as there are enough.
    pub fn deal(&mut self, seed: u64, players: usize) -> Vec<Skin> {
        let mut free: Vec<Skin> = Skin::ALL
            .into_iter()
            .filter(|skin| !self.worn.contains(skin))
            .collect();
        if free.len() < players {
            free = Skin::ALL.to_vec();
        }
        fastrand::Rng::with_seed(seed).shuffle(&mut free);
        free.truncate(players);
        self.worn = free.clone();
        free
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_looks_like_the_other_one_or_like_anybody_from_the_run_before() {
        let mut wardrobe = Wardrobe::default();
        let mut seen = wardrobe.deal(0, 2);
        for seed in 1..200 {
            let before = wardrobe.worn.clone();
            let dealt = wardrobe.deal(seed, 2);
            assert_ne!(dealt[0], dealt[1]);
            assert!(dealt.iter().all(|skin| !before.contains(skin)));
            seen.extend(dealt);
        }
        assert!(Skin::ALL.iter().all(|skin| seen.contains(skin)));
    }
}
