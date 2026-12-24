//! What the player can learn: skills, drawings of things to make, and plans for the train.

use crate::{
    arms::{Gun, Part},
    art::{Look, icons::Icon},
    run::Run,
    train::{Cost, Kind},
};

/// Something that changes the body or the hands. Some can be learnt more than once.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Perk {
    Skin,
    Legs,
    Coat,
    Pockets,
    Stoker,
    Hands,
    Butcher,
    Blood,
    Fingers,
    Slip,
    Magnet,
    Heart,
    Nerves,
    Hoarder,
}

impl Perk {
    pub const ALL: [Perk; 14] = [
        Perk::Skin,
        Perk::Legs,
        Perk::Coat,
        Perk::Pockets,
        Perk::Stoker,
        Perk::Hands,
        Perk::Butcher,
        Perk::Blood,
        Perk::Fingers,
        Perk::Slip,
        Perk::Magnet,
        Perk::Heart,
        Perk::Nerves,
        Perk::Hoarder,
    ];

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Perk::Skin => ("Thick skin", "You hold 25 more warmth."),
            Perk::Legs => ("Long legs", "You walk faster."),
            Perk::Coat => ("Fur lining", "You lose a third less warmth outside."),
            Perk::Pockets => ("Deep pockets", "Your bag holds six more things."),
            Perk::Stoker => ("Stoker", "Every piece of coal burns hotter."),
            Perk::Hands => ("Heavy hands", "The bar hits 50% harder."),
            Perk::Butcher => ("Butcher", "What you kill drops twice as much."),
            Perk::Blood => ("Warm blood", "Each kill gives 6 warmth."),
            Perk::Fingers => ("Quick fingers", "You load and shoot faster."),
            Perk::Slip => ("Slip through", "You dash farther and hurt them."),
            Perk::Magnet => ("Greed", "Things come to you from far away."),
            Perk::Heart => ("Second heart", "You survive your first death."),
            Perk::Nerves => ("Cold nerves", "Every third shot does triple harm."),
            Perk::Hoarder => ("Scavenger", "Heaps and trees give one more piece."),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Perk::Skin => Icon::ThickSkin,
            Perk::Legs => Icon::LongLegs,
            Perk::Coat => Icon::FurLining,
            Perk::Pockets => Icon::DeepPockets,
            Perk::Stoker => Icon::Stoker,
            Perk::Hands => Icon::HeavyHands,
            Perk::Butcher => Icon::Butcher,
            Perk::Blood => Icon::WarmBlood,
            Perk::Fingers => Icon::QuickFingers,
            Perk::Slip => Icon::SlipThrough,
            Perk::Magnet => Icon::Greed,
            Perk::Heart => Icon::SecondHeart,
            Perk::Nerves => Icon::ColdNerves,
            Perk::Hoarder => Icon::Scavenger,
        }
    }

    fn most(self) -> usize {
        match self {
            Perk::Skin | Perk::Legs | Perk::Pockets | Perk::Hands | Perk::Hoarder => 3,
            Perk::Stoker | Perk::Fingers | Perk::Coat => 2,
            _ => 1,
        }
    }
}

/// Something that is made on a bench.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Recipe {
    Nailer,
    Scattergun,
    Longarm,
    Organ,
    Edge,
    Flares,
    Drum,
    Barrel,
    Hot,
    Spike,
    Coat,
    Stove,
    /// A tin of embers for the pocket.
    Tin,
}

const fn cost(wood: u32, scrap: u32) -> Cost {
    Cost { wood, scrap }
}

