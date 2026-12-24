//! The state of one round and the rules that do not need the world around them.

use bevy::prelude::*;

use crate::{
    arms::{Gun, Held},
    haunt::{Haunt, Intruder},
    learn::{Card, Perk, Recipe},
    legacy::Legacy,
    rival::Rival,
    stops::Stop,
    train::{CARS, Cost, FOUND, Kind, Place},
    wardrobe::Skin,
};

pub const LEG_SECONDS: f32 = 42.0;
/// What it takes to open the second car, and then the third.
const DOORS: [Cost; CARS - 1] = [
    Cost { wood: 8, scrap: 6 },
    Cost {
        wood: 14,
        scrap: 14,
    },
];
const HOLDS_WARMTH: f32 = 100.0;
const FIRST_HOUR: f32 = 13.6;
const BAG: usize = 10;
/// Tiles per second.
const WALKS: f32 = 3.75;
/// Tiles per second lost for each thing in the bag.
const LOAD_DRAG: f32 = 0.085;
/// How hot the fire can get, and from where on it is white.
pub const HOTTEST: f32 = 100.0;
pub const WHITE_HOT: f32 = 72.0;
const COAL_HEATS: f32 = 15.0;
/// Heat lost each second on the way, and at a stop.
const COOLS: f32 = 1.55;
const COOLS_AT_A_STOP: f32 = 0.45;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    Title,
    /// The scene before the first round.
    Opening,
    Playing,
    Over,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Loot {
    Coal,
    Wood,
    Scrap,
    /// Still glows. Enough of them teach something.
    Ember,
    Rounds,
    Flare,
    /// Something for the train.
    Find(Kind),
    /// A drawing of something that can be made.
    Drawing(Recipe),
}

impl Loot {
    /// Everything else goes on the belt or into a pocket.
    pub fn goes_in_the_bag(self) -> bool {
        matches!(self, Loot::Coal | Loot::Wood | Loot::Scrap)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Journey {
    /// Under way without a destination, behind the title.
    Rolling,
    Leg {
        to: Stop,
        left: f32,
    },
    Docked(Stop),
}

/// A stop that can be chosen now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fork {
    pub stop: Stop,
    /// They stand in a line there and wait.
    pub has_a_queue: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    Frozen,
    Killed,
    /// Still on the other train when the tracks split.
    CarriedOff,
    /// The one who drove it is dead.
    TookTheSeat,
}

/// The one who plays, and what they have with them.
#[derive(Clone, Debug)]
pub struct Person {
    pub warmth: f32,
    /// Bleeds until a fire closes it.
    pub is_wounded: bool,
    pub bag: Vec<Loot>,
    pub flares: u32,
    pub guns: Vec<Held>,
    /// Which of the guns is in the hand.
    pub hand: usize,
    /// Seconds until the gun is loaded.
    pub loading: f32,
    /// The second heart has been used.
    pub got_up: bool,
}

impl Default for Person {
    fn default() -> Self {
        Self {
            warmth: HOLDS_WARMTH,
            is_wounded: false,
            bag: Vec::new(),
            flares: 2,
            guns: Vec::new(),
            hand: 0,
            loading: 0.0,
            got_up: false,
        }
    }
}

impl Person {
    pub fn gun(&self) -> Option<Held> {
        self.guns.get(self.hand).copied()
    }
}

/// Something that stands in the train.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belonging {
    /// Stays the same wherever it goes.
    pub id: u32,
    pub kind: Kind,
    pub place: Place,
    /// Which of the details of its kind it has.
    pub mark: usize,
    /// Somebody is carrying it to another place.
    pub is_lifted: bool,
    /// What has been put into it so far.
    pub paid: Cost,
    /// Blows it has taken.
    pub cracks: u8,
}

impl Belonging {
    pub fn car(&self) -> usize {
        self.place.car(self.kind)
    }

    pub fn tile(&self) -> Vec2 {
        self.place.pos(self.kind).tile
    }

    pub fn is_built(&self) -> bool {
        self.paid == self.kind.make().cost
    }

    /// Whether something can take its shape.
    pub fn can_be_copied(&self) -> bool {
        self.is_built() && !self.is_lifted && !self.kind.make().marks.is_empty()
    }
}

/// Something that is being made on a bench.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Job {
    pub recipe: Recipe,
    pub paid: Cost,
}

