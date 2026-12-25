//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    arms::{Gun, Item, Part},
    art::icons::Icon,
    controls::{Button, Controls},
    country::degrees,
    effects::{Banner, Say},
    furnish::{Placing, What},
    goal::{Entry, Wish},
    haunt::Disguise,
    intro::Opening,
    journey::hours_to,
    learn::Recipe,
    player::Player,
    run::{Job, Loot, Run, SLOTS},
    sound::{By, Cue, by},
    steps,
    strangers::Stranger,
    train::{Cost, Kind},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    /// Before a round.
    Title,
    /// How two get on the same train.
    Friend,
    Routes,
    /// Three cards, one of them stays.
    Learn,
    /// What the player and the train have.
    Pack,
    /// Everything that can be made, put up or moved.
    Craft,
    Pause,
    /// What each key does.
    Controls,
}

/// The most rows a list has.
pub const ROWS: usize = 2;

/// Something on the page of the pack that can be picked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pocket {
    /// Lies there with so many others of its kind. The first number is what the player carries.
    Goods(Loot, u32, u32),
    Item(Item),
    Flares,
    /// Loose, and fits on the weapon in the hand.
    Part(Part),
    /// Worn or carried, and always in use.
    Worn(Recipe),
}

impl Pocket {
    pub fn icon(self) -> Icon {
        match self {
            Pocket::Goods(Loot::Coal, ..) => Icon::Coal,
            Pocket::Goods(Loot::Wood, ..) => Icon::Wood,
            Pocket::Goods(Loot::Scrap, ..) => Icon::Scrap,
            Pocket::Goods(..) => Icon::Rounds,
            Pocket::Item(item) => item.into(),
            Pocket::Flares => Icon::Flare,
            Pocket::Part(part) => part.into(),
            Pocket::Worn(recipe) => recipe.icon(),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Pocket::Goods(Loot::Coal, ..) => "Coal",
            Pocket::Goods(Loot::Wood, ..) => "Wood",
            Pocket::Goods(Loot::Scrap, ..) => "Scrap",
            Pocket::Goods(..) => "Rounds",
            Pocket::Item(item) => item.name(),
            Pocket::Flares => "Flares",
            Pocket::Part(part) => part.recipe().name(),
            Pocket::Worn(Recipe::Edge) => "Sharp bar",
            Pocket::Worn(recipe) => recipe.name(),
        }
    }

    /// What it is for, in one line.
    pub fn about(self) -> &'static str {
        match self {
            Pocket::Goods(Loot::Coal, ..) => {
                "Goes into the stove. One piece is one block of the fire."
            }
            Pocket::Goods(Loot::Wood, ..) => "For building. It also burns, but not for long.",
            Pocket::Goods(Loot::Scrap, ..) => {
                "For building, and for rounds at the cartridge press."
            }
            Pocket::Goods(..) => "All guns use them.",
            Pocket::Flares => "F throws one. Nothing comes near while it burns.",
            Pocket::Item(Item::Bar) => "Never leaves you. The right button always strikes with it.",
            Pocket::Item(Item::Gun(Gun::Nailer)) => Recipe::Nailer.about(),
            Pocket::Item(Item::Gun(Gun::Scattergun)) => Recipe::Scattergun.about(),
            Pocket::Item(Item::Gun(Gun::Longarm)) => Recipe::Longarm.about(),
            Pocket::Item(Item::Gun(Gun::Organ)) => Recipe::Organ.about(),
            Pocket::Part(part) => part.recipe().about(),
            Pocket::Worn(recipe) => recipe.about(),
        }
    }
}

