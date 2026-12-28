//! What there is to make, and what is laid out to be made next. Only that one is on the screen.

use crate::{
    art::icons::Icon,
    cold::Stage,
    fire::Notch,
    interact::Action,
    learn::Recipe,
    pit::{Drill, Handle, Track},
    run::{Journey, Loot, Run, Socket},
    train::{Cost, Kind},
};

/// Something that can be laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wish {
    Build(Kind),
    Make(Recipe),
    /// The next car.
    Car,
}

/// A row on the page of things to make.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Wish(Wish),
    /// Brought home and not put anywhere yet.
    Found(Kind),
}

/// What one puts up with one's own hands, and what is made at a station.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Build,
    Station(Kind),
}

/// The page has its rows in these groups, in this order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Group {
    Found,
    Machines,
    Wall,
    Weapons,
    Gear,
}

impl Group {
    /// Full text entries fill one row. Small tiles fit eight across.
    pub const fn columns(self) -> usize {
        match self {
            Group::Found | Group::Wall => 8,
            _ => 1,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Group::Found => "Found",
            Group::Machines => "For the train",
            Group::Wall => "Between the windows",
            Group::Weapons => "Guns",
            Group::Gear => "Parts and gear",
        }
    }
}

impl Entry {
    pub fn group(self) -> Group {
        match self {
            Entry::Found(_) => Group::Found,
            Entry::Wish(Wish::Build(Kind::Appliance(_))) => Group::Wall,
            Entry::Wish(Wish::Build(_) | Wish::Car) => Group::Machines,
            Entry::Wish(Wish::Make(recipe)) if recipe.gun().is_some() => Group::Weapons,
            Entry::Wish(Wish::Make(_)) => Group::Gear,
        }
    }
}

impl Wish {
    pub fn name(self, run: &Run) -> String {
        match self {
            Wish::Build(kind) => kind.make().title.into(),
            Wish::Make(recipe) => recipe.name().into(),
            Wish::Car => run.next_car().map_or("", |car| car.room().title).into(),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Wish::Build(kind) => kind.make().about,
            Wish::Make(recipe) => recipe.about(),
            Wish::Car => "Its radiator breaks the ice.",
        }
    }

    pub fn cost(self, run: &Run) -> Cost {
        match self {
            Wish::Build(kind) => kind.make().cost,
            Wish::Make(recipe) => recipe.cost(),
            Wish::Car => run
                .next_car()
                .map_or(Cost::default(), |car| car.room().price),
        }
    }

    /// What to do once all pieces are there.
    pub fn ready(self, run: &Run) -> &'static str {
        match self {
            Wish::Build(_) if run.plan_to_draw().is_none() => "Throw the pieces in.",
            Wish::Build(Kind::Appliance(_)) => "Hang it between two windows.",
            Wish::Build(_) => "Enough. Place it in the train.",
            Wish::Make(_) if self.paid(run) != Cost::default() => "Throw the pieces in.",
            Wish::Make(recipe) => match recipe.bench() {
                Kind::Stand => "Go to the gun vice.",
                Kind::Forge => "Go to the forge.",
                _ => "Go to the workbench.",
            },
            Wish::Car => "Fill its radiator.",
        }
    }

    pub fn icon(self, run: &Run) -> Icon {
        match self {
            Wish::Build(kind) => kind.make().icon,
            Wish::Make(recipe) => recipe.icon(),
            // What one gets in there.
            Wish::Car => run
                .next_car()
                .and_then(|car| car.room().stations.first())
                .map_or(Icon::Stove, |(kind, _)| kind.make().icon),
        }
    }

    /// What has been put in already.
    fn paid(self, run: &Run) -> Cost {
        match self {
            Wish::Build(kind) => run
                .belongings
                .iter()
                .find(|thing| thing.kind == kind && !thing.is_built())
                .map_or(Cost::default(), |thing| thing.paid),
            Wish::Make(recipe) => run
                .job(recipe.bench())
                .filter(|job| job.recipe == recipe)
                .map_or(Cost::default(), |job| job.paid),
            Wish::Car => run.radiator_paid,
        }
    }

    /// How many pieces of wood and scrap there are for it, on the player and at home, and how many
    /// it takes.
    pub fn pieces(self, run: &Run) -> [(Loot, u32, u32); 2] {
        let (cost, paid) = (self.cost(run), self.paid(run));
        let there =
            |loot: Loot, paid: u32, cost: u32| (loot, (paid + run.holds(loot)).min(cost), cost);
        [
            there(Loot::Wood, paid.wood, cost.wood),
            there(Loot::Scrap, paid.scrap, cost.scrap),
        ]
    }

    pub fn is_affordable(self, run: &Run) -> bool {
        self.pieces(run)
            .iter()
            .all(|(_, there, cost)| there == cost)
    }
}