impl Recipe {
    pub const ALL: [Recipe; 13] = [
        Recipe::Nailer,
        Recipe::Scattergun,
        Recipe::Longarm,
        Recipe::Organ,
        Recipe::Edge,
        Recipe::Flares,
        Recipe::Drum,
        Recipe::Barrel,
        Recipe::Hot,
        Recipe::Spike,
        Recipe::Coat,
        Recipe::Stove,
        Recipe::Tin,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Recipe::Nailer => "Nailer",
            Recipe::Scattergun => "Scattergun",
            Recipe::Longarm => "Longarm",
            Recipe::Organ => "Organ gun",
            Recipe::Edge => "Sharp bar",
            Recipe::Flares => "Three flares",
            Recipe::Drum => "Drum",
            Recipe::Barrel => "Long barrel",
            Recipe::Hot => "Hot rounds",
            Recipe::Spike => "Bayonet",
            Recipe::Coat => "Fur coat",
            Recipe::Stove => "Better stove",
            Recipe::Tin => "Ember tin",
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Recipe::Nailer => "Your first gun. Fires rivets.",
            Recipe::Scattergun => "Two barrels. Throws them off their feet.",
            Recipe::Longarm => "Slow. Goes through everything in a line.",
            Recipe::Organ => "Hold the button down. Eats rounds.",
            Recipe::Edge => "The bar cuts deeper.",
            Recipe::Flares => "Throw one. Nothing comes near while it burns.",
            Recipe::Drum => "Fits one gun. It holds twice as many.",
            Recipe::Barrel => "Fits one gun. It hits harder and farther.",
            Recipe::Hot => "Fits one gun. What it hits keeps burning.",
            Recipe::Spike => "Fits one gun. With it the bar hits far harder.",
            Recipe::Coat => "You last a third longer outside.",
            Recipe::Stove => "Warms you twice as fast and holds more coal.",
            Recipe::Tin => "Halves the cold for your first 25 seconds outside. The stove fills it.",
        }
    }

    pub fn cost(self) -> Cost {
        match self {
            Recipe::Nailer => cost(2, 4),
            Recipe::Scattergun => cost(5, 8),
            Recipe::Longarm => cost(6, 9),
            Recipe::Organ => cost(4, 20),
            Recipe::Edge => cost(1, 4),
            Recipe::Flares => cost(1, 2),
            Recipe::Drum => cost(2, 8),
            Recipe::Barrel => cost(0, 10),
            Recipe::Hot => cost(4, 10),
            Recipe::Spike => cost(2, 8),
            Recipe::Coat => cost(6, 3),
            Recipe::Stove => cost(3, 12),
            Recipe::Tin => cost(1, 5),
        }
    }

    /// The bench it is made on.
    pub fn bench(self) -> Kind {
        match self {
            Recipe::Drum | Recipe::Barrel | Recipe::Hot | Recipe::Spike => Kind::Stand,
            _ => Kind::Workbench,
        }
    }

    pub fn gun(self) -> Option<Gun> {
        match self {
            Recipe::Nailer => Some(Gun::Nailer),
            Recipe::Scattergun => Some(Gun::Scattergun),
            Recipe::Longarm => Some(Gun::Longarm),
            Recipe::Organ => Some(Gun::Organ),
            _ => None,
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Recipe::Nailer => Icon::Nailer,
            Recipe::Scattergun => Icon::Scattergun,
            Recipe::Longarm => Icon::Longarm,
            Recipe::Organ => Icon::Organ,
            Recipe::Edge => Icon::SharpBar,
            Recipe::Flares => Icon::Flare,
            Recipe::Drum => Icon::Drum,
            Recipe::Barrel => Icon::Barrel,
            Recipe::Hot => Icon::Hot,
            Recipe::Spike => Icon::Spike,
            Recipe::Coat => Icon::FurCoat,
            Recipe::Stove => Icon::BetterStove,
            Recipe::Tin => Icon::Tin,
        }
    }

    /// What lies there when somebody finds one.
    pub fn look(self) -> Look {
        match self {
            Recipe::Nailer | Recipe::Scattergun | Recipe::Longarm | Recipe::Organ => {
                self.gun().map_or(Look::Part, Look::Gun)
            }
            Recipe::Edge => Look::Bar,
            Recipe::Flares => Look::FlareStick,
            Recipe::Coat => Look::Coat,
            Recipe::Stove => Look::Stove,
            Recipe::Tin => Look::Tin,
            Recipe::Drum | Recipe::Barrel | Recipe::Hot | Recipe::Spike => {
                self.part().map_or(Look::Part, Look::Fitting)
            }
        }
    }

    pub fn part(self) -> Option<Part> {
        match self {
            Recipe::Drum => Some(Part::Drum),
            Recipe::Barrel => Some(Part::Barrel),
            Recipe::Hot => Some(Part::Hot),
            Recipe::Spike => Some(Part::Spike),
            _ => None,
        }
    }

    pub fn can_be_repeated(self) -> bool {
        self == Recipe::Flares || self.part().is_some()
    }
}

