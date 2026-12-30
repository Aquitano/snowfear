//! What the player can learn: skills, drawings of things to make, and plans for the train.

use crate::dice::Dice;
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

    /// Its name, what it does, its picture, and how many times it can be learnt.
    fn facts(self) -> (&'static str, &'static str, Icon, usize) {
        match self {
            Perk::Skin => ("Thick skin", "You hold 25 more warmth.", Icon::ThickSkin, 3),
            Perk::Legs => ("Long legs", "You walk faster.", Icon::LongLegs, 3),
            Perk::Coat => (
                "Fur lining",
                "You lose a third less warmth outside.",
                Icon::FurLining,
                2,
            ),
            Perk::Pockets => (
                "Deep pockets",
                "Your bag holds six more things.",
                Icon::DeepPockets,
                3,
            ),
            Perk::Stoker => (
                "Stoker",
                "Every piece of coal burns hotter.",
                Icon::Stoker,
                2,
            ),
            Perk::Hands => (
                "Heavy hands",
                "The bar hits 50% harder.",
                Icon::HeavyHands,
                3,
            ),
            Perk::Butcher => (
                "Butcher",
                "Your kills drop twice as much.",
                Icon::Butcher,
                1,
            ),
            Perk::Blood => (
                "Warm blood",
                "Each kill gives 6 warmth.",
                Icon::WarmBlood,
                1,
            ),
            Perk::Fingers => (
                "Quick fingers",
                "You load and shoot faster.",
                Icon::QuickFingers,
                2,
            ),
            Perk::Slip => (
                "Slip through",
                "You dash farther and hurt them.",
                Icon::SlipThrough,
                1,
            ),
            Perk::Magnet => ("Greed", "Things come to you from far away.", Icon::Greed, 1),
            Perk::Nerves => (
                "Cold nerves",
                "Every third shot does triple harm.",
                Icon::ColdNerves,
                1,
            ),
            Perk::Hoarder => (
                "Scavenger",
                "Heaps and trees give one more piece.",
                Icon::Scavenger,
                3,
            ),
        }
    }

    /// How many times it can be learnt.
    pub fn most(self) -> usize {
        self.facts().3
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
    /// Only bosses have these four guns. No bench can make them.
    Slag,
    Saw,
    Lance,
    Arc,
}

impl Recipe {
    pub const ALL: [Recipe; 20] = [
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
        Recipe::Slag,
        Recipe::Saw,
        Recipe::Lance,
        Recipe::Arc,
    ];

    fn words(self) -> (&'static str, &'static str) {
        match self {
            Recipe::Nailer => (
                "Nailer",
                "Your first gun. Fires rivets. Best just before they strike.",
            ),
            Recipe::Scattergun => ("Scattergun", "Two barrels. Throws them off their feet."),
            Recipe::Longarm => ("Longarm", "Slow. Goes through everything in a line."),
            Recipe::Organ => ("Organ gun", "Hold the button down. Eats rounds."),
            Recipe::Edge => ("Sharp bar", "The bar cuts deeper."),
            Recipe::Flares => (
                "Three flares",
                "Throw one. Nothing comes near while it burns.",
            ),
            Recipe::Drum => ("Drum", "Fits one gun. It holds twice as many."),
            Recipe::Barrel => ("Long barrel", "Fits one gun. It hits harder and farther."),
            Recipe::Hot => ("Hot rounds", "Fits one gun. What it hits keeps burning."),
            Recipe::Spike => ("Bayonet", "Fits one gun. With it the bar hits far harder."),
            Recipe::Coat => (
                "Padded coat",
                "Blocks a third of the cold and some of each blow.",
            ),
            Recipe::Stove => (
                "Better boiler",
                "Each car uses half the fire. The stove holds twice as much.",
            ),
            Recipe::Tin => (
                "Ember tin",
                "Halves the cold for 25 seconds. Any warm car fills it.",
            ),
            Recipe::Rivets => (
                "Rivets",
                "File three rounds by hand. The press makes eight.",
            ),
            Recipe::Counter => (
                "Counter",
                "It ticks near what should not be there. At home too.",
            ),
            Recipe::PitLamp => (
                "Pit lamps",
                "One for each of you. The dark stays further away.",
            ),
            Recipe::Slag => ("Slag thrower", "The snow burns where it lands. Not aboard."),
            Recipe::Saw => ("Saw launcher", "The blade comes back from four walls."),
            Recipe::Lance => (
                "Ice lance",
                "Goes through five, and they walk half as fast for a while.",
            ),
            Recipe::Arc => ("Arc gun", "Jumps from its target to the next three."),
        }
    }

