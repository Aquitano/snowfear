//! The state of one playthrough and the rules that do not need the world around them.

use bevy::prelude::*;

use crate::{
    gear::Gear,
    guest::Guest,
    haunt::{Haunt, Intruder},
    stops::Stop,
    train::{CARS, Cost, FOUND, Kind, Place},
    wardrobe::Skin,
};

pub const LEG_SECONDS: f32 = 42.0;
pub const CROSSING_SECONDS: f32 = 58.0;
const CROSSING_COAL: u32 = 6;
/// What it takes to open the second car, and then the third.
const DOORS: [Cost; CARS - 1] = [Cost { wood: 6, scrap: 4 }, Cost { wood: 10, scrap: 8 }];
const PLOUGH_SCRAP: u32 = 14;
/// How much warmth somebody can hold in an empty train.
const BARE: f32 = 80.0;
/// Each thing in the bag counts this much in the stores.
pub const PER_LOAD: u32 = 2;
const FIRST_HOUR: f32 = 9.0;
/// Tiles per second lost for each thing in the bag.
pub const LOAD_DRAG: f32 = 0.22;

/// The players, after the bands around their arms. Alone, nobody has a name.
pub const NAMES: [&str; 2] = ["Amber", "Teal"];

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    Title,
    /// The scene before the first run.
    Opening,
    Playing,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Loot {
    Coal,
    Wood,
    Scrap,
    Flare,
    FireCan,
    /// Something for the train.
    Find(Kind),
}

impl Loot {
    pub fn name(self) -> String {
        match self {
            Loot::Coal => "coal".into(),
            Loot::Wood => "wood".into(),
            Loot::Scrap => "scrap".into(),
            Loot::Flare => "a flare".into(),
            Loot::FireCan => "a fire can".into(),
            Loot::Find(Kind::Boots) => "a pair of boots".into(),
            Loot::Find(kind) => format!("a {}", kind.make().name),
        }
    }

    /// Whether it stood in the train of the run before this one.
    pub fn is_from_last_train(self, run: &Run) -> bool {
        matches!(self, Loot::Find(kind) if run.from_last_train == Some(kind))
    }