impl Run {
    /// What the ticket in the corner shows: what is laid out, or else the next car.
    pub fn ticket(&self) -> Option<Wish> {
        self.me.goal.or(self.next_car().map(|_| Wish::Car))
    }

    /// The thing for the train that comes next, as long as nobody has drawn it.
    pub fn plan_to_draw(&self) -> Option<Kind> {
        match self.me.goal {
            Some(Wish::Build(kind)) => self.drawn(kind).is_none().then_some(kind),
            _ => None,
        }
    }

    /// The blueprint of it that already lies in the train.
    pub fn drawn(&self, kind: Kind) -> Option<u32> {
        self.belongings
            .iter()
            .find(|thing| thing.kind == kind && !thing.is_built())
            .map(|thing| thing.id)
    }

    /// From here on the corner shows this. What is for the train it shows to all who make nothing for
    /// themselves.
    pub fn want(&mut self, wish: Wish) {
        self.me.goal = Some(wish);
        if matches!(wish, Wish::Make(_)) {
            return;
        }
        self.for_each(|run| {
            if !matches!(run.me.goal, Some(Wish::Make(_))) {
                run.me.goal = Some(wish);
            }
        });
    }

    /// One goal less for whoever is on turn. What else is laid out takes its place.
    pub fn reach_goal(&mut self, wish: Wish) {
        if self.me.goal != Some(wish) {
            return;
        }
        let jobs = self
            .me
            .jobs
            .iter()
            .flatten()
            .map(|job| Wish::Make(job.recipe));
        let plans = self.belongings.iter().filter(|thing| !thing.is_built());
        let plans = plans.map(|thing| Wish::Build(thing.kind));
        self.me.goal = jobs.chain(plans).find(|other| *other != wish);
    }

    /// What can be made there, or put up by hand, what is new first.
    pub fn wishes(&self, page: Page) -> Vec<Wish> {
        let is_needed = |kind: &Kind| *kind == Kind::Watchdog || !self.has_built(*kind);
        let builds: &[Kind] = match page {
            Page::Build => &[Kind::Workbench, Kind::Stool, Kind::Table],
            Page::Station(Kind::Forge) => &[Kind::Watchdog],
            Page::Station(_) => &[],
        };
        let appliances = self
            .kit
            .lands()
            .filter(|_| page == Page::Build)
            .map(Kind::Appliance);
        let builds = builds
            .iter()
            .copied()
            .chain(appliances)
            .filter(is_needed)
            .map(Wish::Build);
        let makes = self
            .known
            .iter()
            .filter(|recipe| page == Page::Station(recipe.bench()) && self.me.can_use(**recipe))
            .map(|recipe| Wish::Make(*recipe));
        let mut wishes: Vec<Wish> = makes.chain(builds).collect();
        wishes.sort_by_key(|wish| !self.is_new(*wish));
        wishes
    }

    /// All that is on a page, group by group.
    pub fn entries(&self, page: Page) -> Vec<Entry> {
        let found = self.unpacked.iter().map(|kind| Entry::Found(*kind));
        let mut entries: Vec<Entry> = found
            .filter(|_| page == Page::Build)
            .chain(self.wishes(page).into_iter().map(Entry::Wish))
            .collect();
        entries.sort_by_key(|entry| entry.group());
        entries
    }

    /// Where somebody begins to read: what they have found, or what is laid out.
    pub fn first_entry(&self, page: Page) -> usize {
        let goal = self.me.goal.map(Entry::Wish);
        let entries = self.entries(page);
        match entries.first() {
            Some(Entry::Found(_)) => 0,
            _ => entries
                .iter()
                .position(|entry| Some(*entry) == goal)
                .unwrap_or(0),
        }
    }

    /// Whether it was not on the page yet when the player looked there last.
    pub fn is_new(&self, wish: Wish) -> bool {
        !self.me.seen.contains(&wish)
    }

    pub fn see_wishes(&mut self, page: Page) {
        for wish in self.wishes(page) {
            if self.is_new(wish) {
                self.me.seen.push(wish);
            }
        }
    }
}

/// What something unfinished still takes, in words.
pub fn missing(run: &Run, socket: Socket) -> Option<String> {
    let (cost, paid) = run.project(socket)?;
    Some(match (cost.wood - paid.wood, cost.scrap - paid.scrap) {
        (wood, 0) => format!("{wood} wood"),
        (0, scrap) => format!("{scrap} scrap"),
        (wood, scrap) => format!("{wood} wood, {scrap} scrap"),
    })
}