/// Something unfinished that takes wood and scrap.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Socket {
    Thing(u32),
    /// The frozen door to the next car.
    Door,
    /// What lies on this kind of bench.
    Job(Kind),
}

/// Told at the end.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Tally {
    pub kills: u32,
    pub cars_cut: u32,
    pub coal_burnt: u32,
}

#[derive(Resource, Debug)]
pub struct Run {
    pub coal: u32,
    pub wood: u32,
    pub scrap: u32,
    pub rounds: u32,
    pub me: Person,
    /// The one who plays, and the one who drives the train behind.
    pub skins: [Skin; 2],
    /// Hours since the midnight before the round began.
    pub hour: f32,
    /// Stops left behind.
    pub trips: u32,
    pub journey: Journey,
    pub forks: Vec<Fork>,
    /// 0 is ash.
    pub heat: f32,
    pub rival: Rival,
    pub intruder: Option<Intruder>,
    /// What it did last time, so that the next one does something else.
    pub last_haunt: Option<Haunt>,
    pub belongings: Vec<Belonging>,
    next_id: u32,
    /// Brought home and not put anywhere yet.
    pub unpacked: Vec<Kind>,
    /// Tunnels passed in this round.
    pub tunnels: u32,
    pub cars_open: usize,
    /// What has been put into the door of the next car already.
    pub door_paid: Cost,
    /// One for each of the two benches.
    pub jobs: [Option<Job>; 2],
    /// Recipes that can be made, and those that have been.
    pub known: Vec<Recipe>,
    pub made: Vec<Recipe>,
    pub perks: Vec<Perk>,
    /// Kinds of things that can be built.
    pub plans: Vec<Kind>,
    pub level: u32,
    pub embers: u32,
    /// Things to learn that have not been chosen yet.
    pub lessons: u32,
    pub cards: Vec<Card>,
    pub ending: Option<Ending>,
    /// Something else writes on the ticket in the corner.
    pub is_lied_to: bool,
    pub tally: Tally,
    pub legacy: Legacy,
    pub rng: fastrand::Rng,
}

impl Run {
    pub fn new(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self {
            coal: 5,
            wood: 0,
            scrap: 0,
            rounds: 0,
            me: Person::default(),
            skins: [Skin::Lineman, Skin::Officer],
            hour: FIRST_HOUR,
            trips: 0,
            journey: Journey::Rolling,
            forks: Vec::new(),
            heat: 34.0,
            rival: Rival::new(legacy),
            intruder: None,
            last_haunt: None,
            belongings: vec![Belonging {
                id: 0,
                kind: Kind::Stove,
                place: Place::new(0, 0),
                mark: 0,
                is_lifted: false,
                paid: Cost::default(),
                cracks: 0,
            }],
            next_id: 1,
            unpacked: Vec::new(),
            tunnels: 0,
            cars_open: 1,
            door_paid: Cost::default(),
            jobs: [None; 2],
            known: vec![Recipe::Nailer, Recipe::Edge, Recipe::Flares],
            made: Vec::new(),
            perks: Vec::new(),
            plans: vec![Kind::Workbench],
            level: 1,
            embers: 0,
            // Whoever has been here before remembers something.
            lessons: u32::from(legacy.rounds > 0),
            cards: Vec::new(),
            ending: None,
            is_lied_to: false,
            tally: Tally::default(),
            legacy,
            rng: fastrand::Rng::with_seed(seed),
        };
        run.deal_forks();
        run
    }

    /// Starts in the middle of a round, for playing the later part again.
    pub fn new_later(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self::new(seed, legacy);
        run.coal = 12;
        run.wood = 14;
        run.scrap = 16;
        run.rounds = 60;
        run.trips = 4;
        run.level = 4;
        run.hour += 9.0;
        run.heat = 60.0;
        run.lessons = 2;
        run.rival.gap = 45.0;
        run.rival.cars = 2;
        run.rival.meetings = 1;
        run.me.flares = 4;
        for (kind, x, y) in [
            (Kind::Workbench, 0, 3),
            (Kind::Press, 3, 3),
            (Kind::Stand, 0, 6),
            (Kind::Cactus, 3, 5),
        ] {
            run.settle(kind, Place::new(x, y), kind.make().cost);
        }
        run.plans = vec![Kind::Workbench, Kind::Press, Kind::Stand, Kind::Watchdog];
        run.known
            .extend([Recipe::Drum, Recipe::Barrel, Recipe::Scattergun]);
        run.take_gun(Gun::Nailer);
        run.made.push(Recipe::Nailer);
        run
    }

