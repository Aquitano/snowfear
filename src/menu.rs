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
    journey::{hours_to, ride_lasts},
    learn::Recipe,
    player::Player,
    run::{Job, Loot, Run, SLOTS, Screen},
    sound::{By, Cue, by},
    steps,
    strangers::Stranger,
    train::{Cost, Kind},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    Routes,
    /// What this kind of bench can make.
    Bench(Kind),
    /// Three cards, one of them stays.
    Learn,
    /// What the player and the train have.
    Pack,
    /// Everything that can be had, to pin one of it.
    Recipes,
    Pause,
}

/// How many rows a page shows at once.
pub const ROWS: usize = 5;

/// Something on the page of the pack that can be picked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pocket {
    /// Lies there with so many others of its kind. The first number is what the player carries.
    Goods(Loot, u32, u32),
    Item(Item),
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
            Pocket::Item(Item::Gun(gun)) => gun.name(),
            Pocket::Item(Item::Flare) => "Flares",
            Pocket::Part(part) => part.recipe().name(),
            Pocket::Worn(Recipe::Edge) => "Sharp bar",
            Pocket::Worn(recipe) => recipe.name(),
        }
    }

    /// What it is for, in one line.
    pub fn about(self) -> &'static str {
        match self {
            Pocket::Goods(Loot::Coal, ..) => "Goes into the stove. One piece burns for 15 seconds.",
            Pocket::Goods(Loot::Wood, ..) => "For building. It also burns, but not for long.",
            Pocket::Goods(Loot::Scrap, ..) => {
                "For building, and for rounds at the cartridge press."
            }
            Pocket::Goods(..) => "All guns use them.",
            Pocket::Item(Item::Flare) => {
                "Throw one with the left button. Nothing comes near while it burns."
            }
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
    /// worn, then loose parts, then what fits into the quick slots.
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
            .then_some(Pocket::Item(Item::Flare));
        let guns = self
            .me
            .guns
            .iter()
            .map(|held| Pocket::Item(Item::Gun(held.gun)));
        goods
            .into_iter()
            .chain(worn)
            .chain(parts)
            .chain(flares)
            .chain(guns)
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
    }
}

#[derive(Resource, Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    /// The first row that is shown.
    top: usize,
    /// Seconds it has been open.
    pub age: f32,
}

/// A page that opens by itself takes no key before this, so nobody chooses what they have not seen.
const TIME_TO_LOOK: f32 = 0.45;

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn stops_the_world(&self) -> bool {
        matches!(self.kind, Some(MenuKind::Pause | MenuKind::Learn))
    }

    /// The cursor starts on the first thing that can be chosen.
    pub fn open(&mut self, kind: MenuKind, run: &Run) {
        let rows = menu_rows(kind, run);
        *self = Self {
            kind: Some(kind),
            cursor: rows.iter().position(|row| row.enabled).unwrap_or(0),
            ..default()
        };
        self.keep_in_sight();
    }

    pub fn go_to(&mut self, row: usize) {
        self.cursor = row;
        self.keep_in_sight();
    }

    pub fn first_row(&self) -> usize {
        match self.kind {
            // Everything has a place of its own there.
            Some(MenuKind::Pack) => 0,
            _ => self.top,
        }
    }

    /// Moves a long list just as far as the cursor needs it.
    fn keep_in_sight(&mut self) {
        let least = (self.cursor + 1).saturating_sub(ROWS);
        self.top = self.top.clamp(least, self.cursor);
    }

    /// Moves a long list under the mouse, and takes the cursor along.
    fn scroll(&mut self, by: i32, rows: usize) {
        let most = rows.saturating_sub(ROWS);
        self.top = self.top.saturating_add_signed(by as isize).min(most);
        self.cursor = self.cursor.clamp(self.top, self.top + ROWS - 1);
    }

    /// How many rows there are above and below those that are shown.
    pub fn hidden(&self, rows: usize) -> (usize, usize) {
        let first = self.first_row();
        (first, rows.saturating_sub(first + ROWS))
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
    /// Rows the wheel has turned down.
    pub scroll: i32,
    /// It is not over the page.
    pub beside: bool,
}

pub struct MenuRow {
    pub label: String,
    /// Under the headings of the page.
    pub cells: [String; 3],
    pub detail: String,
    pub icon: Option<Icon>,
    pub enabled: bool,
    /// What the key does with it.
    pub verb: &'static str,
}