/// One of three things to choose from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    Perk(Perk),
    Recipe(Recipe),
    Plan(Kind),
}

impl Card {
    pub fn kind(self) -> &'static str {
        match self {
            Card::Perk(_) => "skill",
            Card::Recipe(_) => "drawing",
            Card::Plan(_) => "plan",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Card::Perk(perk) => perk.words().0,
            Card::Recipe(recipe) => recipe.name(),
            Card::Plan(kind) => kind.make().title,
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Card::Perk(perk) => perk.words().1,
            Card::Recipe(recipe) => recipe.about(),
            Card::Plan(kind) => kind.make().about,
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Card::Perk(perk) => perk.icon(),
            Card::Recipe(recipe) => recipe.icon(),
            Card::Plan(kind) => kind.icon(),
        }
    }
}

impl Run {
    /// Whether making another one is good for anything.
    pub fn can_use(&self, recipe: Recipe) -> bool {
        match recipe.part() {
            Some(part) => self.count_part(part) < self.me.guns.len(),
            None => !self.has_made(recipe),
        }
    }

    /// Drawings that have not turned up yet.
    pub fn unknown_recipes(&self) -> Vec<Recipe> {
        let is_open = |recipe: &Recipe| !self.known.contains(recipe) && *recipe != Recipe::Flares;
        Recipe::ALL.into_iter().filter(is_open).collect()
    }

    pub fn deal_cards(&mut self) {
        let mut skills: Vec<Card> = Perk::ALL
            .into_iter()
            .filter(|perk| self.count(*perk) < perk.most())
            .map(Card::Perk)
            .collect();
        let mut works: Vec<Card> = self
            .unknown_recipes()
            .into_iter()
            .map(Card::Recipe)
            .collect();
        if !self.plans.contains(&Kind::Watchdog) {
            works.push(Card::Plan(Kind::Watchdog));
        }
        self.rng.shuffle(&mut skills);
        self.rng.shuffle(&mut works);
        // Always something for the body, and mostly something for the bench.
        let mut cards: Vec<Card> = skills.iter().copied().take(2).collect();
        cards.extend(works.first().or(skills.get(2)));
        self.rng.shuffle(&mut cards);
        self.cards = cards;
    }

    pub fn learn(&mut self, card: Card) {
        match card {
            Card::Perk(perk) => {
                self.perks.push(perk);
                if perk == Perk::Skin {
                    self.warm(25.0);
                }
            }
            Card::Recipe(recipe) => self.known.push(recipe),
            Card::Plan(kind) => {
                self.plan(kind);
            }
        }
        self.lessons = self.lessons.saturating_sub(1);
        self.cards.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legacy::Legacy;

    #[test]
    fn there_are_always_three_different_cards() {
        let mut run = Run::new(4, Legacy::default());
        for _ in 0..24 {
            run.lessons = 1;
            run.deal_cards();
            assert_eq!(run.cards.len(), 3);
            for (index, card) in run.cards.iter().enumerate() {
                assert!(!run.cards[..index].contains(card));
            }
            let card = run.cards[run.rng.usize(0..3)];
            run.learn(card);
            assert_eq!(run.lessons, 0);
        }
    }
}