    /// Starts right before the last fight.
    pub fn new_last(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self::new_later(seed, legacy);
        run.trips = 7;
        run.level = 8;
        run.rounds = 160;
        run.lessons = 5;
        run.rival.cars = 1;
        run.rival.meetings = 2;
        run.rival.gap = 14.0;
        run.settle(Kind::Watchdog, Place::new(3, 8), Kind::Watchdog.make().cost);
        for recipe in [Recipe::Scattergun, Recipe::Drum] {
            run.finish_recipe(recipe);
        }
        run
    }

    pub fn has(&self, perk: Perk) -> bool {
        self.perks.contains(&perk)
    }

    pub fn count(&self, perk: Perk) -> usize {
        self.perks.iter().filter(|other| **other == perk).count()
    }

    pub fn has_made(&self, recipe: Recipe) -> bool {
        self.made.contains(&recipe)
    }

    pub fn has_built(&self, kind: Kind) -> bool {
        self.belongings
            .iter()
            .any(|thing| thing.kind == kind && thing.is_built())
    }

    // The fire.

    pub fn is_burning(&self) -> bool {
        self.heat > 0.0
    }

    /// How fast the train wants to run, 1 is a good steady fire.
    pub fn pace(&self) -> f32 {
        match self.heat {
            WHITE_HOT.. => 2.0,
            28.0.. => 1.0,
            heat => 0.4 + 0.6 * heat / 28.0,
        }
    }

    pub fn can_stoke(&self) -> bool {
        self.heat < HOTTEST - 1.0
    }

    pub fn stoke(&mut self) {
        let stoker = 1.0 + 0.4 * self.count(Perk::Stoker) as f32;
        self.heat = (self.heat + COAL_HEATS * stoker).min(HOTTEST);
        self.tally.coal_burnt += 1;
    }

    pub fn cool_down(&mut self, dt: f32) {
        let eaten = match self.haunt() {
            Some(Haunt::Fire { .. }) => 2.4,
            _ => 1.0,
        };
        let loses = match self.journey {
            Journey::Docked(_) => COOLS_AT_A_STOP,
            // A white fire eats twice as much.
            _ if self.heat >= WHITE_HOT => COOLS * 2.2,
            _ => COOLS,
        };
        self.heat = (self.heat - loses * eaten * dt).max(0.0);
    }

    // Bodies.

    pub fn bag_size(&self) -> usize {
        BAG + 6 * self.count(Perk::Pockets)
    }

    pub fn is_bag_full(&self) -> bool {
        self.me.bag.len() >= self.bag_size()
    }

    /// Tiles per second.
    pub fn walking_speed(&self) -> f32 {
        let base = WALKS + 0.4 * self.count(Perk::Legs) as f32;
        let stiff = if self.warmth_share() < 25.0 { 0.9 } else { 1.0 };
        (base - LOAD_DRAG * self.me.bag.len() as f32) * stiff
    }

    /// A furnished train keeps people warmer.
    pub fn max_warmth(&self) -> f32 {
        let comfort: f32 = self
            .belongings
            .iter()
            .filter(|thing| thing.is_built())
            .map(|thing| thing.kind.make().comfort)
            .sum();
        HOLDS_WARMTH + comfort + 25.0 * self.count(Perk::Skin) as f32
    }

    /// How much of the warmth is left, out of 100.
    pub fn warmth_share(&self) -> f32 {
        (100.0 * self.me.warmth / self.max_warmth()).max(0.0)
    }

    pub fn warm(&mut self, by: f32) {
        self.me.warmth = (self.me.warmth + by).min(self.max_warmth());
    }

    /// What one blow with the bar does.
    pub fn blow(&self) -> f32 {
        let edge = if self.has_made(Recipe::Edge) {
            2.0
        } else {
            0.0
        };
        let spike = if self.has_made(Recipe::Spike) {
            3.0
        } else {
            0.0
        };
        (3.0 + edge + spike) * (1.0 + 0.5 * self.count(Perk::Hands) as f32)
    }

    pub fn take_gun(&mut self, gun: Gun) {
        if self.me.guns.iter().any(|held| held.gun == gun) {
            return;
        }
        let loaded = gun.holds(self);
        self.me.guns.push(Held { gun, loaded });
        self.me.hand = self.me.guns.len() - 1;
    }

