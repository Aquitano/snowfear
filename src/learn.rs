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
    Nerves,
    Hoarder,
}

impl Perk {
    pub const ALL: [Perk; 13] = [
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
    /// A few rounds, made by hand.
    Rivets,
    /// It ticks beside what should not be there. Out of the station.
    Counter,
    /// Everybody carries a light with it. Out of the pit.
    PitLamp,
}

const fn cost(wood: u32, scrap: u32) -> Cost {
    Cost { wood, scrap }
}

impl Recipe {
    pub const ALL: [Recipe; 16] = [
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
        Recipe::Rivets,
        Recipe::Counter,
        Recipe::PitLamp,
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
            Recipe::Coat => "Padded coat",
            Recipe::Stove => "Better boiler",
            Recipe::Tin => "Ember tin",
            Recipe::Rivets => "Rivets",
            Recipe::Counter => "Counter",
            Recipe::PitLamp => "Pit lamps",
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
            Recipe::Coat => "Keeps a third of the cold out, and takes a part of every blow.",
            Recipe::Stove => {
                "Each car takes half as much of the fire, and the stove holds twice as much."
            }
            Recipe::Tin => "Halves the cold for 25 seconds. Any warm car fills it.",
            Recipe::Rivets => "Three rounds, filed down by hand. The press makes eight.",
            Recipe::Counter => "It ticks near what should not be there. At home too.",
            Recipe::PitLamp => "One for each of you. The dark stays further away.",
        }
    }

    pub fn cost(self) -> Cost {
        match self {
            Recipe::Nailer => cost(2, 4),
            Recipe::Scattergun => cost(6, 10),
            Recipe::Longarm => cost(8, 12),
            Recipe::Organ => cost(8, 26),
            Recipe::Edge => cost(1, 4),
            Recipe::Flares => cost(1, 2),
            Recipe::Drum => cost(2, 8),
            Recipe::Barrel => cost(0, 10),
            Recipe::Hot => cost(4, 10),
            Recipe::Spike => cost(2, 8),
            Recipe::Stove => cost(6, 18),
            Recipe::Rivets => cost(0, 1),
            // They break out of the ice.
            Recipe::Coat | Recipe::Tin | Recipe::Counter | Recipe::PitLamp => cost(0, 0),
        }
    }

    /// The bench it is made on.
    pub fn bench(self) -> Kind {
        match self {
            Recipe::Scattergun | Recipe::Longarm => Kind::Stand,
            Recipe::Drum | Recipe::Barrel | Recipe::Hot | Recipe::Spike => Kind::Stand,
            Recipe::Organ | Recipe::Stove => Kind::Forge,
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
            Recipe::Coat => Icon::PaddedCoat,
            Recipe::Stove => Icon::BetterStove,
            Recipe::Tin => Icon::Tin,
            Recipe::Rivets => Icon::Rounds,
            Recipe::Counter => Icon::Counter,
            Recipe::PitLamp => Icon::PitLamp,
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
            Recipe::Coat => Look::PaddedCoat,
            Recipe::Stove => Look::Stove,
            Recipe::Tin => Look::Tin,
            Recipe::Rivets => Look::RoundsBox,
            Recipe::Counter => Look::Counter,
            Recipe::PitLamp => Look::PitLamp,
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
        matches!(self, Recipe::Flares | Recipe::Rivets) || self.part().is_some()
    }

    /// Whether its drawing lies around out there. The others come with a car of the train.
    fn is_drawn_somewhere(self) -> bool {
        matches!(self, Recipe::Longarm | Recipe::Hot | Recipe::Spike)
    }
}

/// One of three things to choose from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Card {
    Perk(Perk),
    Recipe(Recipe),
}

impl Card {
    pub fn kind(self) -> &'static str {
        match self {
            Card::Perk(_) => "skill",
            Card::Recipe(_) => "drawing",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Card::Perk(perk) => perk.words().0,
            Card::Recipe(recipe) => recipe.name(),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Card::Perk(perk) => perk.words().1,
            Card::Recipe(recipe) => recipe.about(),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Card::Perk(perk) => perk.icon(),
            Card::Recipe(recipe) => recipe.icon(),
        }
    }
}

impl Run {
    /// Whether making another one is good for anything.
    pub fn can_use(&self, recipe: Recipe) -> bool {
        match recipe.part() {
            Some(part) => self.count_part(part) < self.me.guns.len(),
            None if recipe == Recipe::Rivets => !self.me.guns.is_empty(),
            None => !self.has_made(recipe),
        }
    }

    /// Drawings that have not turned up yet.
    pub fn unknown_recipes(&self) -> Vec<Recipe> {
        let is_open = |recipe: &Recipe| recipe.is_drawn_somewhere() && !self.known.contains(recipe);
        Recipe::ALL.into_iter().filter(is_open).collect()
    }

    /// Whether whoever is on turn has this skill, and how many times.
    pub fn has(&self, perk: Perk) -> bool {
        self.count(perk) > 0
    }

    pub fn count(&self, perk: Perk) -> usize {
        self.me.count(perk)
    }