impl Run {
    /// Everything on the page of the pack, in the order of its places: goods, then things that are
    /// worn, then loose parts and flares, then the weapons.
    pub fn pockets(&self) -> Vec<Pocket> {
        let goods = [
            (Loot::Coal, self.coal),
            (Loot::Wood, self.wood),
            (Loot::Scrap, self.scrap),
            (Loot::Rounds, self.rounds),
        ];
        let goods = goods.map(|(loot, stored)| {
            let carried = self.me.bag.iter().filter(|other| **other == loot).count();
            Pocket::Goods(loot, carried as u32, stored)
        });
        let worn = [Recipe::Edge, Recipe::Coat, Recipe::Tin]
            .into_iter()
            .filter(|recipe| self.has_made(*recipe))
            .map(Pocket::Worn);
        let parts = self.loose.iter().map(|part| Pocket::Part(*part));
        let flares = self
            .known
            .contains(&Recipe::Flares)
            .then_some(Pocket::Flares);
        let guns = self.me.guns.iter().map(|held| Item::Gun(held.gun));
        let weapons = [Item::Bar].into_iter().chain(guns).map(Pocket::Item);
        goods
            .into_iter()
            .chain(worn)
            .chain(parts)
            .chain(flares)
            .chain(weapons)
            .collect()
    }

    /// Lays something out on its bench to be made. What was put into the last one comes back.
    pub fn lay_out(&mut self, recipe: Recipe) {
        let new = Job {
            recipe,
            paid: Cost::default(),
        };
        if let Some(old) = self.job_mut(recipe.bench()).replace(new) {
            self.wood += old.paid.wood;
            self.scrap += old.paid.scrap;
        }
        self.goal = Some(Wish::Make(recipe));
    }
}

#[derive(Resource, Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    /// Seconds it has been open.
    pub age: f32,
    /// The age at which somebody chose to give up and was asked once more.
    pub asked_at: Option<f32>,
}

/// A page that opens by itself takes no key before this, so nobody chooses what they have not seen.
const TIME_TO_LOOK: f32 = 0.45;

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn stops_the_world(&self) -> bool {
        matches!(
            self.kind,
            Some(MenuKind::Pause | MenuKind::Controls | MenuKind::Learn)
        )
    }

    pub fn open(&mut self, kind: MenuKind) {
        *self = Self {
            kind: Some(kind),
            ..default()
        };
    }

    /// Among the icons, left and right go to the next one, up and down to the next group.
    fn walk(&mut self, step: i32, turn: i32, entries: &[Entry]) {
        let count = entries.len() as i32;
        let next = |from: usize, by: i32| (from as i32 + by).rem_euclid(count) as usize;
        self.cursor = next(self.cursor, turn);
        if step == 0 {
            return;
        }
        let here = entries[self.cursor].group();
        let is_elsewhere = |row: &usize| entries[*row].group() != here;
        let ways = (1..count).map(|away| next(self.cursor, step * away));
        let there = ways.into_iter().find(is_elsewhere).unwrap_or(self.cursor);
        // The first one of it.
        let group = entries[there].group();
        let first = entries.iter().position(|entry| entry.group() == group);
        self.cursor = first.unwrap_or(there);
    }

    /// What can be chosen on the open page.
    pub fn rows(&self, run: &Run) -> Vec<MenuRow> {
        self.kind.map_or(Vec::new(), |kind| menu_rows(kind, run))
    }
}

/// What the mouse does on the open page.
#[derive(Resource, Default, Clone, Debug)]
pub struct Mouse {
    /// The row under it, if it has just moved or clicked.
    pub row: Option<usize>,
    pub clicked: bool,
    /// It is not over the page.
    pub beside: bool,
}

pub struct MenuRow {
    pub label: String,
    /// What sort of thing it is, on a card.
    pub kind: &'static str,
    pub detail: String,
    pub icon: Option<Icon>,
}