/// A place that is worth an arrow, because it is urgent or nobody could know it yet.
pub fn marked(run: &Run, aboard: bool) -> Option<Action> {
    let is_freezing = Stage::of(run.warmth_share()) >= Stage::Freezing;
    let is_docked = matches!(run.journey, Journey::Docked(_));
    match aboard {
        true if run.fire.awake == 0.0 => Some(Action::Stove),
        true if run.me.is_wounded => Some(Action::Stove),
        true if run.is_too_late_to_choose() && !run.is_shut_in() => Some(Action::Lever),
        true if run.is_draughty => Some(Action::Window),
        true if run.drill == Drill::IceAhead && !run.is_burning() => Some(Action::Stove),
        true if run.drill == Drill::IceAhead && run.fire.notch != Notch::Full => {
            Some(Action::Regulator)
        }
        // Nobody can know where it goes before they have done it once.
        true if run.trips == 0 && !run.me.bag.is_empty() || run.is_bag_full() => {
            Some(Action::Stores)
        }
        true if is_docked && run.trips == 0 && run.wood + run.scrap == 0 => Some(Action::StepOut),
        false if run.rival.is_beside() && !run.rival.is_last() => Some(Action::Coupling),
        false if is_docked && (run.whistle > 0.0 || is_freezing || run.is_bag_full()) => {
            Some(Action::Board)
        }
        false if Handle::Drill.available(run) => Some(Action::Pit(Handle::Drill)),
        false if Handle::Steam(Track::Spur).available(run) => {
            Some(Action::Pit(Handle::Steam(Track::Spur)))
        }
        false => run.hinted(),
        true => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{arms::Gun, legacy::Legacy, run::BENCHES};

    #[test]
    fn a_goal_counts_what_is_carried_stored_and_paid() {
        let mut run = Run::new(1, Legacy::default());
        let wish = run.me.goal.unwrap();
        run.wood = 1;
        run.me.bag = vec![Loot::Wood, Loot::Coal, Loot::Scrap];
        let bench = run.settle(
            Kind::Workbench,
            crate::train::Place::new(0, 3),
            Cost { wood: 1, scrap: 0 },
        );
        let cost = bench.kind.make().cost;
        assert_eq!(
            wish.pieces(&run),
            [(Loot::Wood, 3, cost.wood), (Loot::Scrap, 1, cost.scrap)]
        );
        run.wood = 10;
        run.scrap = 10;
        assert!(wish.is_affordable(&run));
    }

    #[test]
    fn what_was_just_learnt_is_on_top_until_it_has_been_seen() {
        let mut run = Run::new(1, Legacy::default());
        let page = Page::Station(Kind::Workbench);
        assert!(!run.wishes(page).into_iter().any(|wish| run.is_new(wish)));
        run.take_flares(1);
        assert_eq!(run.wishes(page)[0], Wish::Make(Recipe::Flares));
        run.see_wishes(page);
        assert_ne!(run.wishes(page)[0], Wish::Make(Recipe::Flares));
    }

    #[test]
    fn the_corner_goes_on_with_what_else_is_laid_out() {
        let mut run = Run::new(1, Legacy::default());
        run.lay_out(Recipe::Nailer);
        run.lay_out(Recipe::Drum);
        assert_eq!(run.me.goal, Some(Wish::Make(Recipe::Drum)));
        run.reach_goal(Wish::Make(Recipe::Drum));
        assert_eq!(run.me.goal, Some(Wish::Make(Recipe::Nailer)));
        run.me.jobs = [None; BENCHES.len()];
        run.reach_goal(Wish::Make(Recipe::Nailer));
        assert_eq!(run.me.goal, None);
        assert_eq!(run.ticket(), Some(Wish::Car), "and then the next car");
    }

    #[test]
    fn each_page_has_only_what_belongs_there() {
        let mut run = Run::new(1, Legacy::default());
        run.unpacked = vec![Kind::Chair];
        run.take_gun(Gun::Nailer);
        while run.win_car().is_some() {}
        for entry in run.entries(Page::Build) {
            let is_for_the_hands = matches!(entry, Entry::Found(_) | Entry::Wish(Wish::Build(_)));
            assert!(is_for_the_hands, "{entry:?}");
        }
        for bench in BENCHES {
            let entries = run.entries(Page::Station(bench));
            assert!(!entries.is_empty(), "{bench:?}");
            let is_elsewhere = |entry: &Entry| match entry {
                Entry::Wish(Wish::Make(recipe)) => recipe.bench() != bench,
                Entry::Wish(Wish::Build(kind)) => (*kind, bench) != (Kind::Watchdog, Kind::Forge),
                _ => true,
            };
            assert!(!entries.iter().any(is_elsewhere), "{bench:?}");
        }
    }
}