impl MenuKind {
    pub fn title(self) -> &'static str {
        match self {
            MenuKind::Routes => "ROUTE",
            MenuKind::Bench(Kind::Stand) => "GUN VICE",
            MenuKind::Bench(_) => "WORKBENCH",
            MenuKind::Learn => "YOU LEARN",
            MenuKind::Pack => "PACK",
            MenuKind::Recipes => "RECIPES",
            MenuKind::Pause => "PAUSE",
        }
    }

    pub fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => {
                let ride = ride_lasts(run.fire.notch);
                let (fire, needs) = run.fire_for_a_ride();
                let coal = run.coal;
                let reaches = match needs {
                    0 => "It reaches.".into(),
                    _ if coal < needs => format!("TOO SHORT: takes {needs} coal, you have {coal}."),
                    _ => format!("Takes {needs} more coal, you have {coal}."),
                };
                format!("Ride {ride:.0} s, fire {fire:.0} s.\n{reaches}")
            }
            MenuKind::Learn if run.trips == 0 && run.level == 1 => {
                "You have been here before.".into()
            }
            MenuKind::Learn => format!("Level {}. Take one.", run.level),
            MenuKind::Bench(_) | MenuKind::Recipes => {
                format!("Wood: {}  Scrap: {}", run.wood, run.scrap)
            }
            MenuKind::Pack => match run.me.bag.len() {
                0 => "Your bag is empty.".into(),
                carried => format!("Bag: {carried} of {}", run.bag_size()),
            },
            MenuKind::Pause => String::new(),
        }
    }

    /// Whether the note is something to worry about.
    pub fn is_urgent(self, run: &Run) -> bool {
        self == MenuKind::Routes && run.fire_for_a_ride().1 > run.coal
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "wood", "scrap"],
            MenuKind::Bench(_) => ["wood", "scrap", ""],
            MenuKind::Recipes => ["wood", "scrap", " "],
            MenuKind::Learn | MenuKind::Pack | MenuKind::Pause => [""; 3],
        }
    }
}

fn dots(count: u8) -> String {
    "*".repeat(count as usize)
}

fn prices(cost: Cost) -> [String; 3] {
    let number = |amount: u32| match amount {
        0 => String::new(),
        _ => amount.to_string(),
    };
    [number(cost.wood), number(cost.scrap), String::new()]
}

fn recipes(run: &Run, bench: Kind) -> Vec<Recipe> {
    run.known
        .iter()
        .copied()
        .filter(|recipe| recipe.bench() == bench && run.can_use(*recipe))
        .collect()
}

fn plain(label: impl Into<String>, detail: impl Into<String>) -> MenuRow {
    MenuRow {
        label: label.into(),
        cells: default(),
        detail: detail.into(),
        icon: None,
        enabled: true,
        verb: "choose",
    }
}

fn entry_row(entry: Entry, run: &Run) -> MenuRow {
    let word = |word: &str| [String::new(), String::new(), word.into()];
    match entry {
        Entry::Found(kind) => MenuRow {
            cells: word("found"),
            icon: Some(kind.icon()),
            verb: "put it up",
            ..plain(kind.make().title, kind.make().about)
        },
        Entry::Standing(id) => {
            let Some(thing) = run.belonging(id) else {
                return plain("", "");
            };
            let make = thing.kind.make();
            MenuRow {
                cells: word("move"),
                icon: Some(thing.kind.icon()),
                verb: "move it",
                ..plain(
                    make.title,
                    format!("Stands in car {}. {}", thing.car() + 1, make.about),
                )
            }
        }
        Entry::Wish(wish) => {
            let drawn = drawn(run, wish);
            let mut cells = prices(wish.cost(run));
            cells[2] = match (run.pinned == Some(wish), wish.is_affordable(run)) {
                _ if drawn.is_some() => "drawn",
                (true, _) => "pinned",
                (_, true) => "enough",
                _ => "",
            }
            .into();
            let name = wish.name(run);
            MenuRow {
                cells,
                icon: Some(wish.icon()),
                verb: match wish {
                    Wish::Build(_) if drawn.is_some() => "move the drawing",
                    Wish::Build(kind) if run.can_begin(kind) => "place it",
                    _ => "pin or unpin",
                },
                ..plain(
                    if run.is_new(wish) {
                        format!("{name} (new)")
                    } else {
                        name
                    },
                    format!("{} Made {}.", wish.about(), wish.place()),
                )
            }
        }
    }
}

/// The blueprint of it that already lies in the train.
fn drawn(run: &Run, wish: Wish) -> Option<u32> {
    run.belongings
        .iter()
        .find(|thing| wish == Wish::Build(thing.kind) && !thing.is_built())
        .map(|thing| thing.id)
}