impl MenuKind {
    pub fn title(self) -> &'static str {
        match self {
            MenuKind::Title => "SNOWFEAR",
            MenuKind::Friend => "WITH A FRIEND",
            MenuKind::Routes => "ROUTE",
            MenuKind::Learn => "YOU LEARN",
            MenuKind::Pack => "PACK",
            MenuKind::Craft => "BUILD",
            MenuKind::Pause => "PAUSE",
            MenuKind::Controls => "CONTROLS",
        }
    }

    pub fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => {
                // Pieces of coal, because they are what somebody can do about it.
                let (_, needs) = run.fire_for_a_ride();
                let coal = run.coal;
                match needs {
                    0 => "The fire lasts until there.".into(),
                    _ if coal < needs => format!("TOO SHORT: takes {needs} coal, you have {coal}."),
                    _ => format!("Takes {needs} more coal, you have {coal}."),
                }
            }
            MenuKind::Learn if run.trips == 0 && run.level == 1 => {
                "You have been here before.".into()
            }
            MenuKind::Learn => format!("Level {}. Take one.", run.level),
            MenuKind::Craft => format!("Wood: {}  Scrap: {}", run.wood, run.scrap),
            MenuKind::Pack => match run.me.bag.len() {
                0 => "Your bag is empty.".into(),
                carried => format!("Bag: {carried} of {}", run.bag_size()),
            },
            MenuKind::Title | MenuKind::Friend | MenuKind::Pause | MenuKind::Controls => {
                String::new()
            }
        }
    }

    /// Whether the note is something to worry about.
    pub fn is_urgent(self, run: &Run) -> bool {
        self == MenuKind::Routes && run.fire_for_a_ride().1 > run.coal
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "wood", "scrap"],
            _ => [""; 3],
        }
    }
}

fn plain(label: impl Into<String>, detail: impl Into<String>) -> MenuRow {
    MenuRow {
        label: label.into(),
        kind: "",
        detail: detail.into(),
        icon: None,
    }
}

fn entry_row(entry: Entry, run: &Run) -> MenuRow {
    let row = |icon: Icon, name: String, about: &str| MenuRow {
        icon: Some(icon),
        ..plain(name, about)
    };
    match entry {
        Entry::Found(kind) => row(kind.icon(), kind.make().title.into(), kind.make().about),
        Entry::Standing(id) => run.belonging(id).map_or(plain("", ""), |thing| {
            let make = thing.kind.make();
            row(thing.kind.icon(), make.title.into(), make.about)
        }),
        Entry::Wish(wish) => row(wish.icon(), wish.name(run), wish.about()),
    }
}

/// Lays out what has been picked, or gives it into the hands if it can stand in the train.
fn pick_entry(
    run: &mut Run,
    player: &mut Player,
    entry: Entry,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
) {
    let mut wanted = match entry {
        Entry::Found(kind) => What::Unpacked(kind),
        Entry::Standing(id) => What::Lifted(id),
        Entry::Wish(Wish::Build(kind)) => What::Plan(kind),
        Entry::Wish(Wish::Door) => {
            run.goal = Some(Wish::Door);
            say.write(Say::new("Throw the pieces in at the door behind the car."));
            return;
        }
        Entry::Wish(Wish::Make(recipe)) => match run.missing_bench(recipe) {
            None => {
                let bench = recipe.bench();
                if run.job(bench).is_none_or(|job| job.recipe != recipe) {
                    run.lay_out(recipe);
                    cues.write(by(Cue::Chalk));
                }
                run.goal = Some(Wish::Make(recipe));
                let name = recipe.name();
                let bench = bench.make().name;
                say.write(Say::new(format!("{name}: laid out on the {bench}.")));
                return;
            }
            Some(bench) => {
                // The vice only comes after the press, and nothing comes before the workbench.
                let way = [bench, Kind::Press, Kind::Workbench];
                let next = way
                    .into_iter()
                    .find(|kind| run.plans.contains(kind) && !run.has_built(*kind));
                let next = next.unwrap_or(Kind::Workbench);
                if run.drawn(next).is_some() {
                    run.goal = Some(Wish::Build(next));
                    let name = next.make().name;
                    say.write(Say::new(format!("The {name} has to be finished first.")));
                    return;
                }
                What::Plan(next)
            }
        },
    };
    if let What::Plan(kind) = wanted {
        run.goal = Some(Wish::Build(kind));
        if let Some(id) = run.drawn(kind) {
            wanted = What::Lifted(id);
        }
    }
    if !player.aboard || player.is_threatened {
        say.write(Say::new(if player.aboard {
            "Not while something is in here."
        } else {
            "You can put it up in the train."
        }));
        return;
    }
    if let What::Lifted(id) = wanted
        && run.copy_of(id) == Some(Disguise::Swap)
    {
        run.flush_out();
        cues.write(by(Cue::CopyRises));
        say.write(Say::new("It holds on to your hands."));
        return;
    }
    player.placing = match wanted {
        What::Lifted(id) => Placing::lift(run, id),
        _ => Some(Placing::new(wanted)),
    };
    cues.write(by(Cue::PickUp));
}