    /// Its picture, what lies there when somebody finds one, the bench it is made on, and the wood and
    /// scrap it takes. What takes none breaks out of the ice.
    fn facts(self) -> (Icon, Look, Kind, [u32; 2]) {
        use Kind::{Forge, Stand, Workbench};
        match self {
            Recipe::Nailer => (Icon::Nailer, Look::Gun(Gun::Nailer), Workbench, [2, 4]),
            Recipe::Scattergun => (Icon::Scattergun, Look::Gun(Gun::Scattergun), Stand, [6, 10]),
            Recipe::Longarm => (Icon::Longarm, Look::Gun(Gun::Longarm), Stand, [8, 12]),
            Recipe::Organ => (Icon::Organ, Look::Gun(Gun::Organ), Forge, [8, 26]),
            Recipe::Edge => (Icon::SharpBar, Look::Bar, Workbench, [1, 4]),
            Recipe::Flares => (Icon::Flare, Look::FlareStick, Workbench, [1, 2]),
            Recipe::Drum => (Icon::Drum, Look::Fitting(Part::Drum), Stand, [2, 8]),
            Recipe::Barrel => (Icon::Barrel, Look::Fitting(Part::Barrel), Stand, [0, 10]),
            Recipe::Hot => (Icon::Hot, Look::Fitting(Part::Hot), Stand, [4, 10]),
            Recipe::Spike => (Icon::Spike, Look::Fitting(Part::Spike), Stand, [2, 8]),
            Recipe::Coat => (Icon::PaddedCoat, Look::PaddedCoat, Workbench, [0, 0]),
            Recipe::Stove => (Icon::BetterStove, Look::Stove, Forge, [6, 18]),
            Recipe::Tin => (Icon::Tin, Look::Tin, Workbench, [0, 0]),
            Recipe::Rivets => (Icon::Rounds, Look::RoundsBox, Workbench, [0, 1]),
            Recipe::Counter => (Icon::Counter, Look::Counter, Workbench, [0, 0]),
            Recipe::PitLamp => (Icon::PitLamp, Look::PitLamp, Workbench, [0, 0]),
            Recipe::Slag => (Icon::Slag, Look::Gun(Gun::Slag), Stand, [0, 0]),
            Recipe::Saw => (Icon::Saw, Look::Gun(Gun::Saw), Stand, [0, 0]),
            Recipe::Lance => (Icon::Lance, Look::Gun(Gun::Lance), Stand, [0, 0]),
            Recipe::Arc => (Icon::Arc, Look::Gun(Gun::Arc), Stand, [0, 0]),
        }
    }

    pub fn name(self) -> &'static str {
        self.words().0
    }

    pub fn about(self) -> &'static str {
        self.words().1
    }

    pub fn icon(self) -> Icon {
        self.facts().0
    }

    pub fn look(self) -> Look {
        self.facts().1
    }

    pub fn bench(self) -> Kind {
        self.facts().2
    }

    pub fn cost(self) -> Cost {
        let [wood, scrap] = self.facts().3;
        Cost { wood, scrap }
    }

    pub fn gun(self) -> Option<Gun> {
        match self.look() {
            Look::Gun(gun) => Some(gun),
            _ => None,
        }
    }

    pub fn part(self) -> Option<Part> {
        match self.look() {
            Look::Fitting(part) => Some(part),
            _ => None,
        }
    }

    pub fn can_be_repeated(self) -> bool {
        matches!(self, Recipe::Flares | Recipe::Rivets) || self.part().is_some()
    }

    /// Whether each of them gets one. A boiler is for the train, and what no bench can make would be
    /// out of reach for all but one.
    pub fn is_for_all(self) -> bool {
        self == Recipe::Stove || self.cost() == Cost::default()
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

    /// Its name, what it does, and its picture.
    pub fn facts(self) -> (&'static str, &'static str, Icon) {
        match self {
            Card::Perk(perk) => {
                let (name, about, icon, _) = perk.facts();
                (name, about, icon)
            }
            Card::Recipe(recipe) => (recipe.name(), recipe.about(), recipe.icon()),
        }
    }
}