/// Pins a recipe, or gives into the hands what can stand in the train.
fn pick_entry(
    run: &mut Run,
    player: &mut Player,
    entry: Entry,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
) {
    let is_free = player.aboard && !player.is_threatened;
    let why_not = if player.aboard {
        "Not while something is in here."
    } else {
        "That only works in the train."
    };
    let (kind, takes_up) = match entry {
        Entry::Wish(wish) => {
            let plan = match wish {
                Wish::Build(kind) => Some(kind),
                _ => None,
            };
            let id = drawn(run, wish);
            let begins = plan.filter(|kind| is_free && run.can_begin(*kind));
            if id.is_none() && begins.is_none() {
                run.has_pinned = true;
                run.pinned = (run.pinned != Some(wish)).then_some(wish);
                if let (Some(kind), Some(_)) = (plan, run.pinned) {
                    let make = kind.make();
                    let Cost { wood, scrap } = make.cost;
                    say.write(Say::new(match run.can_begin(kind) {
                        true => why_not.into(),
                        false => format!("That takes {wood} wood and {scrap} scrap."),
                    }));
                }
                return;
            }
            run.has_pinned = true;
            run.pinned = Some(wish);
            (plan, id)
        }
        Entry::Found(kind) => (Some(kind), None),
        Entry::Standing(id) => (None, Some(id)),
    };
    if !is_free {
        say.write(Say::new(why_not));
        return;
    }
    if let Some(id) = takes_up {
        if run.copy_of(id) == Some(Disguise::Swap) {
            run.flush_out();
            cues.write(by(Cue::CopyRises));
            say.write(Say::new("It holds on to your hands."));
            return;
        }
        player.placing = Placing::lift(run, id);
    } else if let Some(kind) = kind {
        player.placing = Some(Placing::new(match entry {
            Entry::Found(_) => What::Unpacked(kind),
            _ => What::Plan(kind),
        }));
    }
    cues.write(by(Cue::PickUp));
}

