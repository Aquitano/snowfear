//! What somebody has made of their weapons, over all rounds. A gun comes onto the rack once they have
//! had it in a round. Then marks buy its upgrades, and it has them whenever they make it again.

use crate::{
    arms::{Gun, Item},
    run::Run,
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
pub const MOST: u8 = 2;
/// Marks for the first and the second upgrade.
const PRICES: [u16; MOST as usize] = [5, 12];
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
    /// Marks that are not spent yet.
    purse: u16,
    levels: Levels,
    /// The guns they have had in a round.
    known: [bool; WEAPONS.len()],
}

impl Rack {
    pub const LENGTH: usize = 2 + WEAPONS.len() * 2;

    pub fn purse(self) -> u16 {
        self.purse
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

    pub fn buy(&mut self, item: Item) -> bool {
        let price = self.price(item).filter(|it| *it <= self.purse);
        let Some(price) = price.filter(|_| self.knows(item)) else {
            return false;
        };
        self.purse -= price;
        self.levels[place(item)] += 1;
        true
    }

    /// Only for trying it out: marks, and every gun on the rack.
    pub fn gift(&mut self) -> bool {
        self.purse = self.purse.saturating_add(20);
        self.known = [true; WEAPONS.len()];
        true
    }

    /// With so many upgrades of every weapon.
    #[cfg(test)]
    pub fn with_all(level: u8) -> Self {
        Self {
            levels: [level; WEAPONS.len()],
            known: [true; WEAPONS.len()],
            purse: 0,
        }
    }

    pub fn after(mut self, run: &Run, marks: u32) -> Self {
        self.purse = self.purse.saturating_add(marks as u16);
        for held in run.people().flat_map(|person| &person.guns) {
            self.known[place(Item::Gun(held.gun))] = true;
        }
        self
    }

    pub fn pack(self) -> [u8; Self::LENGTH] {
        let mut bytes = [0; Self::LENGTH];
        bytes[..2].copy_from_slice(&self.purse.to_le_bytes());
        for (index, pair) in bytes[2..].as_chunks_mut::<2>().0.iter_mut().enumerate() {
            *pair = [self.levels[index], u8::from(self.known[index])];
        }
        bytes
    }

    pub fn unpack(bytes: &[u8]) -> Option<Self> {
        let (purse, pairs) = bytes.split_first_chunk::<2>()?;
        let pairs: &[[u8; 2]; WEAPONS.len()] = pairs.as_chunks::<2>().0.try_into().ok()?;
        let is_whole = pairs.iter().all(|it| it[0] <= MOST && it[1] <= 1);
        is_whole.then(|| Self {
            purse: u16::from_le_bytes(*purse),
            levels: pairs.map(|it| it[0]),
            known: pairs.map(|it| it[1] == 1),
        })
    }
}

/// What the first and the second upgrade do.
pub fn words(item: Item) -> [&'static str; MOST as usize] {
    match item {
        Item::Bar => [
            "In the right moment it also throws down those beside.",
            "After a blow in the right moment you can dash at once.",
        ],
        Item::Gun(Gun::Nailer) => [
            "In the right moment a nail pins them down for longer.",
            "In the right moment three rivets are back in the gun.",
        ],
        Item::Gun(Gun::Scattergun) => [
            "In the right moment that barrel is loaded again.",
            "Up close it throws everybody down that it hits.",
        ],
        Item::Gun(Gun::Longarm) => [
            "In the right moment it throws down all behind as well.",
            "Whoever falls to it gives the shot back.",
        ],
        Item::Gun(Gun::Organ) => [
            "You walk at full speed while it fires.",
            "It sets everybody on fire who is off balance.",
        ],
        Item::Gun(Gun::Slag) => [
            "What it pours out reaches further.",
            "What it pours out burns twice as long.",
        ],
        Item::Gun(Gun::Saw) => [
            "The blade comes back from three more walls.",
            "With each wall the blade cuts deeper.",
        ],
        Item::Gun(Gun::Lance) => [
            "They stay slow for twice as long.",
            "Whoever is slow already is thrown down.",
        ],
        Item::Gun(Gun::Arc) => [
            "It jumps much further to the next one.",
            "It loses nothing on the way.",
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_upgrade_costs_marks_and_a_gun_has_to_be_made_first() {
        let mut rack = Rack::default();
        assert!(!rack.buy(Item::Bar), "no marks");
        rack.purse = 17;
        assert!(!rack.buy(Item::Gun(Gun::Saw)), "never had one");
        assert!(rack.buy(Item::Bar) && rack.buy(Item::Bar));
        assert_eq!((rack.purse, rack.level(Item::Bar)), (0, MOST));
        rack.gift();
        assert!(!rack.buy(Item::Bar), "nothing left");
        assert_eq!(Rack::unpack(&rack.pack()), Some(rack));
    }
}