impl Run {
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

    /// Starting ranks and outstanding choices both count towards the same limit.
    pub const MAX_RANKS: usize = 10;

    pub fn can_learn(&self) -> bool {
        self.me.perks.len() + (self.me.lessons as usize) < Self::MAX_RANKS
    }

    pub fn offer_lesson(&mut self) {
        if self.can_learn() {
            self.me.lessons += 1;
        }
    }

    /// All of them have done it together.
    pub fn win_lesson(&mut self) {
        self.for_each(Run::offer_lesson);
    }

    /// Lays three cards before whoever is on turn.
    pub fn deal_cards(&mut self) {
        self.me.cards.clear();
        if self.me.perks.len() >= Self::MAX_RANKS {
            return;
        }
        // Level-ups are for skills. Recipes are found in the world or chosen as a shared facility
        // blueprint, so exploration controls the crew's build path.
        for _ in 0..3 {
            let card = self.draw_card();
            self.me.cards.extend(card);
        }
        self.rng.mix(&mut self.me.cards);
    }

    /// One more skill card for them. Recipes come from exploration.
    fn draw_card(&mut self) -> Option<Card> {
        let skills = Perk::ALL
            .into_iter()
            .filter(|perk| self.count(*perk) < perk.most())
            .map(Card::Perk);
        let mut cards: Vec<Card> = skills
            .filter(|card| !self.me.cards.contains(card))
            .collect();
        self.rng.mix(&mut cards);
        cards
            .into_iter()
            .min_by_key(|card| self.me.last_cards.contains(card))
    }

    /// Somebody has learnt in the meantime what this card is.
    pub fn replace_card(&mut self, gone: Card) {
        let Some(place) = self.me.cards.iter().position(|card| *card == gone) else {
            return;
        };
        match self.draw_card() {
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
                self.tally.learned.push(perk);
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
    fn three_different_cards_until_the_last_rank_then_levels_only() {
        let mut run = Run::new(4, Legacy::default());
        for _ in 0..Run::MAX_RANKS {
            run.win_lesson();
            run.deal_cards();
            assert_eq!(run.me.cards.len(), 3);
            for (index, card) in run.me.cards.iter().enumerate() {
                assert!(!run.me.cards[..index].contains(card));
            }
            let card = run.me.cards[run.rng.index(3)];
            run.learn(card);
            assert_eq!(run.me.lessons, 0);
        }
        run.win_lesson();
        for _ in 0..run.embers_needed() {
            run.take_ember();
        }
        run.deal_cards();
        assert_eq!((run.me.level, run.me.lessons), (2, 0));
        assert!(run.me.cards.is_empty());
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
    fn each_learns_their_own_skill_and_recipes_are_not_level_up_cards() {
        for seed in 0..40 {
            let mut run = two(seed);
            run.win_lesson();
            run.for_each(Run::deal_cards);
            let theirs = run.person(1).unwrap().cards.clone();
            assert!(
                run.me
                    .cards
                    .iter()
                    .all(|card| matches!(card, Card::Perk(_)))
            );
            assert!(theirs.iter().all(|card| matches!(card, Card::Perk(_))));
            let skill = run.me.cards[0];
            run.learn(skill);
            assert_eq!((run.me.lessons, run.person(1).unwrap().lessons), (0, 1));
            let skill = run.person(1).unwrap().cards[0];
            run.turn_to(1);
            run.learn(skill);
            assert_eq!(
                (run.me.perks.len(), run.person(0).unwrap().perks.len()),
                (1, 1)
            );
        }
    }
}