    // Learning.

    pub fn embers_needed(&self) -> u32 {
        3 + 2 * self.level + self.level * self.level / 4
    }

    /// Says whether that was enough for the next level.
    pub fn take_ember(&mut self) -> bool {
        self.embers += 1;
        let is_enough = self.embers >= self.embers_needed();
        if is_enough {
            self.embers = 0;
            self.level += 1;
            self.lessons += 1;
        }
        is_enough
    }

    // Building.

    pub fn door_cost(&self) -> Cost {
        DOORS[(self.cars_open - 1).min(DOORS.len() - 1)]
    }

    pub fn job(&self, bench: Kind) -> Option<Job> {
        self.jobs[usize::from(bench == Kind::Stand)]
    }

    pub fn job_mut(&mut self, bench: Kind) -> &mut Option<Job> {
        &mut self.jobs[usize::from(bench == Kind::Stand)]
    }

    /// What something unfinished costs in all, and what is in it. Nothing for what is finished.
    pub fn project(&self, socket: Socket) -> Option<(Cost, Cost)> {
        let (cost, paid) = match socket {
            Socket::Thing(id) => {
                let thing = self.belonging(id)?;
                (thing.kind.make().cost, thing.paid)
            }
            Socket::Door if self.cars_open < CARS => (self.door_cost(), self.door_paid),
            Socket::Door => return None,
            Socket::Job(bench) => {
                let job = self.job(bench)?;
                (job.recipe.cost(), job.paid)
            }
        };
        (cost != paid).then_some((cost, paid))
    }

    /// Puts one piece in. Says whether it was the last one.
    pub fn pay(&mut self, socket: Socket, loot: Loot) -> bool {
        let Some((cost, _)) = self.project(socket) else {
            return false;
        };
        let paid = match socket {
            Socket::Thing(id) => match self.belonging_mut(id) {
                Some(thing) => &mut thing.paid,
                None => return false,
            },
            Socket::Door => &mut self.door_paid,
            Socket::Job(bench) => match self.job_mut(bench) {
                Some(job) => &mut job.paid,
                None => return false,
            },
        };
        match loot {
            Loot::Wood => paid.wood = (paid.wood + 1).min(cost.wood),
            _ => paid.scrap = (paid.scrap + 1).min(cost.scrap),
        }
        *paid == cost
    }

    pub fn finish_recipe(&mut self, recipe: Recipe) {
        if !recipe.can_be_repeated() && !self.has_made(recipe) {
            self.made.push(recipe);
        }
        match recipe {
            Recipe::Flares => self.me.flares += 3,
            _ => {
                if let Some(gun) = recipe.gun() {
                    self.take_gun(gun);
                    self.plan(Kind::Press);
                }
            }
        }
    }

    /// Something new that can be built. Says whether it is news.
    pub fn plan(&mut self, kind: Kind) -> bool {
        let is_new = !self.plans.contains(&kind);
        if is_new {
            self.plans.push(kind);
        }
        is_new
    }

    pub fn stock(&mut self, loot: Loot) -> Option<&mut u32> {
        match loot {
            Loot::Coal => Some(&mut self.coal),
            Loot::Wood => Some(&mut self.wood),
            Loot::Scrap => Some(&mut self.scrap),
            Loot::Rounds => Some(&mut self.rounds),
            _ => None,
        }
    }

    pub fn belonging(&self, id: u32) -> Option<&Belonging> {
        self.belongings.iter().find(|thing| thing.id == id)
    }

    pub fn belonging_mut(&mut self, id: u32) -> Option<&mut Belonging> {
        self.belongings.iter_mut().find(|thing| thing.id == id)
    }

    /// Puts something new into the train.
    pub fn settle(&mut self, kind: Kind, place: Place, paid: Cost) -> Belonging {
        let marks = kind.make().marks.len().max(1);
        let thing = Belonging {
            id: self.next_id,
            kind,
            place,
            mark: self.rng.usize(0..marks),
            is_lifted: false,
            paid,
            cracks: 0,
        };
        self.next_id += 1;
        self.belongings.push(thing);
        thing
    }