fn menu_rows(kind: MenuKind, run: &Run) -> Vec<MenuRow> {
    match kind {
        MenuKind::Routes => run
            .forks
            .iter()
            .map(|fork| {
                let arrives = run.hour + hours_to(fork.stop, run.hour);
                let cold = degrees(fork.stop, run.trips + 1, arrives);
                plain(format!("{}  {cold}°", fork.stop.name()), fork.hint())
            })
            .collect(),
        MenuKind::Learn => run
            .cards
            .iter()
            .map(|card| MenuRow {
                kind: card.kind(),
                icon: Some(card.icon()),
                ..plain(card.name(), card.about())
            })
            .collect(),
        MenuKind::Pack => run
            .pockets()
            .into_iter()
            .map(|pocket| MenuRow {
                icon: Some(pocket.icon()),
                ..plain(pocket.name(), pocket.about())
            })
            .collect(),
        MenuKind::Craft => run
            .entries()
            .into_iter()
            .map(|entry| entry_row(entry, run))
            .collect(),
        // These have choices.
        MenuKind::Title | MenuKind::Friend | MenuKind::Pause | MenuKind::Controls => Vec::new(),
    }
}

/// Offers something to learn as soon as nothing is after the player.
pub fn offer_lessons(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut menu: ResMut<Menu>,
    player: Single<&Player>,
    strangers: Query<&Stranger>,
    banner: Res<Banner>,
    opening: Res<Opening>,
    mut calm_for: Local<f32>,
) {
    let is_calm = !strangers.iter().any(|other| other.is_hunting())
        && player.leap.is_none()
        && player.placing.is_none()
        && !opening.is_on()
        // The first coal and all that wakes with it come before any page.
        && (run.trips > 0 || run.fire.turns_wheels())
        // What has just been finished has its moment first.
        && banner.left <= 0.0;
    *calm_for = if is_calm {
        *calm_for + time.delta_secs()
    } else {
        0.0
    };
    let is_due = run.lessons > 0 && run.ending.is_none() && *calm_for > 0.9;
    if !is_due || menu.is_open() {
        return;
    }
    run.deal_cards();
    if run.cards.is_empty() {
        run.lessons = 0;
        return;
    }
    menu.open(MenuKind::Learn);
}

