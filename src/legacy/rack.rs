//! What somebody has made of their weapons, over all rounds. A gun comes onto the rack once they have
//! had it in a round. Then marks buy its upgrades, and it has them whenever they make it again. The last
//! upgrade also takes a heart, which only bosses have. Whoever beats a boss may also set off into a
//! deeper cold, where everybody is tougher and a round pays more.

use crate::{
    arms::{Gun, Item},
    legacy::Progress,
    run::{Ending, Run},
};

pub const WEAPONS: [Item; 9] = [
    Item::Bar,
    Item::Gun(Gun::Nailer),
    Item::Gun(Gun::Scattergun),
    Item::Gun(Gun::Longarm),
    Item::Gun(Gun::Organ),
    Item::Gun(Gun::Slag),
    Item::Gun(Gun::Saw),
    Item::Gun(Gun::Lance),
    Item::Gun(Gun::Arc),
];
pub type Levels = [u8; WEAPONS.len()];
pub const MOST: u8 = 3;
/// Marks for each upgrade.
const PRICES: [u16; MOST as usize] = [5, 12, 20];
pub const DEEPEST: u8 = 5;
/// From this stop on each one pays twice.
const FAR_OUT: u32 = 5;
/// Each upgrade also adds this share to the harm of the weapon.
const SHARPER: f32 = 0.2;

pub fn place(item: Item) -> usize {
    match item {
        Item::Bar => 0,
        Item::Gun(gun) => 1 + gun as usize,
    }
}

pub fn harm(level: u8) -> f32 {
    1.0 + SHARPER * f32::from(level)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rack {
    /// Marks and hearts that are not spent yet.
    purse: u16,
    hearts: u8,
    /// How deep the cold is in the next round, and how deep it can be by now.
    cold: u8,
    open: u8,
    levels: Levels,
    /// The guns they have had in a round.
    known: [bool; WEAPONS.len()],
}

impl Rack {
    pub const LENGTH: usize = 5 + WEAPONS.len() * 2;

    pub fn purse(self) -> u16 {
        self.purse
    }

    pub fn hearts(self) -> u8 {
        self.hearts
    }

    pub fn cold(self) -> u8 {
        self.cold
    }

    pub fn open(self) -> u8 {
        self.open
    }

    /// One step deeper, and from the deepest back to none.
    pub fn deepen(&mut self) -> bool {
        self.cold = (self.cold + 1) % (self.open + 1);
        self.open > 0
    }

    pub fn levels(self) -> Levels {
        #[cfg(test)]
        if let Ok(level) = std::env::var("FORGED") {
            return [level.parse().unwrap(); WEAPONS.len()];
        }
        self.levels
    }

    pub fn level(self, item: Item) -> u8 {
        self.levels[place(item)]
    }

    pub fn knows(self, item: Item) -> bool {
        item == Item::Bar || self.known[place(item)]
    }

    /// What the next upgrade costs, if there is one left.
    pub fn price(self, item: Item) -> Option<u16> {
        PRICES.get(usize::from(self.level(item))).copied()
    }

    /// Whether the next upgrade is the one that takes a heart.
    pub fn takes_a_heart(self, item: Item) -> bool {
        self.level(item) + 1 == MOST
    }

    pub fn can_pay(self, item: Item) -> bool {
        let has_heart = self.hearts > 0 || !self.takes_a_heart(item);
        has_heart && self.price(item).is_some_and(|it| it <= self.purse)
    }

    pub fn buy(&mut self, item: Item) -> bool {
        let Some(price) = self.price(item) else {
            return false;
        };
        if !self.knows(item) || !self.can_pay(item) {
            return false;
        }
        self.hearts -= u8::from(self.takes_a_heart(item));
        self.purse -= price;
        self.levels[place(item)] += 1;
        true
    }

    /// Only for trying it out: marks, a heart, every gun on the rack and every cold.
    pub fn gift(&mut self) -> bool {
        self.purse = self.purse.saturating_add(40);
        self.hearts = self.hearts.saturating_add(1);
        self.open = DEEPEST;
        self.known = [true; WEAPONS.len()];
        true
    }

    /// With so many upgrades of every weapon.
    #[cfg(test)]
    pub fn with_all(level: u8, cold: u8) -> Self {
        Self {
            cold,
            open: DEEPEST,
            levels: [level; WEAPONS.len()],
            known: [true; WEAPONS.len()],
            ..Self::default()
        }
    }

    /// Marks for the weapons. The far stops, bosses and a deeper cold pay best.
    pub fn pay(run: &Run) -> u32 {
        let earned = Progress::earned(run);
        if earned == 0 {
            return 0;
        }
        let far_out = run.trips.saturating_sub(FAR_OUT);
        let won = u32::from(run.ending == Some(Ending::TookTheCore));
        let marks = earned + far_out + 2 * run.bosses_beaten.len() as u32 + 5 * won;
        marks * (2 + run.cold()) / 2
    }

    pub fn hearts_from(run: &Run) -> u8 {
        let won = u8::from(run.ending == Some(Ending::TookTheCore));
        run.bosses_beaten.len() as u8 + 2 * won
    }

    pub fn after(mut self, run: &Run) -> Self {
        self.purse = self.purse.saturating_add(Self::pay(run) as u16);
        let hearts = Self::hearts_from(run);
        self.hearts = self.hearts.saturating_add(hearts);
        if hearts > 0 {
            self.open = self.open.max(run.cold() as u8 + 1).min(DEEPEST);
        }
        for held in run.people().flat_map(|person| &person.guns) {
            self.known[place(Item::Gun(held.gun))] = true;
        }
        self
    }

    pub fn pack(self) -> [u8; Self::LENGTH] {
        let mut bytes = [0; Self::LENGTH];
        bytes[..2].copy_from_slice(&self.purse.to_le_bytes());
        bytes[2..5].copy_from_slice(&[self.hearts, self.cold, self.open]);
        for (index, pair) in bytes[5..].as_chunks_mut::<2>().0.iter_mut().enumerate() {
            *pair = [self.levels[index], u8::from(self.known[index])];
        }
        bytes
    }

    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        let (purse, rest) = bytes.split_first_chunk::<2>()?;
        let (&[hearts, cold, open], pairs) = rest.split_first_chunk::<3>()?;
        let pairs: &[[u8; 2]; WEAPONS.len()] = pairs.as_chunks::<2>().0.try_into().ok()?;
        let is_whole = pairs.iter().all(|it| it[0] <= MOST && it[1] <= 1);
        let is_whole = is_whole && cold <= open && open <= DEEPEST;
        is_whole.then(|| Self {
            purse: u16::from_le_bytes(*purse),
            hearts,
            cold,
            open,
            levels: pairs.map(|it| it[0]),
            known: pairs.map(|it| it[1] == 1),
        })
    }
}

