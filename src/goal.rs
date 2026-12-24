//! What the player wants to have next. They pick it on the page of recipes, and only that one is on
//! the screen.

use crate::{
    art::Look,
    cold::Stage,
    interact::Action,
    learn::Recipe,
    run::{Journey, Loot, Run, Socket},
    train::{CARS, Cost, Kind},
};

/// Something that can be pinned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wish {
    Build(Kind),
    Make(Recipe),
    /// The next car.
    Door,
}

/// A row on the page of recipes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entry {
    Wish(Wish),
    /// Brought home and not put anywhere yet.
    Found(Kind),
    /// Stands in the train and can be moved.
    Standing(u32),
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

    /// Where the pieces go in.
    pub fn place(self) -> &'static str {
        match self {
            Wish::Build(_) => "in the train, key B",
            Wish::Make(recipe) => match recipe.bench() {
                Kind::Stand => "at the gun vice",
                _ => "at the workbench",
            },
            Wish::Door => "at its door",
        }
    }

    /// What to do once all pieces are there.
    pub fn ready(self, run: &Run) -> &'static str {
        match self {
            Wish::Build(_) if run.pinned_plan().is_none() => "Drawn. Hold E.",
            Wish::Build(_) => "Ready. Press B.",
            Wish::Make(recipe) if recipe.bench() == Kind::Stand => "Go to the gun vice.",
            Wish::Make(_) => "Go to the workbench.",
            Wish::Door => "Go to its door.",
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
    /// The pinned thing for the train, as long as nobody has drawn it.
    pub fn pinned_plan(&self) -> Option<Kind> {
        match self.pinned {
            Some(Wish::Build(kind)) => self
                .belongings
                .iter()
                .all(|thing| thing.kind != kind || kind == Kind::Watchdog && thing.is_built())
                .then_some(kind),
            _ => None,
        }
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

    /// All that is on the page of recipes: what is new, what can stand in the train, what can be
    /// made, and what stands there already.
    pub fn entries(&self) -> Vec<Entry> {
        let (new, known): (Vec<Wish>, Vec<Wish>) = self
            .wishes()
            .into_iter()
            .partition(|wish| self.is_new(*wish));
        let standing = self
            .belongings
            .iter()
            .filter(|thing| thing.is_built() && thing.kind != Kind::Stove);
        new.into_iter()
            .map(Entry::Wish)
            .chain(self.unpacked.iter().map(|kind| Entry::Found(*kind)))
            .chain(known.into_iter().map(Entry::Wish))
            .chain(standing.map(|thing| Entry::Standing(thing.id)))
            .collect()
    }

    /// Where somebody begins to read who wants to build.
    pub fn first_building(&self) -> usize {
        let entries = self.entries();
        let find = |is_it: &dyn Fn(&Entry) -> bool| entries.iter().position(is_it);
        let pinned = self.pinned_plan().map(Wish::Build).map(Entry::Wish);
        find(&|entry| Some(*entry) == pinned)
            .or_else(|| find(&|entry| matches!(entry, Entry::Found(_))))
            .or_else(|| find(&|entry| matches!(entry, Entry::Wish(Wish::Build(_)))))
            .or_else(|| find(&|entry| matches!(entry, Entry::Standing(_))))
            .unwrap_or(0)
    }

    /// Whether there is at least one piece at home that would go into it.
    pub fn can_begin(&self, kind: Kind) -> bool {
        let cost = kind.make().cost;
        cost.wood > 0 && self.wood > 0 || cost.scrap > 0 && self.scrap > 0
    }

    /// Whether it was not on the page of recipes yet when the player looked there last.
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
    fn a_pinned_recipe_counts_what_is_carried_stored_and_paid() {
        let mut run = Run::new(1, Legacy::default());
        let wish = run.pinned.unwrap();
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
}
