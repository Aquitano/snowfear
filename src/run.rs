//! The state of one round and the rules that do not need the world around them.

use crate::dice::Dice;
use bevy::prelude::*;

use crate::{
    arms::{Gun, Held, Item, Part},
    country::weather,
    fire::Fire,
    goal::{Page, Wish},
    haunt::{Haunt, Intruder},
    learn::{Card, Perk, Recipe},
    legacy::{Legacy, Progress},
    pit::{Cart, Drill},
    rider::Rider,
    rival::Rival,
    station::Station,
    stops::{BossKind, Land, Stop, boss_kind},
    strangers::Stranger,
    throat::Throat,
    train::{CARS, CRATES, Compartment, Cost, FOUND, Kind, Place, car_at},
    trophies::Feats,
    tryout::Tries,
    upgrades::Upgrade,
    visitors::{Near, SOUND_LIMIT, Visitors},
    wardrobe::Skin,
};

/// How long a ride takes at the normal notch.
pub const LEG_SECONDS: f32 = 35.0;
const HOLDS_WARMTH: f32 = 100.0;
/// Early enough for two stops in daylight.
const FIRST_HOUR: f32 = 9.0;
const BAG: usize = 10;
/// Tiles per second.
const WALKS: f32 = 3.75;
const TOUGH_FROM: f32 = 1.3;
const TOUGHER_EACH: f32 = 0.2;
const TOUGHEST: f32 = 3.5;
/// A boss is so much tougher, which every upgrade of a weapon makes up for.
const BOSS_IS_TOUGHER: f32 = 1.4;
const LAST_IS_TOUGHER: f32 = 2.0;
const FRIENDS_TOUGHEN: f32 = 0.2;
const COLD_TOUGHENS: f32 = 0.25;
const COLD_HURTS: f32 = 0.15;
const BRUTAL_EACH: f32 = 0.12;
const MOST_BRUTAL: f32 = 2.2;
/// Tiles per second lost for each thing in the bag.
const LOAD_DRAG: f32 = 0.085;
pub const SLOTS: usize = 3;
/// With friends, so many pieces picked up out there are worth as much as an ember. Whoever carries the
/// coal home kills less.
const HAULED_FOR_AN_EMBER: u32 = 5;

#[derive(States, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Screen {
    #[default]
    Title,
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
    /// Two shared drawings found together at a facility. The crew chooses one.
    Blueprints(Recipe, Recipe),
    /// Something that is made already.
    Made(Recipe),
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

impl Journey {
    /// On the way there, with so many seconds to go.
    pub fn leg(to: Stop, left: f32) -> Self {
        Self::Leg { to, left }
    }
}

/// A stop that can be chosen now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fork {
    pub stop: Stop,
    /// They stand in a line there and wait.
    pub has_a_queue: bool,
    /// Optional hand-drawn branch, shown with the sketched route mark.
    pub pencil: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RouteRule {
    Quiet,
    Covered,
    Exposed,
    Frozen,
    Flooded,
}

/// Deterministic state for the optional flooded station. It lives in the run so co-op world checks
/// include the water level and power reroute.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct FloodedState {
    pub active: bool,
    pub powered: bool,
    pub level: u8,
    pub timer: f32,
}

impl Stop {
    pub fn rule(self) -> Option<RouteRule> {
        match self {
            Stop::Halt | Stop::Station => None,
            Stop::Lake => Some(RouteRule::Frozen),
            Stop::Flooded => Some(RouteRule::Flooded),
            stop => Some(match stop.land() {
                Land::Works => RouteRule::Quiet,
                Land::Woods => RouteRule::Covered,
                Land::Waste | Land::Ice => RouteRule::Exposed,
                Land::City | Land::Institute => RouteRule::Quiet,
            }),
        }
    }
}

impl Fork {
    /// What people say about it.
    pub fn hint(self) -> &'static str {
        if self.has_a_queue {
            "Many tracks in the snow. All of them end there."
        } else {
            self.stop.about()
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    Frozen,
    Killed,
    /// Still on the other train when the tracks split.
    CarriedOff,
    /// Outside when the train drove off, or on a car that somebody cut loose.
    LeftBehind,
    /// The guardian at the nuclear facility is dead.
    TookTheCore,
    /// A crew that made it past the opening stretch can bank its earnings.
    Retired,
    /// Ended early from the pause page.
    GaveUp,
}

/// What takes warmth.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Toll {
    Cold,
    /// Something in the train that draws the warmth out of a car.
    Drain,
    Strangers,
    Wound,
    Boiler,
}

impl Toll {
    pub const ALL: [Toll; 5] = [
        Toll::Cold,
        Toll::Drain,
        Toll::Strangers,
        Toll::Wound,
        Toll::Boiler,
    ];
}

/// The one who plays, and what they have with them.
#[derive(Clone, Debug)]
pub struct Person {
    pub warmth: f32,
    /// How much of what is missing each `Toll` has taken.
    pub tolls: [f32; Toll::ALL.len()],
    /// Bleeds until a fire closes it.
    pub is_wounded: bool,
    pub bag: Vec<Loot>,
    pub flares: u32,
    /// For all guns of this one, and for nobody else's.
    pub rounds: u32,
    pub guns: Vec<Held>,
    /// Parts that are on no weapon.
    pub loose: Vec<Part>,
    /// What they have made or been given. What is there for all of them, each of them has.
    pub made: Vec<Recipe>,
    /// What they are making, one for each kind of `BENCHES`. Several can work at the same one.
    pub jobs: [Option<Job>; BENCHES.len()],
    /// What is laid out and still takes pieces. The corner of the screen shows it.
    pub goal: Option<Wish>,
    /// What the page of things to make has shown them already.
    pub seen: Vec<Wish>,
    /// What the number keys bring into the hand.
    pub slots: [Option<Item>; SLOTS],
    /// Which of the slots is in the hand.
    pub hand: usize,
    /// Seconds until the gun is loaded.
    pub loading: f32,
    /// Has got up from the sickbed since the last stop.
    pub got_up: bool,
    /// Seconds of warmth left in the tin.
    pub tin: f32,
    /// Warmth that nobody can hold any more who has stood beside the core for too long.
    pub dose: f32,
    /// Not aboard.
    pub is_out: bool,
    /// Lies there until somebody comes, and what of.
    pub fallen: Option<Ending>,
    /// Was left behind. Has fallen as well, but nobody sees or reaches them until it is safe.
    pub is_gone: bool,
    /// What sits on their back.
    pub rider: Option<Rider>,
    /// How much warmer than they are a fire that lies makes them feel, out of 100.
    pub lie: f32,
    pub level: u32,
    pub embers: u32,
    /// Pieces they have picked up out there, for the embers these are worth.
    pub hauled: u32,
    pub perks: Vec<Perk>,
    /// How often each weapon of theirs has been upgraded between the rounds.
    pub forged: crate::legacy::rack::Levels,
    /// Things to learn that they have not chosen yet.
    pub lessons: u32,
    /// What they can choose from now, and what it was the last time.
    pub cards: Vec<Card>,
    pub last_cards: Vec<Card>,
    /// Somebody else has learnt what one of the cards was, and another one lies there now.
    pub has_new_card: bool,
    /// What they have done in this round that is worth remembering.
    pub feats: Feats,
}

impl Default for Person {
    fn default() -> Self {
        Self {
            warmth: HOLDS_WARMTH,
            tolls: [0.0; Toll::ALL.len()],
            is_wounded: false,
            bag: Vec::new(),
            flares: 0,
            rounds: 0,
            guns: Vec::new(),
            loose: Vec::new(),
            made: Vec::new(),
            jobs: [None; BENCHES.len()],
            goal: None,
            seen: Vec::new(),
            slots: [Some(Item::Bar), None, None],
            hand: 0,
            loading: 0.0,
            got_up: false,
            tin: 0.0,
            dose: 0.0,
            is_out: false,
            fallen: None,
            is_gone: false,
            rider: None,
            lie: 0.0,
            level: 1,
            embers: 0,
            hauled: 0,
            forged: default(),
            perks: Vec::new(),
            lessons: 0,
            cards: Vec::new(),
            last_cards: Vec::new(),
            has_new_card: false,
            feats: Feats::default(),
        }
    }
}