pub fn use_menu(
    mut controls: ResMut<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut player: Single<&mut Player>,
) {
    // The last page has to come, or the round is not remembered.
    if run.ending.is_some() {
        menu.kind = None;
        return;
    }
    let wants_pack = controls.of(Button::Pack).just;
    let wants_craft = controls.of(Button::Craft).just;
    let Some(kind) = menu.kind else {
        let opens = match (controls.pause, wants_craft, wants_pack) {
            _ if player.placing.is_some() || player.leap.is_some() => None,
            (true, ..) => Some(MenuKind::Pause),
            (_, true, _) => Some(MenuKind::Craft),
            (.., true) => Some(MenuKind::Pack),
            _ => None,
        };
        if let Some(kind) = opens {
            menu.open(kind);
            if kind == MenuKind::Craft {
                menu.cursor = run.first_entry();
            }
            cues.write(by(Cue::MenuOpen));
        }
        return;
    };
    if !kind.choices().is_empty() {
        return;
    }
    menu.age += steps::SECONDS;
    // A number that picks a row does not also change the weapon once the page is gone.
    let digit = controls.digit.take();
    let mouse = &controls.mouse;
    // Nobody gets away from a lesson, and somebody who is pushed does not read on.
    let may_close = kind != MenuKind::Learn;
    let (is_pack, is_craft) = (kind == MenuKind::Pack, kind == MenuKind::Craft);
    let closes = controls.pause
        || mouse.clicked && mouse.beside
        || is_pack && wants_pack
        || is_craft && wants_craft;
    let is_torn_away = player.dazed > 0.0;
    let other = match (wants_pack, wants_craft) {
        (true, _) if is_craft => Some(MenuKind::Pack),
        (_, true) if is_pack => Some(MenuKind::Craft),
        _ => None,
    };
    if is_craft && (closes || other.is_some()) {
        run.see_wishes();
    }
    if may_close && (closes || is_torn_away) {
        menu.kind = None;
        cues.write(by(Cue::MenuClose));
        return;
    }
    if let Some(other) = other {
        menu.open(other);
        cues.write(by(Cue::MenuMove));
        return;
    }
    let rows = menu.rows(&run);
    if rows.is_empty() {
        menu.kind = None;
        return;
    }
    menu.cursor = menu.cursor.min(rows.len() - 1);
    if is_craft && (controls.step != 0 || controls.turn != 0) {
        menu.walk(controls.step, controls.turn, &run.entries());
        cues.write(by(Cue::MenuMove));
    } else if controls.step != 0 {
        menu.cursor = (menu.cursor as i32 + controls.step).rem_euclid(rows.len() as i32) as usize;
        cues.write(by(Cue::MenuMove));
    }
    let is_a_row = |row: &usize| *row < rows.len();
    let by_digit = digit.filter(|_| !is_pack && !is_craft).filter(is_a_row);
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let under_mouse = mouse.row.filter(is_a_row);
    if let Some(row) = under_mouse
        && menu.cursor != row
    {
        menu.cursor = row;
        cues.write(by(Cue::MenuMove));
    }
    if is_pack && let Some(slot) = digit.filter(|slot| *slot < SLOTS) {
        if let Some(Pocket::Item(item)) = run.pockets().get(menu.cursor).copied() {
            run.me.assign(item, slot);
            cues.write(by(Cue::Loaded));
        } else {
            cues.write(by(Cue::MenuRefuse));
        }
        return;
    }
    let clicked = mouse.clicked && under_mouse.is_some();
    if by_digit.is_none() && !clicked && !controls.confirm {
        return;
    }
    if kind == MenuKind::Learn && menu.age < TIME_TO_LOOK {
        return;
    }
    cues.write(by(Cue::MenuConfirm));
    let row = menu.cursor;
    if is_pack {
        if let Some(pocket) = run.pockets().get(row).copied() {
            use_pocket(&mut run, pocket, &mut say);
        }
        return;
    }
    menu.kind = None;
    match kind {
        MenuKind::Pack => {}
        MenuKind::Craft => {
            let entry = run.entries().get(row).copied();
            run.see_wishes();
            if let Some(entry) = entry {
                pick_entry(&mut run, &mut player, entry, &mut say, &mut cues);
            }
        }
        MenuKind::Routes => {
            let Some(fork) = run.forks.get(row).copied() else {
                return;
            };
            run.depart(fork.stop);
            run.forks = vec![fork];
            say.write(Say::new(format!("Next stop: {}.", fork.stop.name())));
        }
        MenuKind::Learn => {
            let Some(card) = run.cards.get(row).copied() else {
                return;
            };
            run.learn(card);
            cues.write(by(Cue::LevelUp));
        }
        MenuKind::Title | MenuKind::Friend | MenuKind::Pause | MenuKind::Controls => {}
    }
}

/// Takes a weapon in the hand, or fits a part to the one that is there.
fn use_pocket(run: &mut Run, pocket: Pocket, say: &mut MessageWriter<Say>) {
    match pocket {
        Pocket::Item(item) => {
            let slot = run.me.slots.iter().position(|other| *other == Some(item));
            match slot {
                Some(slot) => run.me.hand = slot,
                None => {
                    let hand = run.me.hand;
                    run.me.assign(item, hand);
                }
            }
            run.me.loading = 0.0;
        }
        Pocket::Part(part) => {
            let Some(held) = run.me.gun() else {
                say.write(Say::new("Take a gun into the hand first."));
                return;
            };
            run.fit(held.gun, part);
        }
        Pocket::Goods(..) | Pocket::Flares | Pocket::Worn(_) => {}
    }
}