    /// Gear hangs on the belt and takes no room in the bag.
    pub fn gear(self) -> Option<Gear> {
        match self {
            Loot::Flare => Some(Gear::Flare),
            Loot::FireCan => Some(Gear::FireCan),
            Loot::Coal | Loot::Wood | Loot::Scrap | Loot::Find(_) => None,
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
pub enum Ending {
    OutOfCoal,
    Taken,
    Frozen,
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
    pub const ALL: [Upgrade; 5] = [
        Upgrade::Gear(Gear::Flare),
        Upgrade::Gear(Gear::FireCan),
        Upgrade::Bag,
        Upgrade::Lining,
        Upgrade::Cleats,
    ];

    pub fn cost(self) -> u32 {
        match self {
            Upgrade::Gear(Gear::Flare) => 1,
            Upgrade::Gear(Gear::FireCan) => 2,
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
    /// Bleeds until a fire closes it.
    pub is_wounded: bool,
    pub bag: Vec<Loot>,
    /// On the belt, in the order of `Gear::ALL`.
    pub gear: [u32; 2],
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
            warmth: BARE,
            frostbite: 0.0,
            is_wounded: false,
            bag: Vec::new(),
            gear: [0; 2],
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

/// Something that stands in the train.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belonging {
    /// Stays the same wherever it goes.
    pub id: u32,
    pub kind: Kind,
    pub place: Place,
    /// Who built or unpacked it. Only they can tell it from a copy.
    pub owner: usize,
    /// Which of the details of its kind it has.
    pub mark: usize,
    /// Somebody is carrying it to another place.
    pub is_lifted: bool,
}

impl Belonging {
    pub fn car(&self) -> usize {
        self.place.car(self.kind)
    }

    pub fn tile(&self) -> Vec2 {
        self.place.pos(self.kind).tile
    }

    /// Whether something can take its shape.
    pub fn can_be_copied(&self) -> bool {
        !self.is_lifted && !self.kind.make().marks.is_empty()
    }
}

#[derive(Resource, Debug)]
pub struct Run {
    pub coal: u32,
    pub wood: u32,
    pub scrap: u32,
    /// One or two players.
    pub crew: Vec<Person>,
    /// What each of them looks like.
    pub skins: Vec<Skin>,
    /// Hours since the midnight before the run began.
    pub hour: f32,
    /// Expeditions finished, with or without loot.
    pub trips: u32,
    pub visits: [u32; 3],
    pub journey: Journey,
    pub intruder: Option<Intruder>,
    /// What it did last time, so that the next one does something else.
    pub last_haunt: Option<Haunt>,
    /// Seconds until a wrong fire takes the next piece of coal.
    pub eats_in: f32,
    pub belongings: Vec<Belonging>,
    next_id: u32,
    /// Brought home and not put anywhere yet.
    pub unpacked: Vec<Kind>,
    /// Something from the train of the last run. It turns up somewhere.
    pub from_last_train: Option<Kind>,
    /// Tunnels passed in this run.
    pub tunnels: u32,
    pub cars_open: usize,
    /// What has been brought to the door of the next car already.
    pub paid: Cost,
    pub has_bar: bool,
    pub storeroom_open: bool,
    pub plough: bool,
    pub ending: Option<Ending>,
    pub guest: Guest,
    pub rng: fastrand::Rng,
}

impl Run {
    pub fn new(seed: u64, players: usize) -> Self {
        let share = players as u32;
        let mut run = Self {
            coal: 4 * share,
            wood: 0,
            scrap: 0,
            crew: vec![Person::new(); players],
            skins: Skin::ALL[..players].to_vec(),
            hour: FIRST_HOUR,
            trips: 0,
            visits: [0; 3],
            journey: Journey::Rolling,
            intruder: None,
            last_haunt: None,
            eats_in: 0.0,
            belongings: vec![Belonging {
                id: 0,
                kind: Kind::Stove,
                place: Place::new(0, 0),
                owner: 0,
                mark: 0,
                is_lifted: false,
            }],
            next_id: 1,
            unpacked: Vec::new(),
            from_last_train: None,
            tunnels: 0,
            cars_open: 1,
            paid: Cost::default(),
            has_bar: false,
            storeroom_open: false,
            plough: false,
            ending: None,
            guest: Guest::default(),
            rng: fastrand::Rng::with_seed(seed),
        };
        for person in &mut run.crew {
            person.gear = [1, 0];
        }
        run
    }

    /// Starts after two quiet trips, for playing the later part again.
    pub fn new_two_trips_in(seed: u64, players: usize) -> Self {
        let mut run = Self {
            wood: 4 * players as u32,
            scrap: 4 * players as u32,
            hour: FIRST_HOUR + 10.0,
            trips: 2,
            visits: [1, 1, 0],
            cars_open: 2,
            has_bar: true,
            intruder: Some(Intruder::Aboard),
            ..Self::new(seed, players)
        };
        for (who, person) in run.crew.iter_mut().enumerate() {
            person.gear = if who == 0 { [3, 1] } else { [1, 2] };
        }
        for (kind, x, y) in [
            (Kind::Stool, 2, 4),
            (Kind::Bunk, 0, 2),
            (Kind::Table, 0, 5),
            (Kind::Cactus, 3, 3),
            (Kind::Stove, 0, 10),
            (Kind::Workbench, 0, 12),
        ] {
            run.settle(kind, Place::new(x, y), 0);
        }
        run
    }

    pub fn is_together(&self) -> bool {
        self.crew.len() > 1
    }

    /// The band around someone's arms. Alone there is nobody to tell apart.
    pub fn band(&self, who: usize) -> Option<u8> {
        self.is_together().then_some(who as u8)
    }

    /// Two people need twice as much of everything.
    fn for_everyone(&self, amount: u32) -> u32 {
        amount * self.crew.len() as u32
    }

    /// What the door of the next car takes in all.
    pub fn door_cost(&self) -> Cost {
        let cost = DOORS[(self.cars_open - 1).min(DOORS.len() - 1)];
        Cost {
            wood: self.for_everyone(cost.wood),
            scrap: self.for_everyone(cost.scrap),
        }
    }

    pub fn door_still_takes(&self) -> Cost {
        let whole = self.door_cost();
        Cost {
            wood: whole.wood - self.paid.wood,
            scrap: whole.scrap - self.paid.scrap,
        }
    }

    /// Brings what there is to the frozen door. Says whether that opened it.
    pub fn work_on_door(&mut self) -> bool {
        let missing = self.door_still_takes();
        let (wood, scrap) = (missing.wood.min(self.wood), missing.scrap.min(self.scrap));
        self.wood -= wood;
        self.scrap -= scrap;
        self.paid.wood += wood;
        self.paid.scrap += scrap;
        let is_done = self.door_still_takes() == Cost::default();
        if is_done {
            self.cars_open += 1;
            self.paid = Cost::default();
            if self.cars_open == 2 {
                self.unpacked.push(Kind::Radio);
            }
        }
        is_done
    }

    pub fn plough_scrap(&self) -> u32 {
        self.for_everyone(PLOUGH_SCRAP)
    }

    /// Every stove after the first burns one more.
    pub fn coal_cost(&self, to: Destination) -> u32 {
        let stoves = self
            .belongings
            .iter()
            .filter(|thing| thing.kind == Kind::Stove);
        let more = (stoves.count() as u32).saturating_sub(1);
        more + self.for_everyone(match to {
            Destination::Stop(stop) => stop.coal(),
            Destination::Gap => CROSSING_COAL,
        })
    }

    pub fn is_heated(&self, car: usize) -> bool {
        self.belongings
            .iter()
            .any(|thing| thing.kind == Kind::Stove && !thing.is_lifted && thing.car() == car)
    }

    pub fn belonging(&self, id: u32) -> Option<&Belonging> {
        self.belongings.iter().find(|thing| thing.id == id)
    }

    pub fn belonging_mut(&mut self, id: u32) -> Option<&mut Belonging> {
        self.belongings.iter_mut().find(|thing| thing.id == id)
    }

    /// Puts something new into the train.
    pub fn settle(&mut self, kind: Kind, place: Place, owner: usize) -> Belonging {
        let marks = kind.make().marks.len().max(1);
        let thing = Belonging {
            id: self.next_id,
            kind,
            place,
            owner,
            mark: self.rng.usize(0..marks),
            is_lifted: false,
        };
        self.next_id += 1;
        self.belongings.push(thing);
        thing
    }

    pub fn can_afford(&self, cost: Cost) -> bool {
        self.wood >= cost.wood && self.scrap >= cost.scrap
    }

    /// Something that stood in this train, for the next run to find. The radio always waits in the
    /// second car.
    pub fn a_memory(&mut self) -> Option<Kind> {
        let finds: Vec<Kind> = self
            .belongings
            .iter()
            .map(|thing| thing.kind)
            .filter(|kind| FOUND.contains(kind) && *kind != Kind::Radio)
            .collect();
        self.rng.choice(&finds).copied()
    }

    /// Finds that are nowhere in the train, so they can still turn up.
    pub fn still_out_there(&self) -> Vec<Kind> {
        let is_home = |kind: &Kind| {
            self.unpacked.contains(kind)
                || self.belongings.iter().any(|thing| thing.kind == *kind)
                || self
                    .crew
                    .iter()
                    .any(|person| person.bag.contains(&Loot::Find(*kind)))
        };
        let is_behind_the_door = |kind: &Kind| *kind == Kind::Radio && self.cars_open == 1;
        FOUND
            .into_iter()
            .filter(|kind| !is_home(kind) && !is_behind_the_door(kind))
            .collect()
    }

    /// A furnished train keeps people warmer.
    pub fn max_warmth(&self, who: usize) -> f32 {
        let comfort: f32 = self
            .belongings
            .iter()
            .filter(|thing| thing.id > 0)
            .map(|thing| thing.kind.make().comfort)
            .sum();
        (BARE + comfort).min(100.0) - self.crew[who].frostbite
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

    /// What the nearest stop costs.
    pub fn least_coal(&self) -> u32 {
        self.coal_cost(Destination::Stop(Stop::Halt))
    }

    /// Whether the coal does not even take the train to the nearest stop, with what is in this bag.
    pub fn is_stranded(&self, bag: &[Loot]) -> bool {
        let brought = bag.iter().filter(|loot| **loot == Loot::Coal).count() as u32;
        self.coal + brought * PER_LOAD < self.least_coal()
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
                Loot::Coal => self.coal += PER_LOAD,
                Loot::Wood => self.wood += PER_LOAD,
                Loot::Scrap => self.scrap += PER_LOAD,
                Loot::Find(kind) => self.unpacked.push(kind),
                Loot::Flare | Loot::FireCan => {}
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
        if self.is_stranded(&[]) {
            self.ending = Some(Ending::OutOfCoal);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alone_everything_costs_half_of_what_it_does_with_two() {
        let (alone, together) = (Run::new(1, 1), Run::new(1, 2));
        for to in Stop::ALL
            .map(Destination::Stop)
            .into_iter()
            .chain([Destination::Gap])
        {
            assert_eq!(together.coal_cost(to), 2 * alone.coal_cost(to));
        }
        assert_eq!(together.coal, 2 * alone.coal);
        assert_eq!(together.door_cost().wood, 2 * alone.door_cost().wood);
    }

    #[test]
    fn a_door_takes_what_there_is_until_it_opens() {
        let mut run = Run::new(1, 1);
        (run.wood, run.scrap) = (4, 9);
        assert!(!run.work_on_door());
        assert_eq!((run.wood, run.scrap), (0, 5));
        assert_eq!(run.door_still_takes(), Cost { wood: 2, scrap: 0 });
        run.wood = 3;
        assert!(run.work_on_door());
        assert_eq!((run.wood, run.cars_open, run.paid), (1, 2, Cost::default()));
        assert!(!run.is_heated(1));
        assert_eq!(run.unpacked, [Kind::Radio]);
    }

    #[test]
    fn every_stove_but_the_first_burns_coal() {
        let mut run = Run::new(1, 1);
        let halt = Destination::Stop(Stop::Halt);
        let before = run.coal_cost(halt);
        run.settle(Kind::Stove, Place::new(0, 10), 0);
        assert!(run.is_heated(1));
        assert_eq!(run.coal_cost(halt), before + 1);
    }

    #[test]
    fn a_furnished_train_holds_more_warmth() {
        let mut run = Run::new(1, 1);
        assert_eq!(run.max_warmth(0), BARE);
        run.settle(Kind::Stool, Place::new(2, 4), 0);
        assert_eq!(run.max_warmth(0), BARE + 3.0);
        for kind in FOUND {
            run.settle(kind, Place::new(2, 5), 0);
        }
        assert_eq!(run.max_warmth(0), 100.0);
        assert!(run.still_out_there().is_empty());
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
}