/// As many can play together.
pub const SEATS: usize = 4;

/// Where one of the players sits. It keeps its number for the whole round, whoever else leaves.
#[derive(Clone, Debug)]
struct Seat {
    /// Nobody while it is their turn, because then they are `Run::me`.
    person: Option<Person>,
    skin: Skin,
}

impl Person {
    pub fn count(&self, perk: Perk) -> usize {
        self.perks.iter().filter(|other| **other == perk).count()
    }

    pub fn item(&self) -> Option<Item> {
        self.slots[self.hand]
    }

    pub fn gun(&self) -> Option<Held> {
        let Some(Item::Gun(gun)) = self.item() else {
            return None;
        };
        self.held(gun)
    }

    pub fn held(&self, gun: Gun) -> Option<Held> {
        self.guns.iter().find(|held| held.gun == gun).copied()
    }

    pub fn held_mut(&mut self, gun: Gun) -> Option<&mut Held> {
        self.guns.iter_mut().find(|held| held.gun == gun)
    }

    pub fn has_made(&self, recipe: Recipe) -> bool {
        self.made.contains(&recipe)
    }

    /// How many of a part they have, on weapons and off them.
    fn count_part(&self, part: Part) -> usize {
        let fitted = self.guns.iter().filter(|held| held.has(part)).count();
        fitted + self.loose.iter().filter(|other| **other == part).count()
    }

    /// Whether another one is good for anything in their hands.
    pub fn can_use(&self, recipe: Recipe) -> bool {
        match recipe.part() {
            Some(part) => self.count_part(part) < self.guns.len(),
            None if recipe == Recipe::Rivets => !self.guns.is_empty(),
            None => !self.has_made(recipe),
        }
    }

    pub fn job(&self, bench: Kind) -> Option<Job> {
        let index = BENCHES.iter().position(|kind| *kind == bench)?;
        self.jobs[index]
    }

    pub fn job_mut(&mut self, bench: Kind) -> &mut Option<Job> {
        let index = BENCHES.iter().position(|kind| *kind == bench);
        &mut self.jobs[index.unwrap_or_default()]
    }

    /// Puts something new where the keys find it, if there is room. Says which slot it got.
    pub fn sling(&mut self, item: Item) -> Option<usize> {
        if self.slots.contains(&Some(item)) {
            return None;
        }
        // The right button strikes with the bar even if it has no slot.
        let place = |item: Option<Item>| self.slots.iter().position(|other| *other == item);
        let free = place(None).or(place(Some(Item::Bar)))?;
        self.slots[free] = Some(item);
        Some(free)
    }

    /// Puts something into a slot. What was in there goes where it came from.
    pub fn assign(&mut self, item: Item, slot: usize) {
        let held = self.item();
        let from = self.slots.iter().position(|other| *other == Some(item));
        let old = self.slots[slot].replace(item);
        if let Some(from) = from.filter(|from| *from != slot) {
            self.slots[from] = old;
        }
        // Moving the weapon in hand to a free slot takes the hand with it.
        if self.item().is_none() {
            self.hand = slot;
        }
        if self.item() != held {
            self.loading = 0.0;
        }
    }
}

/// Something that stands in the train.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belonging {
    /// Stays the same wherever it goes.
    pub id: u32,
    /// Who has placed it, even if somebody else moves it later. A watchdog uses their rounds. Nobody for
    /// what belongs to the train.
    pub builder: Option<usize>,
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

/// The kinds on which something can lie that is being made.
pub const BENCHES: [Kind; 3] = [Kind::Workbench, Kind::Stand, Kind::Forge];
/// What is left in a car right after the bang.
const BROKEN_ICE: f32 = 0.66;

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
    /// The radiator that wins the next car.
    Radiator,
    /// The place of something that makes the train better, and which level of it is built there.
    Upgrade(Upgrade, u8),
    /// What the piece was thrown at, even if the plan has changed before it lands, and whose it is.
    Job(usize, Recipe),
}

/// Told at the end.
#[derive(Default, Debug)]
pub struct Tally {
    /// Zero until the first ember. Keep crew earnings when a seat leaves.
    pub ember_level: u32,
    pub learned: Vec<Perk>,
    pub kills: u32,
    pub cars_cut: u32,
    pub coal_burnt: u32,
}

#[derive(Resource, Debug)]
pub struct Run {
    pub coal: u32,
    pub wood: u32,
    pub scrap: u32,
    /// The one whose turn it is. Between two steps that is the player at this computer.
    pub me: Person,
    /// Everybody who plays. The first seat is always taken.
    seats: [Option<Seat>; SEATS],
    /// The seat of the one whose turn it is.
    turn: usize,
    /// Who drives the train behind.
    pub driver: Skin,
    /// Hours since the midnight before the round began.
    pub hour: f32,
    /// Stops left behind.
    pub trips: u32,
    pub journey: Journey,
    /// Seconds left on the call back to the train.
    pub whistle: f32,
    pub forks: Vec<Fork>,
    /// The land that somebody has chosen to begin in. Nobody has in the first round of all.
    pub start: Option<Land>,
    /// Each boss that has fallen in this round, in that order.
    pub bosses_beaten: Vec<BossKind>,
    /// Where this round has been so far.
    pub been: Vec<Stop>,
    pub fire: Fire,
    pub rival: Rival,
    pub intruder: Option<Intruder>,
    /// What it did last time, so that the next one does something else.
    pub last_haunt: Option<Haunt>,
    /// The tunnel that does not end, while the train is in it, and the trip on which that was last.
    pub throat: Option<Throat>,
    pub swallowed_on: Option<u32>,
    /// The trip on which something last got on somebody's back.
    pub ridden_on: Option<u32>,
    /// The trip on which a fire last lied to somebody.
    pub lured_on: Option<u32>,
    pub belongings: Vec<Belonging>,
    next_id: u32,
    /// Brought home and not put anywhere yet.
    pub unpacked: Vec<Kind>,
    /// Tunnels passed in this round.
    pub tunnels: u32,
    /// Cars that have been won, the first one with them.
    pub cars_open: usize,
    /// What has been put into the radiator of the next car already.
    pub radiator_paid: Cost,
    /// How far each `Upgrade` is built, and what is in the place of its next level.
    pub upgrade_level: [u8; Upgrade::ALL.len()],
    pub upgrade_paid: [Cost; Upgrade::ALL.len()],
    /// How each car is switched on the board, and how much ice is in it, 0 to 1.
    pub heating: [bool; CARS],
    pub ice: [f32; CARS],
    /// Tiles with a crate that nobody has smashed yet.
    pub crates: Vec<IVec2>,
    /// Recipes that anybody aboard can make.
    pub known: Vec<Recipe>,
    /// The Observatory's repeating gust is part of the shared world state.
    pub observatory_gust: bool,
    pub observatory_gust_timer: f32,
    /// A facility drawing waiting for the crew's shared decision.
    pub blueprint_offer: Option<[Recipe; 2]>,
    pub flooded: FloodedState,
    pub cart: Cart,
    pub drill: Drill,
    /// There is no coal, and no wood was left either when it went.
    pub is_out_of_coal: bool,
    /// That has happened before in this round.
    pub has_run_dry: bool,
    /// Boards on the walls that somebody has burnt.
    pub panels_gone: usize,
    pub ending: Option<Ending>,
    /// Something else writes on the ticket in the corner.
    pub is_lied_to: bool,
    /// A window stands open, and the fire burns against the wind.
    pub is_draughty: bool,
    /// How far those have got who come to a train that stands for too long.
    pub visitors: Visitors,
    /// How much it snows on this ride and at the stop behind it, as `Motion::storm`.
    pub weather: f32,
    /// What has happened at the place that is on no map.
    pub station: Station,
    /// State of the second district at the current stop, shared by the crew.
    pub expedition: crate::expedition::Expedition,
    /// Field tools travel with the crew for this run.
    pub kit: crate::expedition::kit::Kit,
    /// Everybody rests, and time runs faster.
    pub is_resting: bool,
    /// How many of them do.
    pub resting: usize,
    pub tally: Tally,
    pub tries: Tries,
    pub legacy: Legacy,
    pub rng: fastrand::Rng,
}