/// What each upgrade does.
pub fn words(item: Item) -> [&'static str; MOST as usize] {
    match item {
        Item::Bar => [
            "In the right moment it also throws down those beside.",
            "After a blow in the right moment you can dash at once.",
            "A blow in the right moment warms you.",
        ],
        Item::Gun(Gun::Nailer) => [
            "In the right moment a nail pins them down for longer.",
            "In the right moment three rivets are back in the gun.",
            "Each rivet goes through two of them.",
        ],
        Item::Gun(Gun::Scattergun) => [
            "In the right moment that barrel is loaded again.",
            "Up close it throws everybody down that it hits.",
            "The shot carries much further.",
        ],
        Item::Gun(Gun::Longarm) => [
            "In the right moment it throws down all behind as well.",
            "Whoever falls to it gives the shot back.",
            "In the right moment it hits twice as hard.",
        ],
        Item::Gun(Gun::Organ) => [
            "You walk at full speed while it fires.",
            "It sets everybody on fire who is off balance.",
            "Every third shot costs no round.",
        ],
        Item::Gun(Gun::Slag) => [
            "What it pours out reaches further.",
            "What it pours out burns twice as long.",
            "Whoever stands in it can only crawl.",
        ],
        Item::Gun(Gun::Saw) => [
            "The blade comes back from three more walls.",
            "With each wall the blade cuts deeper.",
            "The blade sets fire to whoever it cuts.",
        ],
        Item::Gun(Gun::Lance) => [
            "They stay slow for twice as long.",
            "Whoever is slow already is thrown down.",
            "Whoever falls to it chills everybody beside them.",
        ],
        Item::Gun(Gun::Arc) => [
            "It jumps much further to the next one.",
            "It loses nothing on the way.",
            "It gets stronger with every jump.",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boss_pays_a_heart_and_opens_a_deeper_cold_that_pays_more() {
        let mut run = Run::new(1, crate::legacy::Legacy::default());
        run.trips = 6;
        run.ending = Some(Ending::Killed);
        run.bosses_beaten = vec![crate::stops::BossKind::Foundry];
        let rack = Rack::default().after(&run);
        assert_eq!((rack.hearts, rack.open, rack.cold), (1, 1, 0));
        let before = Rack::pay(&run);
        run.legacy.progress.rack = rack;
        assert!(run.legacy.progress.rack.deepen());
        assert_eq!(Rack::pay(&run), before * 3 / 2);
        assert_eq!(Rack::default().after(&run).open, 2);
    }

    #[test]
    fn an_upgrade_costs_marks_and_a_gun_has_to_be_made_first() {
        let mut rack = Rack::default();
        assert!(!rack.buy(Item::Bar), "no marks");
        rack.purse = 37;
        assert!(!rack.buy(Item::Gun(Gun::Saw)), "never had one");
        assert!(rack.buy(Item::Bar) && rack.buy(Item::Bar));
        assert!(!rack.buy(Item::Bar), "no heart");
        rack.hearts = 1;
        assert!(rack.buy(Item::Bar));
        assert_eq!(
            (rack.purse, rack.hearts, rack.level(Item::Bar)),
            (0, 0, MOST)
        );
        rack.gift();
        assert!(!rack.buy(Item::Bar), "nothing left");
        assert_eq!(Rack::unpack(&rack.pack()), Some(rack));
    }
}