    /// How much a skill counts for something that this one has done. What nobody has done counts for
    /// whoever has learnt the most, so it is the same whoever is on turn.
    pub fn count_for(&self, who: Option<usize>, perk: Perk) -> usize {
        match who.and_then(|who| self.person(who)) {
            Some(person) => person.count(perk),
            None => self.people().map(|it| it.count(perk)).max().unwrap_or(0),
        }
    }

    /// Everybody has something to choose.
    pub fn win_lesson(&mut self) {
        self.for_each(|run| run.me.lessons += 1);
    }

    /// Lays three cards before whoever is on turn.
    pub fn deal_cards(&mut self) {
        self.me.cards.clear();
        // Always something for the body, and mostly something for the bench.
        for is_drawing in [false, false, true] {
            let card = self.draw_card(is_drawing);
            self.me.cards.extend(card);
        }
        self.rng.shuffle(&mut self.me.cards);
    }

    /// One more card for them. What they have just seen, and a drawing that somebody else is looking
    /// at, only comes if there is nothing else.
    fn draw_card(&mut self, is_drawing: bool) -> Option<Card> {
        let skills = Perk::ALL
            .into_iter()
            .filter(|perk| self.count(*perk) < perk.most())
            .map(Card::Perk);
        let drawings = self.unknown_recipes().into_iter().map(Card::Recipe);
        let mut cards: Vec<Card> = skills
            .chain(drawings)
            .filter(|card| !self.me.cards.contains(card))
            .collect();
        self.rng.shuffle(&mut cards);
        let is_elsewhere = |card: &Card| {
            matches!(card, Card::Recipe(_)) && self.people().any(|it| it.cards.contains(card))
        };
        cards.into_iter().min_by_key(|card| {
            (
                self.me.last_cards.contains(card),
                matches!(card, Card::Recipe(_)) != is_drawing,
                is_elsewhere(card),
            )
        })
    }

    /// Somebody has learnt in the meantime what this card is.
    pub fn replace_card(&mut self, gone: Card) {
        let Some(place) = self.me.cards.iter().position(|card| *card == gone) else {
            return;
        };
        match self.draw_card(true) {
            Some(card) => self.me.cards[place] = card,
            None => {
                self.me.cards.remove(place);
            }
        }
        self.me.has_new_card = true;
    }

    pub fn learn(&mut self, card: Card) {
        self.me.last_cards = std::mem::take(&mut self.me.cards);
        self.me.lessons = self.me.lessons.saturating_sub(1);
        match card {
            Card::Perk(perk) => {
                self.me.perks.push(perk);
                if perk == Perk::Skin {
                    self.warm(25.0);
                }
            }
            Card::Recipe(recipe) => self.know(recipe),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, wardrobe::Skin};

    #[test]
    fn there_are_always_three_different_cards() {
        let mut run = Run::new(4, Legacy::default());
        for _ in 0..24 {
            run.me.lessons = 1;
            run.deal_cards();
            assert_eq!(run.me.cards.len(), 3);
            for (index, card) in run.me.cards.iter().enumerate() {
                assert!(!run.me.cards[..index].contains(card));
            }
            let card = run.me.cards[run.rng.usize(0..3)];
            run.learn(card);
            assert_eq!(run.me.lessons, 0);
        }
    }

    fn two(seed: u64) -> Run {
        let mut run = Run::new(seed, Legacy::default());
        run.seat([Some(Skin::Lineman), Some(Skin::Officer), None, None]);
        run
    }

    #[test]
    fn what_was_not_taken_does_not_come_again_right_away() {
        for seed in 0..40 {
            let mut run = Run::new(seed, Legacy::default());
            let mut before = Vec::new();
            for _ in 0..4 {
                run.win_lesson();
                run.deal_cards();
                let cards = run.me.cards.clone();
                assert!(cards.iter().all(|card| !before.contains(card)));
                run.learn(cards[0]);
                before = cards;
            }
        }
    }

    #[test]
    fn each_learns_their_own_skill_and_nobody_is_offered_a_drawing_that_is_known() {
        let is_drawing = |card: &Card| matches!(card, Card::Recipe(_));
        for seed in 0..40 {
            let mut run = two(seed);
            run.win_lesson();
            run.for_each(Run::deal_cards);
            let theirs = run.person(1).unwrap().cards.clone();
            let drawing = *run.me.cards.iter().find(|card| is_drawing(card)).unwrap();
            assert!(!theirs.contains(&drawing), "one for each");
            // Both look at the same one, and the first of them takes it.
            let other = theirs.iter().position(is_drawing).unwrap();
            run.turn_to(1);
            run.me.cards[other] = drawing;
            run.turn_to(0);
            run.learn(drawing);
            assert_eq!((run.me.lessons, run.person(1).unwrap().lessons), (0, 1));
            let cards = run.person(1).unwrap().cards.clone();
            assert!(cards.len() == 3 && !cards.contains(&drawing));
            let skill = *cards.iter().find(|card| !is_drawing(card)).unwrap();
            run.turn_to(1);
            run.learn(skill);
            assert_eq!(
                (run.me.perks.len(), run.person(0).unwrap().perks.len()),
                (1, 0)
            );
        }
    }
}
