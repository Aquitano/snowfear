//! The land in which a round begins, and what that changes for all of it: with how much one sets off,
//! what the heaps have more or less of, and which gun turns up first.

use crate::{
    learn::Recipe,
    run::Loot,
    stops::{Land, Stop},
};

impl Land {
    /// The first stop, coal, wood and scrap to begin with, what heaps have more and less of, and the gun.
    fn beginning(self) -> (Stop, [u32; 3], [Loot; 2], Recipe) {
        use Loot::{Coal, Scrap, Wood};
        match self {
            Land::Woods => (Stop::Timber, [8, 10, 2], [Wood, Scrap], Recipe::Scattergun),
            Land::Works => (Stop::Halt, [12, 2, 4], [Coal, Wood], Recipe::Longarm),
            Land::Waste => (Stop::Post, [8, 2, 8], [Scrap, Wood], Recipe::Longarm),
            Land::City => (
                Stop::Boulevard,
                [6, 4, 8],
                [Scrap, Coal],
                Recipe::Scattergun,
            ),
            Land::Ice => (Stop::Caravan, [14, 4, 2], [Coal, Scrap], Recipe::Organ),
            Land::Institute => (Stop::Laboratory, [6, 8, 4], [Wood, Coal], Recipe::Organ),
        }
    }

    pub fn first_stop(self) -> Stop {
        self.beginning().0
    }

    /// Coal, wood and scrap.
    pub fn stores(self) -> [u32; 3] {
        self.beginning().1
    }

    /// How many pieces more or fewer a heap of this has.
    pub fn luck_with(self, loot: Loot) -> i32 {
        let [more, fewer] = self.beginning().2;
        i32::from(loot == more) - i32::from(loot == fewer)
    }

    pub fn gun(self) -> Recipe {
        self.beginning().3
    }

    /// Everything about it that one should know before one chooses it.
    pub fn promises(self) -> [String; 4] {
        let name = |loot| match loot {
            Loot::Coal => "coal",
            Loot::Wood => "wood",
            _ => "scrap",
        };
        let (stop, [coal, wood, scrap], [more, fewer], gun) = self.beginning();
        [
            format!("Start: {coal} coal, {wood} wood, {scrap} scrap."),
            format!("Finds: more {}, less {}.", name(more), name(fewer)),
            format!("Gun you find most: {}.", gun.name()),
            format!("First stop: {}.", stop.name()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_land_begins_at_home_and_is_worth_choosing() {
        for land in Land::ALL {
            let first = land.first_stop();
            assert_eq!(first.land(), land);
            assert!(Stop::ROUTE.contains(&first));
            let luck =
                |land: Land| [Loot::Coal, Loot::Wood, Loot::Scrap].map(|it| land.luck_with(it));
            let others = Land::ALL.into_iter().filter(|other| *other != land);
            assert!(others.into_iter().all(|other| luck(other) != luck(land)));
        }
    }
}
