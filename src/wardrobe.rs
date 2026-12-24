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
    pub fn deal(&mut self, seed: u64, driver: Option<Skin>) -> [Skin; 2] {
        let mut rng = fastrand::Rng::with_seed(seed);
        let mut free = Skin::ALL.to_vec();
        free.retain(|skin| Some(*skin) != self.worn && Some(*skin) != driver);
        rng.shuffle(&mut free);
        let dealt = [free[0], driver.unwrap_or(free[1])];
        self.worn = Some(dealt[0]);
        dealt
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
            let [mine, other] = wardrobe.deal(seed, before);
            assert_ne!(mine, other);
            assert!(before.is_none_or(|driver| driver == other && driver != mine));
            before = Some(mine);
        }
    }
}