    /// A blow against something in the train. Says whether it breaks.
    pub fn crack(&mut self, id: u32) -> bool {
        let Some(thing) = self.belonging_mut(id) else {
            return false;
        };
        thing.cracks += 1;
        if thing.cracks < 3 {
            return false;
        }
        thing.cracks = 0;
        let cost = thing.kind.make().cost;
        if cost == Cost::default() {
            self.belongings.retain(|other| other.id != id);
        } else {
            // Half of it is still good.
            thing.paid = Cost {
                wood: cost.wood / 2,
                scrap: cost.scrap / 2,
            };
        }
        self.warm(0.0);
        true
    }

    /// Finds that are nowhere in the train, so they can still turn up.
    pub fn still_out_there(&self) -> Vec<Kind> {
        FOUND
            .into_iter()
            .filter(|kind| !self.unpacked.contains(kind))
            .filter(|kind| self.belongings.iter().all(|thing| thing.kind != *kind))
            .collect()
    }

    /// Whether the player already knows their things well enough to destroy one.
    pub fn may_destroy(&self) -> bool {
        self.trips >= 1
    }

    // The line.

    /// Two or three stops lie ahead, never the one the train stands at.
    pub fn deal_forks(&mut self) {
        let here = match self.journey {
            Journey::Docked(stop) | Journey::Leg { to: stop, .. } => Some(stop),
            Journey::Rolling => None,
        };
        let mut stops: Vec<Stop> = Stop::ALL
            .into_iter()
            .filter(|stop| Some(*stop) != here)
            .collect();
        self.rng.shuffle(&mut stops);
        let trips = self.trips;
        self.forks = stops
            .into_iter()
            .take(3)
            .map(|stop| Fork {
                stop,
                has_a_queue: trips >= 3 && self.rng.f32() < 0.22,
            })
            .collect();
    }

    pub fn depart(&mut self, to: Stop) {
        if matches!(self.journey, Journey::Docked(_)) {
            self.finish_trip();
        }
        self.journey = Journey::Leg {
            to,
            left: LEG_SECONDS,
        };
    }

    /// Something may have got in. The first stop is quiet, and the second never is.
    fn finish_trip(&mut self) {
        self.trips += 1;
        let boards = match self.trips {
            0 | 1 => false,
            2 => true,
            _ => self.rng.f32() < 0.5,
        };
        if boards && self.intruder.is_none() {
            self.intruder = Some(Intruder::Aboard);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run() -> Run {
        Run::new(1, Legacy::default())
    }

    #[test]
    fn a_blueprint_is_done_with_its_last_piece() {
        let mut run = run();
        let bench = run.settle(Kind::Workbench, Place::new(0, 3), Cost::default());
        let socket = Socket::Thing(bench.id);
        let cost = Kind::Workbench.make().cost;
        assert!(!run.has_built(Kind::Workbench));
        for _ in 0..cost.wood {
            assert!(!run.pay(socket, Loot::Wood));
        }
        for piece in 1..=cost.scrap {
            assert_eq!(run.pay(socket, Loot::Scrap), piece == cost.scrap);
        }
        assert!(run.has_built(Kind::Workbench));
        assert_eq!(run.project(socket), None);
    }

    #[test]
    fn a_broken_machine_turns_back_into_half_a_blueprint() {
        let mut run = run();
        let cost = Kind::Press.make().cost;
        let press = run.settle(Kind::Press, Place::new(0, 3), cost);
        assert!(!run.crack(press.id) && !run.crack(press.id) && run.crack(press.id));
        let (whole, paid) = run.project(Socket::Thing(press.id)).unwrap();
        assert_eq!((whole, paid.scrap), (cost, cost.scrap / 2));
    }

    #[test]
    fn a_white_fire_is_fast_and_does_not_last() {
        let mut run = run();
        run.depart(Stop::Halt);
        run.heat = 50.0;
        let steady = run.pace();
        run.cool_down(1.0);
        let lost = 50.0 - run.heat;
        run.heat = 100.0;
        assert_eq!(run.pace(), 2.0 * steady);
        run.cool_down(1.0);
        assert!(100.0 - run.heat > 2.0 * lost);
        run.heat = 0.0;
        assert!(run.pace() < 0.5);
    }

    #[test]
    fn enough_embers_teach_something() {
        let mut run = run();
        let needed = run.embers_needed();
        for _ in 1..needed {
            assert!(!run.take_ember());
        }
        assert!(run.take_ember());
        assert_eq!((run.level, run.lessons, run.embers), (2, 1, 0));
        assert!(run.embers_needed() > needed);
    }
}
