//! What there is to make, and what is laid out to be made next. Only that one is on the screen.

use crate::{
    art::Look,
    cold::Stage,
    interact::Action,
    learn::Recipe,
    run::{Journey, Loot, Run, Socket},
    train::{CARS, Cost, Kind},
};

/// Something that can be laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wish {
    Build(Kind),
    Make(Recipe),
    /// The next car.
    Door,
}

/// A row on the page of things to make.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Wish(Wish),
    /// Brought home and not put anywhere yet.
    Found(Kind),
    /// Stands in the train and can be moved.
    Standing(u32),
    /// So many more that nobody has shown the player yet.
    Unknown(usize),
}

/// The page has its rows in these groups, in this order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Group {
    Found,
    Machines,
    Standing,
    Weapons,
    Gear,
}

impl Group {
    pub fn title(self) -> &'static str {
        match self {
            Group::Found => "Found, not put up yet",
            Group::Machines => "Machines",
            Group::Standing => "Move",
            Group::Weapons => "Weapons",
            Group::Gear => "Parts and gear",
        }
    }

    /// The left or the right half of the page.
    pub fn column(self) -> usize {
        usize::from(self >= Group::Weapons)
    }
}

impl Entry {
    pub fn group(self) -> Group {
        match self {
            Entry::Found(_) => Group::Found,
            Entry::Wish(Wish::Build(_) | Wish::Door) => Group::Machines,
            Entry::Standing(_) => Group::Standing,
            Entry::Wish(Wish::Make(recipe)) if recipe.gun().is_some() => Group::Weapons,
            Entry::Wish(Wish::Make(_)) | Entry::Unknown(_) => Group::Gear,
        }
    }
}

/// A line on the page: the title of a group, or a row by its number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Line {
    Heading(Group),
    Row(usize, Entry),
}

impl Wish {
    pub fn name(self, run: &Run) -> String {
        match self {
            Wish::Build(kind) => kind.make().title.into(),
            Wish::Make(recipe) => recipe.name().into(),
            Wish::Door => format!("Open car {}", (run.cars_open + 1).min(CARS)),
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Wish::Build(kind) => kind.make().about,
            Wish::Make(recipe) => recipe.about(),
            Wish::Door => "More room, and whatever is behind the door.",
        }
    }

    pub fn cost(self, run: &Run) -> Cost {
        match self {
            Wish::Build(kind) => kind.make().cost,
            Wish::Make(recipe) => recipe.cost(),
            Wish::Door => run.door_cost(),
        }
    }

    /// What to do once all pieces are there.
    pub fn ready(self, run: &Run) -> &'static str {
        match self {
            Wish::Build(_) if run.plan_to_draw().is_none() => "Throw the pieces in.",
            Wish::Build(_) => "All there. Press E.",
            Wish::Make(recipe) if recipe.bench() == Kind::Stand => "All there. Go to the gun vice.",
            Wish::Make(_) => "All there. Go to the workbench.",
            Wish::Door => "All there. Go to its door.",
        }
    }

    pub fn look(self) -> Look {
        match self {
            Wish::Build(kind) => kind.make().look,
            Wish::Make(recipe) => recipe.look(),
            Wish::Door => Look::CarDoor,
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
            Wish::Door => run.door_paid,
        }
    }

    /// How many pieces of wood and scrap there are for it, on the player and at home, and how many
    /// it takes.
    pub fn pieces(self, run: &Run) -> [(Loot, u32, u32); 2] {
        let (cost, paid) = (self.cost(run), self.paid(run));
        let there = |loot: Loot, stored: u32, paid: u32, cost: u32| {
            let carried = run.me.bag.iter().filter(|other| **other == loot).count() as u32;
            (loot, (paid + stored + carried).min(cost), cost)
        };
        [
            there(Loot::Wood, run.wood, paid.wood, cost.wood),
            there(Loot::Scrap, run.scrap, paid.scrap, cost.scrap),
        ]
    }

    pub fn is_affordable(self, run: &Run) -> bool {
        self.pieces(run)
            .iter()
            .all(|(_, there, cost)| there == cost)
    }
}

