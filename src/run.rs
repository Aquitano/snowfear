//! The state of one playthrough and the rules that do not need the world around them.

use bevy::prelude::*;

use crate::{
    gear::{Gear, Kit},
    guest::Guest,
    iso::Pos,
    stops::Stop,
    train::{BELONGINGS, Belonging, BelongingId},
};

pub const LEG_SECONDS: f32 = 42.0;
pub const CROSSING_SECONDS: f32 = 58.0;
const CROSSING_COAL: u32 = 6;
const HEATING_SCRAP: u32 = 4;
const PLOUGH_SCRAP: u32 = 6;
const FIRST_HOUR: f32 = 9.0;
/// Tiles per second lost for each thing in the bag.
pub const LOAD_DRAG: f32 = 0.24;

/// The players, after their coats. Alone, nobody has a name.
pub const NAMES: [&str; 2] = ["Amber", "Teal"];

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    Title,
    /// The kit page, and the opening scene behind it.
    Opening,
    Playing,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Loot {
    Coal,
    Scrap,
    Flare,
    FireCan,
    BellLine,
    CarKey,
}

impl Loot {
    pub fn name(self) -> &'static str {
        match self {
            Loot::Coal => "a sack of coal",
            Loot::Scrap => "scrap metal",
            Loot::Flare => "a flare",
            Loot::FireCan => "a fire can",
            Loot::BellLine => "a bell line",
            Loot::CarKey => "a brass key, stamped CAR 3",
        }
    }

    /// Gear hangs on the belt and takes no room in the bag.
    pub fn gear(self) -> Option<Gear> {
        match self {
            Loot::Flare => Some(Gear::Flare),
            Loot::FireCan => Some(Gear::FireCan),
            Loot::BellLine => Some(Gear::BellLine),
            Loot::Coal | Loot::Scrap | Loot::CarKey => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destination {
    Stop(Stop),
    Gap,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Journey {
    /// Under way without a destination. Time stands still for the story until one is set.
    Rolling,
    Leg {
        to: Destination,
        left: f32,
    },
    Docked(Stop),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Disguise {
    /// One more of something. The number picks a spot from the belonging's list.
    Double(usize),
    /// In place of the real thing, mirrored.
    Swap,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Intruder {
    Aboard,
    Posing {
        belonging: BelongingId,
        disguise: Disguise,
        tunnels: u32,
        stolen: u32,
    },
    Loose {
        stolen: u32,
        /// It has taken the shape of one of two players.
        in_a_coat: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    OutOfCoal,
    Taken,
    CrossedAlone,
    CrossedTogether,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upgrade {
    Gear(Gear),
    Bag,
    Lining,
    Cleats,
}

impl Upgrade {
    pub const ALL: [Upgrade; 6] = [
        Upgrade::Gear(Gear::Flare),
        Upgrade::Gear(Gear::FireCan),
        Upgrade::Gear(Gear::BellLine),
        Upgrade::Bag,
        Upgrade::Lining,
        Upgrade::Cleats,
    ];

    pub fn cost(self) -> u32 {
        match self {
            Upgrade::Gear(Gear::Flare) => 1,
            Upgrade::Gear(Gear::FireCan | Gear::BellLine) => 2,
            Upgrade::Bag | Upgrade::Lining => 4,
            Upgrade::Cleats => 3,
        }
    }
}

/// One of the players, and what they have with them.
#[derive(Clone, Debug)]
pub struct Person {
    pub warmth: f32,
    /// Warmth they cannot get back before they have slept.
    pub frostbite: f32,
    pub bag: Vec<Loot>,
    /// On the belt, in the order of `Gear::ALL`.
    pub gear: [u32; 3],
    pub big_bag: bool,
    pub lined_coat: bool,
    pub cleats: bool,
    pub tally: Tally,
}

/// Told at the end of a run for two.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tally {
    pub carried: u32,
    pub fell: u32,
    pub helped: u32,
}

impl Default for Person {
    fn default() -> Self {
        Self::new()
    }
}

impl Person {
    fn new() -> Self {
        Self {
            warmth: 100.0,
            frostbite: 0.0,
            bag: Vec::new(),
            gear: [0; 3],
            big_bag: false,
            lined_coat: false,
            cleats: false,
            tally: Tally::default(),
        }
    }

    pub fn bag_size(&self) -> usize {
        if self.big_bag { 6 } else { 4 }
    }

    pub fn is_bag_full(&self) -> bool {
        self.bag.len() >= self.bag_size()
    }

    /// Says whether there was room for it.
    pub fn take(&mut self, loot: Loot) -> bool {
        if let Some(gear) = loot.gear() {
            *self.count_mut(gear) += 1;
            return true;
        }
        let has_room = !self.is_bag_full();
        if has_room {
            self.bag.push(loot);
        }
        has_room
    }

    /// Tiles per second. From four items on, the strangers are faster, and from two when freezing.
    pub fn walking_speed(&self) -> f32 {
        let base = if self.cleats { 3.9 } else { 3.6 };
        (base - LOAD_DRAG * self.bag.len() as f32) * (1.0 - 0.1 * self.stiffness())
    }

    pub fn owns(&self, upgrade: Upgrade) -> bool {
        match upgrade {
            Upgrade::Gear(_) => false,
            Upgrade::Bag => self.big_bag,
            Upgrade::Lining => self.lined_coat,
            Upgrade::Cleats => self.cleats,
        }
    }
}

#[derive(Resource, Debug)]
pub struct Run {
    pub coal: u32,
    pub scrap: u32,
    /// One or two players.
    pub crew: Vec<Person>,
    /// Hours since the midnight before the run began.
    pub hour: f32,
    /// Expeditions finished, with or without loot.
    pub trips: u32,
    pub visits: [u32; 3],
    pub journey: Journey,
    pub intruder: Option<Intruder>,
    pub lost_belongings: Vec<BelongingId>,
    /// Belongings that slid to another spot on their own. Nothing is wrong with these.
    pub shifted: Vec<(BelongingId, usize)>,
    /// Where something took a new place in the dark, until the bell lines have noticed.
    pub stirred: Option<Vec2>,
    pub cars_open: usize,
    pub has_bar: bool,
    pub has_key: bool,
    pub storeroom_open: bool,
    pub plough: bool,
    pub ending: Option<Ending>,
    pub guest: Guest,
    pub rng: fastrand::Rng,
}

impl Run {
    pub fn new(seed: u64, players: usize) -> Self {
        let share = players as u32;
        Self {
            coal: 5 * share,
            scrap: 0,
            crew: vec![Person::new(); players],
            hour: FIRST_HOUR,
            trips: 0,
            visits: [0; 3],
            journey: Journey::Rolling,
            intruder: None,
            lost_belongings: Vec::new(),
            shifted: Vec::new(),
            stirred: None,
            cars_open: 1,
            has_bar: false,
            has_key: false,
            storeroom_open: false,
            plough: false,
            ending: None,
            guest: Guest::default(),
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// Starts after two quiet trips, for playing the later part again.
    pub fn new_two_trips_in(seed: u64, players: usize) -> Self {
        let mut run = Self {
            scrap: 3 * players as u32,
            hour: FIRST_HOUR + 10.0,
            trips: 2,
            visits: [1, 1, 0],
            cars_open: 2,
            has_bar: true,
            intruder: Some(Intruder::Aboard),
            ..Self::new(seed, players)
        };
        if let [first, second] = run.crew.as_mut_slice() {
            first.equip(Kit::Signalman);
            second.equip(Kit::Stoker);
        } else {
            run.crew[0].gear = [3, 1, 1];
        }
        run
    }

    pub fn is_together(&self) -> bool {
        self.crew.len() > 1
    }

    /// Two people need twice as much of everything.
    fn for_everyone(&self, amount: u32) -> u32 {
        amount * self.crew.len() as u32
    }

    pub fn heating_scrap(&self) -> u32 {
        self.for_everyone(HEATING_SCRAP)
    }

    pub fn plough_scrap(&self) -> u32 {
        self.for_everyone(PLOUGH_SCRAP)
    }

    pub fn coal_cost(&self, to: Destination) -> u32 {
        self.for_everyone(match to {
            Destination::Stop(stop) => stop.coal(),
            Destination::Gap => CROSSING_COAL,
        })
    }

    /// Whose a belonging is. Only the owner can tell it from a copy.
    pub fn owner(&self, belonging: BelongingId) -> usize {
        belonging % self.crew.len()
    }

    pub fn max_warmth(&self, who: usize) -> f32 {
        let lost = self
            .lost_belongings
            .iter()
            .filter(|&&id| self.owner(id) == who)
            .count();
        100.0 - 12.0 * lost as f32 - self.crew[who].frostbite
    }

    /// Whether the players already know their things well enough to destroy one.
    pub fn may_destroy(&self) -> bool {
        self.trips >= 1
    }

    pub fn warm(&mut self, who: usize, by: f32) {
        self.crew[who].warmth = (self.crew[who].warmth + by).min(self.max_warmth(who));
    }

    pub fn buy(&mut self, who: usize, upgrade: Upgrade) {
        let person = &mut self.crew[who];
        if person.owns(upgrade) || self.scrap < upgrade.cost() {
            return;
        }
        self.scrap -= upgrade.cost();
        match upgrade {
            Upgrade::Gear(gear) => *person.count_mut(gear) += 1,
            Upgrade::Bag => person.big_bag = true,
            Upgrade::Lining => person.lined_coat = true,
            Upgrade::Cleats => person.cleats = true,
        }
    }

    /// Hours on the clock, not the seconds the player waits.
    pub fn travel_hours(to: Destination) -> f32 {
        match to {
            Destination::Stop(stop) => stop.hours(),
            Destination::Gap => 6.0,
        }
    }

    pub fn can_travel(&self, to: Destination) -> bool {
        self.coal >= self.coal_cost(to) && (to != Destination::Gap || self.plough)
    }

    pub fn depart(&mut self, to: Destination) {
        self.coal -= self.coal_cost(to);
        let left = match to {
            Destination::Stop(_) => LEG_SECONDS,
            Destination::Gap => CROSSING_SECONDS,
        };
        self.journey = Journey::Leg { to, left };
    }

    pub fn unload_bag(&mut self, who: usize) {
        let bag = std::mem::take(&mut self.crew[who].bag);
        self.crew[who].tally.carried += bag.len() as u32;
        for loot in bag {
            match loot {
                Loot::Coal => self.coal += 2,
                Loot::Scrap => self.scrap += 2,
                Loot::CarKey => self.has_key = true,
                Loot::Flare | Loot::FireCan | Loot::BellLine => {}
            }
        }
    }

    /// Ends an expedition. The first one is always quiet and the second one never is.
    pub fn finish_trip(&mut self, followed: bool) {
        self.trips += 1;
        self.journey = Journey::Rolling;
        let boards = match self.trips {
            0 | 1 => false,
            2 => true,
            _ => followed || self.rng.f32() < 0.45,
        };
        if boards && self.intruder.is_none() {
            self.intruder = Some(Intruder::Aboard);
        }
        let nearest = Stop::ALL.map(|stop| self.coal_cost(Destination::Stop(stop)));
        if nearest.iter().all(|&cost| self.coal < cost) {
            self.ending = Some(Ending::OutOfCoal);
        }
    }

    pub fn has(&self, belonging: BelongingId) -> bool {
        let car = BELONGINGS[belonging].car;
        car < self.cars_open && !self.lost_belongings.contains(&belonging)
    }

    /// Where the real one stands.
    pub fn place(&self, belonging: BelongingId) -> Pos {
        let Belonging { home, spots, .. } = &BELONGINGS[belonging];
        match self.shifted.iter().find(|(other, _)| *other == belonging) {
            Some((_, spot)) => spots[*spot],
            None => *home,
        }
    }

    pub fn is_disguised_as(&self, belonging: BelongingId) -> bool {
        matches!(self.intruder, Some(Intruder::Posing { belonging: other, .. }) if other == belonging)
    }

    /// What happens in the dark of a tunnel. `near_player` tells which spots would be noticed.
    pub fn pass_tunnel(&mut self, near_player: impl Fn(BelongingId, usize) -> bool) {
        self.pass_tunnel_with_guest(&near_player);
        match self.intruder {
            None => self.shift_something(near_player),
            Some(Intruder::Aboard) => self.pose(0, 0, near_player),
            Some(Intruder::Posing {
                tunnels: 0, stolen, ..
            }) => self.pose(1, stolen, near_player),
            Some(Intruder::Posing { stolen, .. }) => {
                self.intruder = Some(Intruder::Loose {
                    stolen,
                    in_a_coat: self.is_together(),
                })
            }
            Some(Intruder::Loose { .. }) => {}
        }
    }

    fn pose(
        &mut self,
        tunnels: u32,
        stolen: u32,
        near_player: impl Fn(BelongingId, usize) -> bool,
    ) {
        let candidates: Vec<(BelongingId, usize)> = (0..BELONGINGS.len())
            .filter(|&id| self.has(id) && !self.is_disguised_as(id))
            .flat_map(|id| (0..BELONGINGS[id].spots.len()).map(move |spot| (id, spot)))
            .filter(|&(id, spot)| !self.shifted.contains(&(id, spot)) && !near_player(id, spot))
            .filter(|&(id, spot)| !self.guest.is_near(BELONGINGS[id].spots[spot].tile))
            .collect();
        let Some(&(belonging, spot)) = self.rng.choice(&candidates) else {
            return;
        };
        let first_ever = self.trips <= 2;
        let disguise = if !first_ever && self.rng.f32() < 0.4 {
            Disguise::Swap
        } else {
            Disguise::Double(spot)
        };
        let place = match disguise {
            Disguise::Double(spot) => BELONGINGS[belonging].spots[spot],
            Disguise::Swap => self.place(belonging),
        };
        self.stirred = Some(place.tile);
        self.intruder = Some(Intruder::Posing {
            belonging,
            disguise,
            tunnels,
            stolen,
        });
    }

    fn shift_something(&mut self, near_player: impl Fn(BelongingId, usize) -> bool) {
        let something_has_moved = self.stirred.is_some();
        if self.trips < 3 || something_has_moved || self.rng.f32() > 0.4 {
            return;
        }
        let id = self.rng.usize(0..BELONGINGS.len());
        let spot = self.rng.usize(0..BELONGINGS[id].spots.len());
        let moves = !self.shifted.contains(&(id, spot));
        let in_her_way = self.guest.is_near(BELONGINGS[id].spots[spot].tile);
        if self.has(id) && moves && !near_player(id, spot) && !in_her_way {
            self.shift(id, spot);
        }
    }

    /// Moves something of the player's to another of its spots.
    pub fn shift(&mut self, id: BelongingId, spot: usize) {
        self.shifted.retain(|(other, _)| *other != id);
        self.shifted.push((id, spot));
        self.stirred = Some(BELONGINGS[id].spots[spot].tile);
    }

    /// Returns how much coal is missing from the tender.
    pub fn feed_intruder(&mut self) -> u32 {
        let share = self.crew.len() as u32;
        let Some(Intruder::Posing {
            tunnels, stolen, ..
        }) = &mut self.intruder
        else {
            return 0;
        };
        let eaten = ((*tunnels + 1) * share).min(self.coal);
        *stolen += eaten;
        self.coal -= eaten;
        eaten
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY: fn(BelongingId, usize) -> bool = |_, _| false;

    #[test]
    fn alone_everything_costs_what_it_did() {
        let run = Run::new(1, 1);
        assert_eq!(run.coal, 5);
        assert_eq!((run.heating_scrap(), run.plough_scrap()), (4, 6));
        assert_eq!(run.coal_cost(Destination::Gap), 6);
        assert!((0..BELONGINGS.len()).all(|id| run.owner(id) == 0));
    }

    #[test]
    fn two_people_need_twice_as_much() {
        let (alone, together) = (Run::new(1, 1), Run::new(1, 2));
        for to in Stop::ALL
            .map(Destination::Stop)
            .into_iter()
            .chain([Destination::Gap])
        {
            assert_eq!(together.coal_cost(to), 2 * alone.coal_cost(to));
        }
        assert_eq!(together.coal, 2 * alone.coal);
    }

    #[test]
    fn it_eats_for_two() {
        let eaten = [1, 2].map(|players| {
            let mut run = Run::new(1, players);
            run.coal = 20;
            run.intruder = Some(Intruder::Posing {
                belonging: 0,
                disguise: Disguise::Swap,
                tunnels: 1,
                stolen: 0,
            });
            run.feed_intruder()
        });
        assert_eq!(eaten, [2, 4]);
    }

    #[test]
    fn both_players_own_something_in_every_car() {
        let run = Run::new(1, 2);
        for car in 0..crate::train::CARS {
            for who in 0..2 {
                assert!(
                    (0..BELONGINGS.len())
                        .any(|id| BELONGINGS[id].car == car && run.owner(id) == who)
                );
            }
        }
    }

    #[test]
    fn only_the_owner_gets_colder() {
        let mut run = Run::new(1, 2);
        run.lost_belongings.push(1);
        assert_eq!((run.max_warmth(0), run.max_warmth(1)), (100.0, 88.0));
    }

    #[test]
    fn an_upgrade_is_for_one_person() {
        let mut run = Run::new(1, 2);
        run.scrap = 5;
        run.buy(1, Upgrade::Bag);
        run.buy(1, Upgrade::Bag);
        assert_eq!(run.scrap, 1);
        assert_eq!((run.crew[0].bag_size(), run.crew[1].bag_size()), (4, 6));
    }

    #[test]
    fn the_run_ends_when_no_stop_is_in_reach() {
        let mut run = Run::new(1, 2);
        run.coal = 1;
        run.finish_trip(false);
        assert_eq!(run.ending, Some(Ending::OutOfCoal));
        let mut run = Run::new(1, 1);
        run.coal = 1;
        run.finish_trip(false);
        assert_eq!(run.ending, None);
    }

    #[test]
    fn it_wears_a_coat_only_when_there_are_two() {
        for (players, expected) in [(1, false), (2, true)] {
            let mut run = Run::new_two_trips_in(1, players);
            for _ in 0..3 {
                run.pass_tunnel(NOBODY);
            }
            assert!(
                matches!(run.intruder, Some(Intruder::Loose { in_a_coat, .. }) if in_a_coat == expected)
            );
        }
    }
}