impl Run {
    pub fn new(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self {
            coal: 8,
            wood: 0,
            scrap: 0,
            me: Person {
                goal: Some(Wish::Build(Kind::Workbench)),
                ..default()
            },
            seats: [const { None }; SEATS],
            turn: 0,
            driver: Skin::Officer,
            hour: FIRST_HOUR,
            trips: 0,
            journey: Journey::Rolling,
            whistle: 0.0,
            forks: Vec::new(),
            start: None,
            bosses_beaten: Vec::new(),
            been: Vec::new(),
            fire: Fire::dead(),
            rival: Rival::new(legacy),
            intruder: None,
            last_haunt: None,
            throat: None,
            swallowed_on: None,
            ridden_on: None,
            lured_on: None,
            belongings: vec![Belonging {
                id: 0,
                builder: None,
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
            radiator_paid: Cost::default(),
            upgrade_level: [0; Upgrade::ALL.len()],
            upgrade_paid: [Cost::default(); Upgrade::ALL.len()],
            heating: [true; CARS],
            ice: std::array::from_fn(|car| if car == 0 { 0.0 } else { 1.0 }),
            crates: CRATES.iter().map(|(cell, _)| *cell).collect(),
            known: vec![Recipe::Nailer, Recipe::Edge, Recipe::Rivets],
            observatory_gust: false,
            observatory_gust_timer: 0.0,
            blueprint_offer: None,
            flooded: FloodedState::default(),
            cart: Cart::default(),
            drill: Drill::default(),
            is_out_of_coal: false,
            has_run_dry: false,
            panels_gone: 0,
            ending: None,
            is_lied_to: false,
            is_draughty: false,
            visitors: Visitors::default(),
            weather: 0.0,
            station: Station::default(),
            expedition: default(),
            kit: default(),
            is_resting: false,
            resting: 0,
            tally: Tally::default(),
            tries: Tries::default(),
            legacy,
            rng: fastrand::Rng::with_seed(seed),
        };
        run.seat([Some(Skin::Lineman), None, None, None]);
        run.start_with(legacy.progress);
        run.deal_forks();
        run.see_all();
        run
    }

    pub fn start_with(&mut self, progress: Progress) {
        self.me.perks = progress.starting_skills();
        self.me.forged = progress.rack.levels();
        self.me.warmth = self.max_warmth();
        if !self.tries.started_late {
            self.me.lessons = u32::from(self.legacy.rounds > 0 && self.me.perks.is_empty());
        }
    }

    /// Practice the two ways out of Pit 4, alone or with a crew.
    pub fn new_at_pit(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self::new(seed, legacy);
        run.tries.is_used = true;
        run.tries.started_late = true;
        run.me.lessons = 0;
        run.me.goal = None;
        run.me.rounds = 36;
        run.finish_recipe(Recipe::Nailer);
        run.coal = 4;
        run.scrap = 2;
        run.fire = Fire::burning(run.most_fuel());
        run.tally.coal_burnt = 1;
        run
    }

    /// Starts in the middle of a round, for playing the later part again.
    pub fn new_later(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self::new(seed, legacy);
        run.tries.started_late = true;
        run.coal = 12;
        run.wood = 14;
        run.scrap = 16;
        run.me.rounds = 60;
        run.trips = 4;
        run.me.level = 4;
        run.hour = 22.6;
        run.fire = Fire::burning(45.0);
        run.me.lessons = 2;
        run.rival = Rival::new(legacy).resting();
        run.me.goal = None;
        for (kind, x, y) in [(Kind::Workbench, 0, 3), (Kind::Cactus, 3, 5)] {
            run.settle(kind, Place::new(x, y), kind.make().cost);
        }
        run.finish_recipe(Recipe::Nailer);
        run.take_flares(3);
        run.has_won(Compartment::Infirmary);
        run.see_all();
        run
    }

    /// As if this car, which has to be the next one, had been won long ago.
    fn has_won(&mut self, car: Compartment) {
        self.win_car();
        self.ice[car.car()] = 0.0;
        self.crates
            .retain(|cell| car_at(cell.y as f32) != car.car());
        if let Some((Loot::Made(prize), _)) = car.room().prize {
            self.finish_recipe(prize);
        }
    }

    /// Starts shortly before the other train comes.
    pub fn new_hunted(seed: u64, legacy: Legacy) -> Self {
        let mut run = Self::new_later(seed, legacy);
        run.me.level = 6;
        run.me.rounds = 140;
        run.coal = 16;
        run.me.lessons = 4;
        run.place(Kind::Watchdog, Place::new(0, 8), Kind::Watchdog.make().cost);
        run.has_won(Compartment::Armoury);
        for recipe in [Recipe::Scattergun, Recipe::Drum] {
            run.finish_recipe(recipe);
        }
        run.see_all();
        run
    }

    /// What somebody can make from the beginning is no news.
    fn see_all(&mut self) {
        for page in [Page::Build].into_iter().chain(BENCHES.map(Page::Station)) {
            self.see_wishes(page);
        }
    }

    /// The best thing that somebody does not have yet: the gun that the fewest of them have.
    pub fn best_prize(&mut self) -> Recipe {
        let owners = |gun: &Recipe| self.people().filter(|it| it.has_made(*gun)).count();
        let gun = [Recipe::Scattergun, Recipe::Longarm, Recipe::Organ]
            .into_iter()
            .filter(|gun| owners(gun) < self.players())
            .min_by_key(|gun| (owners(gun), self.favourite() != Some(*gun)));
        let parts = Part::ALL
            .map(Part::recipe)
            .into_iter()
            .filter(|recipe| self.people().any(|it| it.can_use(*recipe)));
        let parts: Vec<Recipe> = parts.collect();
        gun.or_else(|| self.rng.draw(&parts).copied())
            .unwrap_or(Recipe::Flares)
    }

    pub fn has_made(&self, recipe: Recipe) -> bool {
        self.me.has_made(recipe)
    }

    pub fn has_built(&self, kind: Kind) -> bool {
        self.belongings
            .iter()
            .any(|thing| thing.kind == kind && thing.is_built())
    }

    // Who plays.

    /// The numbers of the seats that are taken, from the first to the last. Whatever asks who plays
    /// asks this, and nothing else counts them.
    pub fn taken(&self) -> impl Iterator<Item = usize> + use<> {
        let is_taken = self.seats.each_ref().map(Option::is_some);
        (0..SEATS).filter(move |who| is_taken[*who])
    }

    pub fn players(&self) -> usize {
        self.taken().count()
    }

    /// Whoever sits there, if anybody does.
    pub fn person(&self, who: usize) -> Option<&Person> {
        let seat = self.seats.get(who)?.as_ref()?;
        Some(seat.person.as_ref().unwrap_or(&self.me))
    }

    fn person_mut(&mut self, who: usize) -> Option<&mut Person> {
        let seat = self.seats.get_mut(who)?.as_mut()?;
        Some(seat.person.as_mut().unwrap_or(&mut self.me))
    }

    /// Everybody who plays.
    pub fn people(&self) -> impl Iterator<Item = &Person> {
        self.taken().filter_map(|who| self.person(who))
    }

    /// Everybody but the one whose turn it is.
    pub fn others(&self) -> impl Iterator<Item = &Person> {
        let seats = self.seats.iter().flatten();
        seats.filter_map(|seat| seat.person.as_ref())
    }

    /// What the one whose turn it is looks like.
    pub fn skin(&self) -> Skin {
        self.seats[self.turn]
            .as_ref()
            .map_or(Skin::Lineman, |seat| seat.skin)
    }

    /// Names identify people in a shared round, so never take a crewmate's or the driver's.
    pub fn cycle_skin(&mut self, turn: i32, people: &[Skin]) -> bool {
        let skins = self.skins();
        let Some(seat) = &mut self.seats[self.turn] else {
            return false;
        };
        let Some(here) = people.iter().position(|skin| *skin == seat.skin) else {
            return false;
        };
        let count = people.len() as i32;
        for step in 1..count {
            let next = (here as i32 + step * turn).rem_euclid(count);
            let skin = people[next as usize];
            if skin != self.driver && !skins.contains(&Some(skin)) {
                seat.skin = skin;
                return true;
            }
        }
        false
    }

    /// What everybody looks like, by their seats.
    pub fn skins(&self) -> [Option<Skin>; SEATS] {
        self.seats
            .each_ref()
            .map(|it| it.as_ref().map(|it| it.skin))
    }

    /// What the words call whoever sits there, behind "the".
    pub fn name(&self, who: usize) -> &'static str {
        self.skins()[who].unwrap_or(Skin::Lineman).name()
    }

    /// These are the ones who play. Each of them has with them what the first one has.
    pub fn seat(&mut self, skins: [Option<Skin>; SEATS]) {
        self.turn_to(0);
        self.seats = std::array::from_fn(|who| {
            skins[who].map(|skin| Seat {
                person: (who != 0).then(|| self.me.clone()),
                skin,
            })
        });
    }

    /// Whoever sat there does not play any more. It must not be their turn. What was in their bag and in
    /// what they were making lies in the stores, and what was theirs alone goes with them.
    pub fn leave(&mut self, who: usize) {
        debug_assert_ne!(who, self.turn);
        let seat = self.seats[who].take();
        let Some(person) = seat.and_then(|seat| seat.person) else {
            return;
        };
        self.expedition.field.remove(who);
        // The crew has got that far, whoever is left. What one remembers of rounds alone is kept elsewhere.
        self.legacy.best_level = self.legacy.best_level.max(person.level);
        for loot in person.bag {
            if let Some(stock) = self.stock(loot) {
                *stock += 1;
            }
        }
        for job in person.jobs.into_iter().flatten() {
            self.take_back(job.paid);
        }
        // A watchdog that stands stays with them and is quiet from here on. But nobody should pay for one
        // that has no rounds from the beginning.
        let heir = self.taken().next();
        for thing in &mut self.belongings {
            if thing.builder == Some(who) && !thing.is_built() {
                thing.builder = heir;
            }
        }
        self.end_if_nobody_stands();
    }

    /// Those who lie there cannot do anything, so nothing else would ever ask.
    fn end_if_nobody_stands(&mut self) {
        let first = self.people().next().and_then(|person| person.fallen);
        if self.people().all(|person| person.fallen.is_some()) {
            self.ending = self.ending.or(first);
        }
    }

    pub fn turn(&self) -> usize {
        self.turn
    }

    /// From here on `me` is this player.
    pub fn turn_to(&mut self, who: usize) {
        // Nobody is in there if it is their turn already.
        let seat = self.seats[who].as_mut();
        let Some(next) = seat.and_then(|seat| seat.person.take()) else {
            return;
        };
        let before = std::mem::replace(&mut self.me, next);
        if let Some(seat) = &mut self.seats[self.turn] {
            seat.person = Some(before);
        }
        self.turn = who;
    }

    /// Does something as if it was this player's turn.
    pub fn on_turn_of(&mut self, who: usize, does: impl FnOnce(&mut Self)) {
        let turn = self.turn;
        self.turn_to(who);
        does(self);
        self.turn_to(turn);
    }

    /// Does the same for everybody who plays.
    pub fn for_each(&mut self, mut does: impl FnMut(&mut Self)) {
        let turn = self.turn;
        for who in self.taken() {
            self.turn_to(who);
            does(self);
        }
        self.turn_to(turn);
    }

    /// Two get half as much company again as one, and so on, but nobody needs more coal.
    pub fn for_two(&self, budget: u32) -> u32 {
        budget * (self.players() as u32 + 1) / 2
    }

    /// How much noise the works can take before the visitors hear it. One player keeps the old cap,
    /// and every additional seat gets half that much room again.
    pub fn sound_limit(&self) -> f32 {
        self.for_two(SOUND_LIMIT as u32) as f32
    }

    /// Crews can focus fire, but still benefit from bringing friends.
    pub fn boss_scale(&self, difficulty: f32) -> f32 {
        1.0 + difficulty + 0.35 * self.players().saturating_sub(1) as f32
    }

    /// Whether anybody else is still outside.
    pub fn waits_for_mate(&self) -> bool {
        self.others().any(|person| person.is_out)
    }

    /// Once the valve is open, let the cart finish before the train leaves Pit 4.
    pub fn waits_for_cart(&self) -> bool {
        matches!(self.cart, Cart::Rolling { .. })
    }

    pub fn is_gone(&self, who: usize) -> bool {
        self.person(who).is_some_and(|it| it.is_gone)
    }

    /// What stands behind "the" for all of these.
    pub fn names(&self, people: &[usize]) -> String {
        let names: Vec<_> = people.iter().map(|who| self.name(*who)).collect();
        match names.split_last() {
            Some((last, rest)) if !rest.is_empty() => {
                format!("{} and the {last}", rest.join(", the "))
            }
            _ => names.concat(),
        }
    }

    /// The same for the others who are outside, and whether that is more than one.
    pub fn who_is_outside(&self) -> (String, bool) {
        let others = self.taken().filter(|who| *who != self.turn);
        let is_out = |who: &usize| self.person(*who).is_some_and(|it| it.is_out);
        let (out, aboard): (Vec<_>, Vec<_>) = others.partition(is_out);
        let are_many = out.len() > 1;
        if are_many && aboard.is_empty() {
            return ("others".into(), true);
        }
        (self.names(&out), are_many)
    }

    /// Whom the route table waits for.
    pub fn still_outside(&self) -> String {
        let (who, are_many) = self.who_is_outside();
        let verb = if are_many { "are" } else { "is" };
        format!("The {who} {verb} still outside")
    }

    /// How many rest, as long as that is not everybody.
    pub fn who_rests(&self) -> Option<String> {
        const NUMBERS: [&str; SEATS + 1] = ["none", "one", "two", "three", "four"];
        let (some, all) = (self.resting, self.players());
        let some_of_us = match some {
            0 => return None,
            _ if some >= all => return None,
            1 => "One",
            2 => "Two",
            _ => "Three",
        };
        let verb = if some == 1 { "rests" } else { "rest" };
        Some(format!("{some_of_us} of {} {verb}", NUMBERS[all]))
    }

    /// Whether they lie there, until somebody helps them up or for good.
    pub fn is_down(&self) -> bool {
        self.me.fallen.is_some() || matches!(self.ending, Some(Ending::Killed | Ending::Frozen))
    }

    /// Nothing keeps this one on their feet. It is over if nobody is left who could help.
    pub fn fall(&mut self, ending: Ending) {
        self.me.fallen = (self.players() > 1).then_some(ending);
        if self.others().all(|person| person.fallen.is_some()) {
            self.ending = Some(ending);
        }
    }

    /// Let a surviving crew finish a long session without having to die.
    pub fn pause_ending(&self) -> Ending {
        if self.trips >= 8 && !self.tries.is_used && !self.tries.started_late {
            Ending::Retired
        } else {
            Ending::GaveUp
        }
    }

    // Bodies.

    pub fn bag_size(&self) -> usize {
        BAG + 6 * self.count(Perk::Pockets)
    }

    pub fn is_docked(&self) -> bool {
        matches!(self.journey, Journey::Docked(_))
    }

    pub fn is_bag_full(&self) -> bool {
        self.me.bag.len() >= self.bag_size()
    }

    /// Whether the bag takes enough speed to be felt.
    pub fn is_slowed_by_the_bag(&self) -> bool {
        LOAD_DRAG * self.me.bag.len() as f32 > WALKS * 0.12
    }

    /// Tiles per second.
    pub fn walking_speed(&self) -> f32 {
        let base = WALKS
            + 0.4 * self.count(Perk::Legs) as f32
            + if self.has_built(Kind::Boots) {
                0.35
            } else {
                0.0
            };
        let stiff = if self.warmth_share() < 25.0 { 0.9 } else { 1.0 };
        (base - LOAD_DRAG * self.me.bag.len() as f32) * stiff * self.haul()
    }

    /// What is left to hold after the core has had its share.
    pub fn max_warmth(&self) -> f32 {
        self.whole_warmth() - self.me.dose
    }

    /// A furnished train keeps people warmer.
    pub fn whole_warmth(&self) -> f32 {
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
        if self.me.fallen.is_some() {
            return;
        }
        let missing = (self.max_warmth() - self.me.warmth).max(0.01);
        self.me.warmth = (self.me.warmth + by).min(self.max_warmth());
        let still = (self.max_warmth() - self.me.warmth) / missing;
        self.me.tolls = self.me.tolls.map(|taken| taken * still.clamp(0.0, 1.0));
    }

    pub fn lose(&mut self, by: f32, to: Toll) {
        if self.tries.is_unhurt {
            return;
        }
        self.me.warmth -= by;
        self.me.tolls[to as usize] += by;
        if to == Toll::Strangers {
            self.note_a_hit();
        }
    }

    /// What has taken the most, and how much each of them took.
    pub fn worst_tolls(&self) -> Vec<(Toll, f32)> {
        let mut tolls: Vec<(Toll, f32)> = Toll::ALL
            .into_iter()
            .map(|toll| (toll, self.me.tolls[toll as usize]))
            .filter(|(_, taken)| *taken >= 1.0)
            .collect();
        tolls.sort_by(|(_, a), (_, b)| b.total_cmp(a));
        tolls
    }

    /// How much more everybody out there takes, and how much harder they strike, the further the train is.
    pub fn toughness(&self, other: &Stranger) -> f32 {
        let cold = 1.0 + COLD_TOUGHENS * self.cold() as f32;
        if other.is_facility_guardian() {
            return LAST_IS_TOUGHER * cold;
        }
        if other.is_boss() {
            return BOSS_IS_TOUGHER * cold;
        }
        // Bosses already count heads. With the company four of them get, this makes up for four guns.
        let friends = self.players().saturating_sub(1) as f32;
        let far = (TOUGH_FROM + TOUGHER_EACH * self.trips as f32).min(TOUGHEST);
        far * (1.0 + FRIENDS_TOUGHEN * friends) * cold
    }

    /// How deep the cold is that the host has set off into.
    pub fn cold(&self) -> u32 {
        self.legacy.progress.rack.cold().into()
    }

    pub fn brutality(&self) -> f32 {
        let cold = 1.0 + COLD_HURTS * self.cold() as f32;
        (1.0 + BRUTAL_EACH * self.trips as f32).min(MOST_BRUTAL) * cold
    }

    /// What one blow with the bar does.
    pub fn blow(&self) -> f32 {
        let edge = if self.has_made(Recipe::Edge) {
            2.0
        } else {
            0.0
        };
        let has_spike = self.me.gun().is_some_and(|held| held.has(Part::Spike));
        let spike = if has_spike { 4.0 } else { 0.0 };
        let forged = crate::legacy::rack::harm(self.me.forged[0]);
        (3.0 + edge + spike) * (1.0 + 0.5 * self.count(Perk::Hands) as f32) * forged
    }

    pub fn take_gun(&mut self, gun: Gun) {
        if self.me.guns.iter().any(|held| held.gun == gun) {
            return;
        }
        self.me.guns.push(Held::full(gun));
        if let Some(slot) = self.me.sling(Item::Gun(gun)) {
            self.me.hand = slot;
            self.me.loading = 0.0;
        }
    }

    pub fn take_flares(&mut self, count: u32) {
        self.me.flares += count;
        self.know(Recipe::Flares);
    }

    pub fn know(&mut self, recipe: Recipe) {
        if !self.known.contains(&recipe) {
            self.known.push(recipe);
            self.for_each(|run| run.replace_card(Card::Recipe(recipe)));
        }
    }

    /// Fits a loose part to a weapon. What was in its place comes off.
    pub fn fit(&mut self, gun: Gun, part: Part) -> bool {
        let Some(index) = self.me.loose.iter().position(|other| *other == part) else {
            return false;
        };
        let Some(held) = self.me.held_mut(gun) else {
            return false;
        };
        let old = held.parts[part.place()].replace(part);
        // A smaller magazine gives back what no longer fits.
        let over = held.loaded.saturating_sub(held.holds());
        held.loaded -= over;
        self.me.rounds += over;
        self.me.loose.remove(index);
        self.me.loose.extend(old);
        true
    }

    pub fn spend_a_round(&mut self, who: usize) -> bool {
        let Some(person) = self.person_mut(who).filter(|it| it.rounds > 0) else {
            return false;
        };
        person.rounds -= 1;
        true
    }

    // What there is.

    /// Pieces of something in the stores, or in the pockets if it is nobody else's.
    pub fn stored(&self, loot: Loot) -> u32 {
        match loot {
            Loot::Coal => self.coal,
            Loot::Wood => self.wood,
            Loot::Scrap => self.scrap,
            Loot::Rounds => self.me.rounds,
            _ => 0,
        }
    }

    /// The same with those in the bag. All of them can be used.
    pub fn holds(&self, loot: Loot) -> u32 {
        let carried = self.me.bag.iter().filter(|other| **other == loot).count() as u32;
        self.stored(loot) + carried
    }

    /// Takes one piece for something, first out of the bag. Says whether there was one.
    pub fn use_up(&mut self, loot: Loot) -> bool {
        if let Some(index) = self.me.bag.iter().position(|other| *other == loot) {
            self.me.bag.remove(index);
            return true;
        }
        let Some(stock) = self.stock(loot).filter(|stock| **stock > 0) else {
            return false;
        };
        *stock -= 1;
        true
    }

    // Learning.

    pub fn embers_needed(&self) -> u32 {
        // Keep the first choice close, then space out later cards as the crew
        // brings more skills aboard. Five, twelve, twenty-one, thirty-two...
        let level = self.me.level;
        level * (level + 4)
    }

    /// Says whether that was enough for the next level.
    pub fn take_ember(&mut self) -> bool {
        self.me.embers += 1;
        let is_enough = self.me.embers >= self.embers_needed();
        if is_enough {
            self.me.embers = 0;
            self.me.level += 1;
            self.offer_lesson();
        }
        self.tally.ember_level = self.tally.ember_level.max(self.me.level);
        is_enough
    }

    /// Another piece is in the bag. Says whether that is worth an ember. Alone it never is, since there
    /// all embers go to the same one anyway.
    pub fn earns_by_hauling(&mut self) -> bool {
        self.me.hauled += 1;
        self.players() > 1 && self.me.hauled.is_multiple_of(HAULED_FOR_AN_EMBER)
    }

    /// How far the best of them has got.
    pub fn top_level(&self) -> u32 {
        self.people().map(|it| it.level).max().unwrap_or(1)
    }

    // Building.

    /// The car that can be won now.
    pub fn next_car(&self) -> Option<Compartment> {
        (self.cars_open < CARS).then(|| Compartment::of(self.cars_open))
    }

    /// The ice in the next car breaks. What stood under it can be used once it is warm.
    pub fn win_car(&mut self) -> Option<Compartment> {
        let car = self.next_car()?;
        self.cars_open += 1;
        self.radiator_paid = Cost::default();
        self.heating[car.car()] = true;
        self.ice[car.car()] = BROKEN_ICE;
        for (kind, place) in car.room().stations.iter().chain(car.room().furniture) {
            self.settle(*kind, *place, kind.make().cost);
        }
        for recipe in car.room().teaches {
            self.know(*recipe);
        }
        Some(car)
    }

    /// Whether hands can put something up there.
    pub fn can_build_in(&self, car: usize) -> bool {
        car == 0 || self.is_heated(car)
    }

    /// What the one on turn is making there.
    pub fn job(&self, bench: Kind) -> Option<Job> {
        self.me.job(bench)
    }

    /// What job at this bench the one on turn can feed. Their own job wins. If they have not begun
    /// one there, the first crewmate's job in seat order is the shared piece for them to help.
    pub fn job_at(&self, bench: Kind) -> Option<(usize, Job)> {
        let me = self.turn();
        self.person(me)
            .and_then(|person| person.job(bench).map(|job| (me, job)))
            .or_else(|| {
                self.taken()
                    .filter(|who| *who != me)
                    .find_map(|who| self.person(who)?.job(bench).map(|job| (who, job)))
            })
    }

    /// What was put into something comes back into the stores.
    fn take_back(&mut self, paid: Cost) {
        self.wood += paid.wood;
        self.scrap += paid.scrap;
    }

    /// Lays something out on its bench, for the one on turn. What they had put into the last one comes
    /// back.
    pub fn lay_out(&mut self, recipe: Recipe) {
        let new = Job {
            recipe,
            paid: Cost::default(),
        };
        if let Some(old) = self.me.job_mut(recipe.bench()).replace(new) {
            self.take_back(old.paid);
        }
        self.want(Wish::Make(recipe));
    }

    /// Takes what is finished off the bench. Nothing if it is not, or if they have changed the plan.
    pub fn finish_job(&mut self, who: usize, recipe: Recipe) -> Option<Job> {
        let job = self.person_mut(who)?.job_mut(recipe.bench());
        job.take_if(|job| job.recipe == recipe && job.paid == recipe.cost())
    }

    /// What something unfinished costs in all, and what is in it. Nothing for what is finished.
    pub fn project(&self, socket: Socket) -> Option<(Cost, Cost)> {
        let (cost, paid) = match socket {
            Socket::Thing(id) => {
                let thing = self.belonging(id)?;
                (thing.kind.make().cost, thing.paid)
            }
            Socket::Radiator => (self.next_car()?.room().price, self.radiator_paid),
            Socket::Upgrade(upgrade, level) => self.upgrade_project(upgrade, level)?,
            Socket::Job(who, recipe) => {
                let job = self.person(who)?.job(recipe.bench());
                let job = job.filter(|job| job.recipe == recipe)?;
                (recipe.cost(), job.paid)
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
            Socket::Radiator => &mut self.radiator_paid,
            Socket::Upgrade(upgrade, _) => &mut self.upgrade_paid[upgrade as usize],
            Socket::Job(who, recipe) => {
                let person = self.person_mut(who);
                match person.and_then(|it| it.job_mut(recipe.bench()).as_mut()) {
                    Some(job) => &mut job.paid,
                    None => return false,
                }
            }
        };
        match loot {
            Loot::Wood => paid.wood = (paid.wood + 1).min(cost.wood),
            _ => paid.scrap = (paid.scrap + 1).min(cost.scrap),
        }
        *paid == cost
    }

    /// It is there for whoever is on turn, or for each of them if that is how it is meant.
    pub fn finish_recipe(&mut self, recipe: Recipe) {
        match recipe.is_for_all() {
            true => self.for_each(|run| run.get_made(recipe)),
            false => self.get_made(recipe),
        }
    }

    /// What has jumped off a bench arrives with whoever is on turn. Its pieces come back if whoever has
    /// made it has left in the meantime, or if there is one already: two can finish the same boiler.
    pub fn hand_over(&mut self, recipe: Recipe, maker: Option<usize>) {
        let has_left = maker.is_some_and(|who| self.person(who).is_none());
        let is_spare = !recipe.can_be_repeated() && self.has_made(recipe);
        if has_left && !recipe.is_for_all() || is_spare {
            self.take_back(recipe.cost());
        } else {
            self.finish_recipe(recipe);
        }
    }

    pub fn get_made(&mut self, recipe: Recipe) {
        if !recipe.can_be_repeated() && !self.has_made(recipe) {
            self.me.made.push(recipe);
        }
        // Nobody makes a second one, so its pieces come back off the bench.
        let is_laid_out = |job: &mut Job| job.recipe == recipe && !recipe.can_be_repeated();
        if let Some(job) = self.me.job_mut(recipe.bench()).take_if(is_laid_out) {
            self.take_back(job.paid);
        }
        self.reach_goal(Wish::Make(recipe));
        if let Some(part) = recipe.part() {
            self.me.loose.push(part);
            // Onto the weapon in the hand, if there is nothing in that place yet.
            if let Some(held) = self.me.gun()
                && held.parts[part.place()].is_none()
            {
                self.fit(held.gun, part);
            }
        }
        match recipe {
            Recipe::Flares => self.take_flares(3),
            _ => {
                if let Some(gun) = recipe.gun() {
                    self.take_gun(gun);
                }
            }
        }
    }

    /// The train stands dead at the beginning, and only the first coal goes on with it.
    pub fn is_waking(&self) -> bool {
        self.trips == 0 && self.fire.awake == 0.0
    }

    /// Nobody has touched the stove yet, and it is the only thing to do.
    pub fn awaits_first_coal(&self) -> bool {
        self.is_waking() && self.tally.coal_burnt == 0
    }

    pub fn stock(&mut self, loot: Loot) -> Option<&mut u32> {
        match loot {
            Loot::Coal => Some(&mut self.coal),
            Loot::Wood => Some(&mut self.wood),
            Loot::Scrap => Some(&mut self.scrap),
            Loot::Rounds => Some(&mut self.me.rounds),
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
            builder: None,
            kind,
            place,
            mark: self.rng.index(marks),
            is_lifted: false,
            paid,
            cracks: 0,
        };
        self.next_id += 1;
        self.belongings.push(thing);
        thing
    }

    /// The same by the hands of whoever is on turn.
    pub fn place(&mut self, kind: Kind, place: Place, paid: Cost) {
        let id = self.settle(kind, place, paid).id;
        let builder = Some(self.turn());
        if let Some(thing) = self.belonging_mut(id) {
            thing.builder = builder;
        }
    }

    /// A blow against something in the train. Says whether it breaks.
    pub fn crack(&mut self, id: u32) -> bool {
        let holds = self.blows_until_it_breaks();
        let Some(thing) = self.belonging_mut(id) else {
            return false;
        };
        // Lines on the floor cannot be broken, and lead does not break.
        if !thing.is_built() || thing.kind == Kind::Core {
            return false;
        }
        thing.cracks += 1;
        if thing.cracks < holds {
            return false;
        }
        thing.cracks = 0;
        let kind = thing.kind;
        // What sat in it would draw the warmth out of a heap of pieces for ever, and nobody could mend a
        // heap that is a fake.
        if self.is_frozen(id) || self.copy_of(id).is_some() {
            self.flush_out();
        }
        let Some(thing) = self.belonging_mut(id) else {
            return false;
        };
        let cost = kind.make().cost;
        if cost == Cost::default() {
            self.belongings.retain(|other| other.id != id);
        } else {
            // Half of it is still good.
            thing.paid = Cost {
                wood: cost.wood / 2,
                scrap: cost.scrap / 2,
            };
            self.for_each(|run| {
                run.me.goal.get_or_insert(Wish::Build(kind));
            });
        }
        self.for_each(|run| run.warm(0.0));
        true
    }

    /// Finds that are nowhere in the train, so they can still turn up.
    pub fn still_out_there(&self) -> Vec<Kind> {
        FOUND
            .into_iter()
            .filter(|kind| kind.only_at().is_none() && !self.has_found(*kind))
            .collect()
    }

    pub fn has_found(&self, kind: Kind) -> bool {
        self.unpacked.contains(&kind) || self.belongings.iter().any(|thing| thing.kind == kind)
    }

    /// Whether the player already knows their things well enough to destroy one.
    pub fn may_destroy(&self) -> bool {
        self.trips >= 1
    }

    // The line.

    /// The land the train is in, and how many of its stops it has been to without leaving it. Bosses
    /// do not count, and the facility belongs to no land.
    fn stay(&self) -> Option<(Land, usize)> {
        let mut been = self.been.iter().rev().filter(|it| **it != Stop::Station);
        let land = been.clone().next()?.land();
        let here = been.by_ref().take_while(|stop| stop.land() == land);
        Some((land, here.filter(|stop| !stop.is_siding()).count()))
    }

    /// Whether this way leads out of the land the train is in.
    pub fn leaves_the_land(&self, to: Stop) -> bool {
        self.stay().is_some_and(|(land, _)| to.land() != land)
    }

    /// The ways on. The train stays in a land for two or three stops as long as there are new ones, and
    /// then two other lands lie ahead. Never the stop the train stands at.
    pub fn deal_forks(&mut self) {
        let here = match self.journey {
            Journey::Docked(stop) | Journey::Leg { to: stop, .. } => Some(stop),
            Journey::Rolling => None,
        };
        let offered_siding = self
            .forks
            .iter()
            .find(|fork| fork.pencil)
            .map(|fork| fork.stop);
        let mut stops: Vec<Stop> = Stop::ROUTE
            .into_iter()
            .filter(|stop| Some(*stop) != here && *stop != Stop::Station)
            .collect();
        self.rng.mix(&mut stops);
        let (land, stayed) = self.stay().unwrap_or((Land::Works, 0));
        let is_new = |stop: &Stop| !self.been.contains(stop);
        let has_more = stops.iter().any(|it| it.land() == land && is_new(it));
        let is_at_a_boss = here.is_some_and(Stop::is_siding);
        let ways: Vec<Stop> = if has_more && stayed < 3 && !is_at_a_boss {
            stops.retain(|stop| stop.land() == land && is_new(stop));
            stops
        } else {
            // One stop of each other land. New stops come first, then lands nobody has seen yet, and
            // the second way asks the crew to play differently if it can.
            let has_seen = |land: Land| self.been.iter().any(|it| it.land() == land);
            stops.retain(|stop| stop.land() != land);
            stops.sort_by_key(|stop| (!is_new(stop), has_seen(stop.land())));
            let first = stops[0];
            stops.retain(|stop| *stop == first || stop.land() != first.land());
            stops[1..].sort_by_key(|stop| {
                let is_the_same = stop.rule() == first.rule();
                (!is_new(stop), has_seen(stop.land()), is_the_same)
            });
            stops
        };
        let trips = self.trips;
        self.forks = ways
            .into_iter()
            .take(2)
            .map(|stop| Fork {
                stop,
                has_a_queue: trips >= 3 && self.rng.f32() < 0.22,
                pencil: false,
            })
            .collect();
        if self.station.is_ahead(trips) {
            self.forks.push(Fork {
                stop: Stop::Station,
                has_a_queue: false,
                pencil: false,
            });
        }
        // The way to a boss is drawn in by hand once the crew has seen two stops of its land. It comes
        // again until the boss has fallen, and never enters the ordinary pool.
        let seen = self.been.iter().enumerate().filter(|(index, stop)| {
            let is_the_first_time = !self.been[..*index].contains(stop);
            is_the_first_time && stop.land() == land && !stop.is_siding() && **stop != Stop::Station
        });
        if seen.count() >= 2 && here != Some(Stop::Station) {
            let bosses: Vec<Stop> = Stop::ALL
                .into_iter()
                .filter(|stop| stop.land() == land && Some(*stop) != here)
                .filter(|stop| boss_kind(*stop).is_some_and(|it| !self.bosses_beaten.contains(&it)))
                .collect();
            if let Some(stop) = offered_siding
                .filter(|stop| bosses.contains(stop))
                .or_else(|| self.rng.draw(&bosses).copied())
            {
                self.forks.push(Fork {
                    stop,
                    has_a_queue: false,
                    pencil: true,
                });
            }
        }
    }

    /// Somebody has chosen where the round begins.
    pub fn begin_in(&mut self, land: Land) {
        self.start = Some(land);
        [self.coal, self.wood, self.scrap] = land.stores();
    }

    /// How many pieces more or fewer a heap of this has, by the land the round began in.
    pub fn luck_with(&self, loot: Loot) -> i32 {
        self.start.map_or(0, |land| land.luck_with(loot))
    }

    /// The gun that the starting land is known for.
    pub fn favourite(&self) -> Option<Recipe> {
        self.start.map(Land::gun)
    }

    /// How much of its health the guardian of the facility has left, after what the crew has beaten.
    pub fn guardian_share(&self) -> f32 {
        1.0 - 0.1 * self.bosses_beaten.len().min(5) as f32
    }

    /// The same in words, once there is something to say.
    pub fn guardian_fears(&self) -> Option<String> {
        let bosses = match self.bosses_beaten.len() {
            0 => return None,
            1 => "1 boss".into(),
            more => format!("{more} bosses"),
        };
        let less = ((1.0 - self.guardian_share()) * 100.0).round();
        Some(format!(
            "{bosses} beaten: the guardian has {less}% less health."
        ))
    }

    /// What the crew did in a district stays behind with the stop.
    pub fn clear_platform(&mut self) {
        self.expedition = default();
    }

    /// A preview has no previous trip to score. Repeated number keys must
    /// not escalate the crowd, call an intruder or exhaust unseen routes.
    pub fn preview_stop(&mut self, to: Stop) {
        self.clear_platform();
        self.been.clear();
        self.been.push(to);
        self.trips = 0;
        self.intruder = None;
        self.weather = 0.;
        self.journey = Journey::leg(to, 1.5);
    }

    pub fn depart(&mut self, to: Stop) {
        self.clear_platform();
        self.been.push(to);
        if matches!(self.journey, Journey::Docked(_)) {
            self.finish_trip();
        }
        self.weather = weather(&mut self.rng, to, self.trips);
        self.journey = Journey::Leg {
            to,
            left: LEG_SECONDS,
        };
        let is_armed = self.people().any(|it| !it.guns.is_empty());
        self.rival.set_off(self.trips, is_armed);
        if to == Stop::Station {
            self.rival.stays_away();
        }
        self.for_each(|run| run.me.got_up = false);
    }

    pub fn sound_matters(&self) -> bool {
        self.visitors.near < Near::Inside
            && matches!(self.journey, Journey::Docked(stop) if stop.rule() == Some(RouteRule::Quiet))
    }

    pub fn make_sound(&mut self, amount: f32) {
        let heard = &mut self.visitors.heard[self.turn];
        *heard = heard.max(amount);
        if self.sound_matters() {
            self.visitors.sound = (self.visitors.sound + amount).min(self.sound_limit());
        }
    }

    /// Something may have got in, now and then. The first stops are quiet.
    fn finish_trip(&mut self) {
        self.trips += 1;
        let boards = match self.trips {
            0..=2 => false,
            3 => true,
            _ => self.rng.f32() < 0.3,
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
    fn the_works_sound_meter_is_local_and_capped() {
        let mut run = run();
        for stop in [Stop::Timber, Stop::Halt, Stop::Station] {
            run.journey = Journey::Docked(stop);
            run.make_sound(4.0);
            assert_eq!(run.visitors.sound, 0.0);
        }
        run.journey = Journey::Docked(Stop::Yard);
        run.make_sound(6.0);
        run.make_sound(6.0);
        assert_eq!(run.visitors.sound, run.sound_limit());
    }

    #[test]
    fn each_beaten_boss_weakens_the_guardian_up_to_a_half() {
        let mut run = run();
        assert_eq!((run.guardian_share(), run.guardian_fears()), (1.0, None));
        run.bosses_beaten = vec![BossKind::Foundry, BossKind::Vault];
        assert!(run.guardian_fears().unwrap().contains("20% less"));
        run.bosses_beaten = BossKind::ALL.to_vec();
        assert_eq!(run.guardian_share(), 0.5);
    }

    #[test]
    fn a_matching_land_unlocks_one_optional_pencil_branch_without_polluting_the_two_routes() {
        let mut run = run();
        run.trips = 2;
        run.been = vec![Stop::Halt, Stop::Yard];
        run.journey = Journey::Docked(Stop::Yard);
        run.deal_forks();
        let pencil: Vec<_> = run.forks.iter().filter(|fork| fork.pencil).collect();
        assert_eq!(pencil.len(), 1);
        assert!(pencil[0].stop.is_siding());
        assert!(
            run.forks
                .iter()
                .filter(|fork| !fork.pencil && fork.stop != Stop::Station)
                .count()
                == 2
        );
        let offered = pencil[0].stop;
        run.deal_forks();
        assert_eq!(
            run.forks.iter().filter(|fork| fork.pencil).count(),
            1,
            "an offered siding stays available while the crew retries the page"
        );
        assert_eq!(
            run.forks.iter().find(|fork| fork.pencil).unwrap().stop,
            offered
        );
    }

    #[test]
    fn a_broken_machine_turns_back_into_half_a_blueprint() {
        let mut run = run();
        let cost = Kind::Press.make().cost;
        let press = run.settle(Kind::Press, Place::new(0, 3), cost);
        assert!(!run.crack(press.id) && !run.crack(press.id) && run.crack(press.id));
        let (whole, paid) = run.project(Socket::Thing(press.id)).unwrap();
        assert_eq!((whole, paid.scrap), (cost, cost.scrap / 2));
        assert!(!(0..9).any(|_| run.crack(press.id)), "not even a blueprint");
        assert_eq!(run.project(Socket::Thing(press.id)), Some((whole, paid)));
    }

    #[test]
    fn a_machine_behind_plates_takes_more_blows() {
        let mut run = run();
        run.upgrade_level[Upgrade::Armour as usize] = 2;
        let press = run.settle(Kind::Press, Place::new(0, 3), Kind::Press.make().cost);
        assert_eq!((1..9).find(|_| run.crack(press.id)), Some(5));
    }

    #[test]
    fn a_gun_that_is_found_takes_its_blueprint_off_the_bench() {
        let mut run = run();
        (run.wood, run.scrap) = (0, 0);
        run.lay_out(Recipe::Scattergun);
        run.pay(Socket::Job(0, Recipe::Scattergun), Loot::Wood);
        run.finish_recipe(Recipe::Scattergun);
        assert_eq!(run.job(Kind::Stand), None);
        assert_eq!((run.wood, run.me.goal), (1, None));
    }

    #[test]
    fn a_part_goes_on_one_weapon_and_the_old_one_comes_off() {
        let mut run = run();
        run.take_gun(Gun::Nailer);
        run.take_gun(Gun::Scattergun);
        let holds = run.me.gun().unwrap().holds();
        run.finish_recipe(Recipe::Drum);
        assert_eq!(run.me.gun().unwrap().holds(), 2 * holds);
        assert!(!run.me.held_mut(Gun::Nailer).unwrap().has(Part::Drum));
        run.finish_recipe(Recipe::Hot);
        assert_eq!(run.me.loose, [Part::Hot], "its place is taken");
        assert!(run.fit(Gun::Scattergun, Part::Hot));
        assert_eq!(run.me.loose, [Part::Drum]);
        assert_eq!(run.me.gun().unwrap().holds(), holds);
    }

    #[test]
    fn what_goes_into_a_slot_changes_places_with_what_was_there() {
        let mut run = run();
        run.take_gun(Gun::Nailer);
        assert_eq!(run.me.item(), Some(Item::Gun(Gun::Nailer)));
        run.me.assign(Item::Gun(Gun::Nailer), 0);
        assert_eq!(
            run.me.slots,
            [Some(Item::Gun(Gun::Nailer)), Some(Item::Bar), None]
        );
    }

    #[test]
    fn enough_embers_teach_something() {
        let mut run = run();
        let needed = run.embers_needed();
        for _ in 1..needed {
            assert!(!run.take_ember());
        }
        assert!(run.take_ember());
        assert_eq!((run.me.level, run.me.lessons, run.me.embers), (2, 1, 0));
        assert!(run.embers_needed() > needed);
    }

    #[test]
    fn cycling_skins_wraps_and_skips_the_crew_and_driver() {
        let mut run = run();
        run.seat([Some(Skin::Miner), None, Some(Skin::Hiker), None]);
        run.driver = Skin::Hunter;
        let people = [Skin::Drifter, Skin::Hunter, Skin::Miner, Skin::Hiker];
        run.turn_to(2);
        assert!(run.cycle_skin(1, &people));
        assert_eq!(run.skin(), Skin::Drifter);
        assert!(run.cycle_skin(-1, &people));
        assert_eq!(run.skin(), Skin::Hiker);
        assert!(!run.cycle_skin(1, &people[1..]));
        assert_eq!(
            run.skins(),
            [Some(Skin::Miner), None, Some(Skin::Hiker), None]
        );
    }

    #[test]
    fn the_best_level_is_remembered_after_whoever_reached_it_has_left() {
        let mut run = run();
        run.seat([Some(Skin::Miner), Some(Skin::Hiker), None, None]);
        run.on_turn_of(1, |run| run.me.level = 6);
        run.leave(1);
        assert_eq!(run.top_level(), 1, "nobody meets more for it");
        assert_eq!(Legacy::after(&run).best_level, 6);
    }

    #[test]
    fn a_facility_blueprint_choice_is_shared_by_the_crew() {
        let mut run = run();
        run.seat([Some(Skin::Miner), Some(Skin::Hiker), None, None]);
        run.blueprint_offer = Some([Recipe::Scattergun, Recipe::Hot]);
        run.know(Recipe::Hot);
        assert!(run.known.contains(&Recipe::Hot));
        assert!(
            run.blueprint_offer.is_some(),
            "the menu still owns the choice"
        );
    }

    #[test]
    fn four_keep_their_seats_and_it_is_over_when_nobody_stands() {
        let mut run = run();
        run.seat([Skin::Miner, Skin::Hiker, Skin::Hunter, Skin::Welder].map(Some));
        run.for_each(|run| run.me.flares = run.turn() as u32);
        run.leave(1);
        assert_eq!(run.taken().collect::<Vec<_>>(), [0, 2, 3]);
        let mut flares = Vec::new();
        run.for_each(|run| flares.push(run.me.flares));
        assert_eq!((flares, run.turn()), (vec![0, 2, 3], 0));
        run.turn_to(1);
        assert_eq!(run.turn(), 0, "nobody sits there");
        for who in [2, 0, 3] {
            assert_eq!(run.ending, None);
            run.turn_to(who);
            assert_eq!(run.skin(), run.skins()[who].unwrap());
            run.fall(Ending::Frozen);
        }
        assert_eq!(run.ending, Some(Ending::Frozen));
    }

    #[test]
    fn a_watchdog_stays_with_its_owner_when_that_player_leaves() {
        let mut run = run();
        run.seat([Some(Skin::Miner), Some(Skin::Hiker), None, None]);
        run.turn_to(1);
        run.place(Kind::Watchdog, Place::new(0, 1), Kind::Watchdog.make().cost);
        let watchdog = run
            .belongings
            .iter()
            .find(|thing| thing.kind == Kind::Watchdog)
            .unwrap()
            .id;
        run.turn_to(0);
        run.leave(1);
        assert_eq!(run.belonging(watchdog).unwrap().builder, Some(1));
    }
}