fn menu_rows(kind: MenuKind, run: &Run) -> Vec<MenuRow> {
    match kind {
        MenuKind::Routes => run
            .forks
            .iter()
            .map(|fork| {
                let [coal, wood, scrap] = fork.stop.riches();
                let arrives = run.hour + hours_to(fork.stop, run.hour);
                let cold = degrees(fork.stop, run.trips + 1, arrives);
                MenuRow {
                    cells: [dots(coal), dots(wood), dots(scrap)],
                    ..plain(format!("{}  {cold}°", fork.stop.name()), fork.hint())
                }
            })
            .collect(),
        MenuKind::Bench(bench) => {
            let recipes = recipes(run, bench);
            if recipes.is_empty() {
                let why = match bench {
                    Kind::Stand if run.me.guns.is_empty() => "You need a gun first.",
                    _ => "Find drawings in lockers and in the other train's chests.",
                };
                return vec![MenuRow {
                    enabled: false,
                    ..plain("Nothing to make", why)
                }];
            }
            recipes
                .into_iter()
                .map(|recipe| {
                    let is_lying_there = run.job(bench).is_some_and(|job| job.recipe == recipe);
                    let name = recipe.name();
                    MenuRow {
                        cells: prices(recipe.cost()),
                        icon: Some(recipe.icon()),
                        ..plain(
                            if is_lying_there {
                                format!("{name} (begun)")
                            } else {
                                name.into()
                            },
                            recipe.about(),
                        )
                    }
                })
                .collect()
        }
        MenuKind::Learn => run
            .cards
            .iter()
            .map(|card| MenuRow {
                cells: [card.kind().into(), String::new(), String::new()],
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
        MenuKind::Recipes => {
            let known = run.entries().into_iter().map(|entry| entry_row(entry, run));
            let unknown = run.unknown_recipes().len();
            let rest = (unknown > 0).then(|| MenuRow {
                enabled: false,
                ..plain(
                    format!("{unknown} more you do not know"),
                    "Find drawings in lockers and in the other train's chests. Some come with a level.",
                )
            });
            known.chain(rest).collect()
        }
        MenuKind::Pause => vec![plain("Keep going", ""), plain("Give up", "End this round.")],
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
    mut calm_for: Local<f32>,
) {
    let is_calm = !strangers.iter().any(|other| other.is_hunting())
        && player.leap.is_none()
        && player.placing.is_none()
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
    menu.open(MenuKind::Learn, &run);
}

pub fn use_menu(
    mut controls: ResMut<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut screen: ResMut<NextState<Screen>>,
    mut player: Single<&mut Player>,
) {
    let wants_pack = controls.of(Button::Pack).just;
    let Some(kind) = menu.kind else {
        let opens = match (controls.pause, wants_pack) {
            _ if player.placing.is_some() => None,
            (true, _) => Some(MenuKind::Pause),
            // Whoever has pinned nothing most likely looks for something to pin.
            (_, true) if run.pinned.is_none() && !run.wishes().is_empty() => {
                Some(MenuKind::Recipes)
            }
            (_, true) => Some(MenuKind::Pack),
            _ => None,
        };
        if let Some(kind) = opens {
            menu.open(kind, &run);
            cues.write(by(Cue::MenuOpen));
        }
        return;
    };
    menu.age += steps::SECONDS;
    // A number that picks a row does not also change the weapon once the page is gone.
    let digit = controls.digit.take();
    let mouse = &controls.mouse;
    // Nobody gets away from a lesson, and somebody who is pushed does not read on.
    let may_close = kind != MenuKind::Learn;
    let is_pack = matches!(kind, MenuKind::Pack | MenuKind::Recipes);
    let closes = controls.pause || mouse.clicked && mouse.beside || is_pack && wants_pack;
    let is_torn_away = player.dazed > 0.0 && kind != MenuKind::Pause;
    if kind == MenuKind::Recipes && (closes || controls.turn != 0) {
        run.see_wishes();
    }
    if may_close && (closes || is_torn_away) {
        menu.kind = None;
        cues.write(by(Cue::MenuClose));
        return;
    }
    if is_pack && controls.turn != 0 {
        let other = match kind {
            MenuKind::Pack => MenuKind::Recipes,
            _ => MenuKind::Pack,
        };
        menu.open(other, &run);
        cues.write(by(Cue::MenuMove));
        return;
    }
    let rows = menu.rows(&run);
    if rows.is_empty() {
        menu.kind = None;
        return;
    }
    menu.cursor = menu.cursor.min(rows.len() - 1);
    if controls.step != 0 {
        menu.cursor = (menu.cursor as i32 + controls.step).rem_euclid(rows.len() as i32) as usize;
        cues.write(by(Cue::MenuMove));
    }
    menu.keep_in_sight();
    if mouse.scroll != 0 && kind != MenuKind::Pack {
        menu.scroll(mouse.scroll, rows.len());
    }
    // Keys and mouse mean the rows that are shown.
    let first = menu.first_row();
    let is_a_row = |row: &usize| *row < rows.len();
    let by_digit = digit
        .filter(|_| kind != MenuKind::Pack)
        .map(|digit| first + digit)
        .filter(is_a_row);
    if let Some(row) = by_digit {
        menu.cursor = row;
    }
    let under_mouse = mouse.row.map(|row| first + row).filter(is_a_row);
    if let Some(row) = under_mouse
        && menu.cursor != row
    {
        menu.cursor = row;
        cues.write(by(Cue::MenuMove));
    }
    if kind == MenuKind::Pack
        && let Some(slot) = digit.filter(|slot| *slot < SLOTS)
    {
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
    if !rows[menu.cursor].enabled {
        cues.write(by(Cue::MenuRefuse));
        return;
    }
    cues.write(by(Cue::MenuConfirm));
    let row = menu.cursor;
    if kind == MenuKind::Pack {
        if let Some(pocket) = run.pockets().get(row).copied() {
            use_pocket(&mut run, pocket, &mut say);
        }
        return;
    }
    menu.kind = None;
    match kind {
        MenuKind::Pack => {}
        MenuKind::Recipes => {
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
        MenuKind::Bench(bench) => {
            let Some(recipe) = recipes(&run, bench).get(row).copied() else {
                return;
            };
            run.pinned = Some(Wish::Make(recipe));
            if run.job(bench).is_none_or(|job| job.recipe != recipe) {
                run.lay_out(recipe);
                cues.write(by(Cue::Chalk));
            }
        }
        MenuKind::Learn => {
            let Some(card) = run.cards.get(row).copied() else {
                return;
            };
            run.learn(card);
            cues.write(by(Cue::LevelUp));
        }
        MenuKind::Pause => {
            if row == 1 {
                screen.set(Screen::Title);
            }
        }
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
        Pocket::Goods(..) | Pocket::Worn(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_only_moves_when_it_has_to() {
        let rows = ROWS + 4;
        let mut menu = Menu {
            cursor: ROWS + 1,
            ..default()
        };
        menu.keep_in_sight();
        assert_eq!((menu.first_row(), menu.hidden(rows)), (2, (2, 2)));
        // The mouse points at the first row that is shown.
        menu.cursor = 2;
        menu.keep_in_sight();
        assert_eq!(menu.first_row(), 2);
        menu.scroll(99, rows);
        assert_eq!((menu.cursor, menu.hidden(rows)), (4, (4, 0)));
        menu.scroll(-99, rows);
        assert_eq!((menu.cursor, menu.hidden(rows)), (4, (0, 4)));
    }
}