impl Run {
    /// The thing for the train that comes next, as long as nobody has drawn it.
    pub fn plan_to_draw(&self) -> Option<Kind> {
        match self.goal {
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

    /// One goal less. What else is laid out takes its place.
    pub fn reach_goal(&mut self, wish: Wish) {
        if self.goal != Some(wish) {
            return;
        }
        let jobs = self.jobs.iter().flatten().map(|job| Wish::Make(job.recipe));
        let plans = self.belongings.iter().filter(|thing| !thing.is_built());
        let plans = plans.map(|thing| Wish::Build(thing.kind));
        self.goal = jobs.chain(plans).find(|other| *other != wish);
    }

    /// The bench a recipe needs, if it does not stand in the train yet.
    pub fn missing_bench(&self, recipe: Recipe) -> Option<Kind> {
        let bench = recipe.bench();
        (!self.has_built(bench)).then_some(bench)
    }

    /// Everything the player knows how to get and does not have yet, what is new first.
    pub fn wishes(&self) -> Vec<Wish> {
        let builds = self
            .plans
            .iter()
            .filter(|kind| **kind == Kind::Watchdog || !self.has_built(**kind))
            .map(|kind| Wish::Build(*kind));
        let makes = self
            .known
            .iter()
            .filter(|recipe| self.can_use(**recipe))
            .map(|recipe| Wish::Make(*recipe));
        let door = (self.cars_open < CARS && self.has_built(Kind::Workbench)).then_some(Wish::Door);
        let mut wishes: Vec<Wish> = builds.chain(door).chain(makes).collect();
        wishes.sort_by_key(|wish| !self.is_new(*wish));
        wishes
    }

    /// All that is on the page, group by group.
    pub fn entries(&self) -> Vec<Entry> {
        let found = self.unpacked.iter().map(|kind| Entry::Found(*kind));
        let standing = self
            .belongings
            .iter()
            .filter(|thing| thing.is_built() && thing.kind != Kind::Stove)
            .map(|thing| Entry::Standing(thing.id));
        let unknown = Some(self.unknown_recipes().len()).filter(|count| *count > 0);
        let mut entries: Vec<Entry> = found
            .chain(self.wishes().into_iter().map(Entry::Wish))
            .chain(standing)
            .chain(unknown.map(Entry::Unknown))
            .collect();
        entries.sort_by_key(|entry| entry.group());
        entries
    }

    /// The lines of both halves of the page.
    pub fn page(&self) -> [Vec<Line>; 2] {
        let mut halves = [Vec::new(), Vec::new()];
        let mut last = None;
        for (index, entry) in self.entries().into_iter().enumerate() {
            let group = entry.group();
            let half = &mut halves[group.column()];
            if last.replace(group) != Some(group) {
                half.push(Line::Heading(group));
            }
            half.push(Line::Row(index, entry));
        }
        halves
    }

    pub fn first_of(&self, group: Group) -> usize {
        let entries = self.entries();
        let first = |wanted: Group| entries.iter().position(|entry| entry.group() == wanted);
        first(group)
            .or_else(|| first(Group::Gear))
            .unwrap_or_default()
    }

    /// Where somebody begins to read: what they have found, or what is laid out.
    pub fn first_entry(&self) -> usize {
        let goal = self.goal.map(Entry::Wish);
        let entries = self.entries();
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
        !self.seen.contains(&wish)
    }

    pub fn see_wishes(&mut self) {
        for wish in self.wishes() {
            if self.is_new(wish) {
                self.seen.push(wish);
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
        true if run.is_draughty => Some(Action::Window),
        true if is_docked && run.trips == 0 && run.wood + run.scrap == 0 => Some(Action::StepOut),
        false if run.rival.is_beside() && !run.rival.is_last() => Some(Action::Coupling),
        false if is_docked && (is_freezing || run.is_bag_full()) => Some(Action::Board),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::legacy::Legacy;

    #[test]
    fn a_goal_counts_what_is_carried_stored_and_paid() {
        let mut run = Run::new(1, Legacy::default());
        let wish = run.goal.unwrap();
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
        assert!(!run.wishes().into_iter().any(|wish| run.is_new(wish)));
        run.known.push(Recipe::Scattergun);
        assert_eq!(run.wishes()[0], Wish::Make(Recipe::Scattergun));
        run.see_wishes();
        assert_ne!(run.wishes()[0], Wish::Make(Recipe::Scattergun));
    }

    #[test]
    fn the_corner_goes_on_with_what_else_is_laid_out() {
        let mut run = Run::new(1, Legacy::default());
        run.lay_out(Recipe::Nailer);
        run.lay_out(Recipe::Drum);
        assert_eq!(run.goal, Some(Wish::Make(Recipe::Drum)));
        run.reach_goal(Wish::Make(Recipe::Drum));
        assert_eq!(run.goal, Some(Wish::Make(Recipe::Nailer)));
        run.jobs = [None; 2];
        run.reach_goal(Wish::Make(Recipe::Nailer));
        assert_eq!(run.goal, None);
    }
}
