//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    arms::{Gun, Item, Part},
    art::Look,
    controls::{Button, Controls},
    country::degrees,
    effects::{Banner, Say},
    furnish::{Placing, What},
    goal::{Entry, Line, Wish},
    haunt::Disguise,
    journey::{hours_to, ride_lasts},
    learn::Recipe,
    loot::loot_look,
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
    /// Three cards, one of them stays.
    Learn,
    /// What the player and the train have.
    Pack,
    /// Everything that can be made, put up or moved.
    Craft,
    Pause,
}

/// How many rows a page shows at once, and how many lines each half of the page of things to make.
pub const ROWS: usize = 7;
pub const LINES: usize = 9;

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
    pub fn look(self) -> Look {
        match self {
            Pocket::Goods(loot, ..) => loot_look(loot),
            Pocket::Item(item) => item.look(),
            Pocket::Flares => Look::FlareStick,
            Pocket::Part(part) => Look::Fitting(part),
            Pocket::Worn(recipe) => recipe.look(),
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
            Pocket::Goods(Loot::Coal, ..) => "Goes into the stove. One piece burns for 15 seconds.",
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
    /// The first row that is shown, or the first line in each half of a page.
    tops: [usize; 2],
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
        self.keep_in_sight(run);
    }

    pub fn go_to(&mut self, row: usize, run: &Run) {
        self.cursor = row;
        self.keep_in_sight(run);
    }

    pub fn first_row(&self) -> usize {
        match self.kind {
            // Everything has a place of its own there.
            Some(MenuKind::Pack | MenuKind::Craft) => 0,
            _ => self.tops[0],
        }
    }

    /// The first line of each half of the page of things to make.
    pub fn first_lines(&self) -> [usize; 2] {
        self.tops
    }

    /// Moves a long list just as far as the cursor needs it.
    fn keep_in_sight(&mut self, run: &Run) {
        let (half, line, shown) = match self.kind {
            Some(MenuKind::Craft) => match find(&run.page(), self.cursor) {
                Some((half, line)) => (half, line, LINES),
                None => return,
            },
            _ => (0, self.cursor, ROWS),
        };
        // The title of the first group is a line too.
        let highest = if line == 1 && shown == LINES { 0 } else { line };
        let least = (line + 1).saturating_sub(shown);
        self.tops[half] = self.tops[half].clamp(least.min(highest), highest);
    }

    /// Moves a long list under the mouse, and takes the cursor along.
    fn scroll(&mut self, by: i32, run: &Run) {
        if self.kind == Some(MenuKind::Craft) {
            let page = run.page();
            let half = find(&page, self.cursor).map_or(0, |(half, _)| half);
            let most = page[half].len().saturating_sub(LINES);
            let top = self.tops[half].saturating_add_signed(by as isize).min(most);
            self.tops[half] = top;
            let shown = page[half].iter().enumerate().skip(top).take(LINES);
            let rows: Vec<usize> = shown.filter_map(|(_, line)| row_of(line)).collect();
            if let (Some(first), Some(last)) = (rows.first(), rows.last()) {
                self.cursor = self.cursor.clamp(*first, *last);
            }
            return;
        }
        self.scroll_rows(by, self.rows(run).len());
    }

    fn scroll_rows(&mut self, by: i32, rows: usize) {
        let most = rows.saturating_sub(ROWS);
        let top = self.tops[0].saturating_add_signed(by as isize).min(most);
        self.tops[0] = top;
        self.cursor = self.cursor.clamp(top, top + ROWS - 1);
    }

    /// Up and down stay in one half of the page, left and right change it.
    fn walk(&mut self, step: i32, turn: i32, run: &Run) {
        let page = run.page();
        let Some((half, line)) = find(&page, self.cursor) else {
            return;
        };
        let rows = |half: usize| page[half].iter().filter_map(row_of).collect::<Vec<_>>();
        let here = rows(half);
        let at = here.iter().position(|row| *row == self.cursor).unwrap_or(0) as i32;
        self.cursor = here[(at + step).rem_euclid(here.len() as i32) as usize];
        if turn != 0 {
            let shown_at = line - self.tops[half].min(line);
            let other = 1 - half;
            let wanted = self.tops[other] + shown_at;
            let away = |index: &usize| index.abs_diff(wanted);
            let near = page[other]
                .iter()
                .enumerate()
                .filter_map(|(index, line)| Some((index, row_of(line)?)))
                .min_by_key(|(index, _)| away(index));
            if let Some((_, row)) = near {
                self.cursor = row;
            }
        }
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

fn row_of(line: &Line) -> Option<usize> {
    match line {
        Line::Row(row, _) => Some(*row),
        Line::Heading(_) => None,
    }
}

/// The half of the page in which a row is, and its line there.
fn find(page: &[Vec<Line>; 2], row: usize) -> Option<(usize, usize)> {
    page.iter().enumerate().find_map(|(half, lines)| {
        let line = lines.iter().position(|line| row_of(line) == Some(row))?;
        Some((half, line))
    })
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
    pub look: Option<Look>,
    pub enabled: bool,
}

impl MenuKind {
    pub fn title(self) -> &'static str {
        match self {
            MenuKind::Routes => "ROUTE",
            MenuKind::Learn => "YOU LEARN",
            MenuKind::Pack => "PACK",
            MenuKind::Craft => "BUILD",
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
            MenuKind::Craft => format!("Wood: {}  Scrap: {}", run.wood, run.scrap),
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
            MenuKind::Learn | MenuKind::Pack | MenuKind::Craft | MenuKind::Pause => [""; 3],
        }
    }
}

fn dots(count: u8) -> String {
    "*".repeat(count as usize)
}

fn plain(label: impl Into<String>, detail: impl Into<String>) -> MenuRow {
    MenuRow {
        label: label.into(),
        cells: default(),
        detail: detail.into(),
        look: None,
        enabled: true,
    }
}

fn entry_row(entry: Entry, run: &Run) -> MenuRow {
    let (look, name, about) = match entry {
        Entry::Found(kind) => {
            let make = kind.make();
            (
                make.look,
                make.title.into(),
                format!("You found it. {}", make.about),
            )
        }
        Entry::Standing(id) => {
            let Some(thing) = run.belonging(id) else {
                return plain("", "");
            };
            let make = thing.kind.make();
            let car = thing.car() + 1;
            (
                make.look,
                make.title.into(),
                format!("Stands in car {car}. Click to move it."),
            )
        }
        Entry::Wish(wish) => {
            let about = match wish {
                Wish::Make(recipe) if run.missing_bench(recipe).is_some() => {
                    format!("{} Click to get the bench for it.", wish.about())
                }
                _ => wish.about().into(),
            };
            (wish.look(), wish.name(run), about)
        }
        Entry::Unknown(count) => {
            return MenuRow {
                enabled: false,
                ..plain(
                    format!("{count} more you do not know"),
                    "Drawings lie in lockers and in the other train's chests. Some come with a level.",
                )
            };
        }
    };
    MenuRow {
        look: Some(look),
        ..plain(name, about)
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
        Entry::Unknown(_) => return,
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
                let [coal, wood, scrap] = fork.stop.riches();
                let arrives = run.hour + hours_to(fork.stop, run.hour);
                let cold = degrees(fork.stop, run.trips + 1, arrives);
                MenuRow {
                    cells: [dots(coal), dots(wood), dots(scrap)],
                    ..plain(format!("{}  {cold}°", fork.stop.name()), fork.hint())
                }
            })
            .collect(),
        MenuKind::Learn => run
            .cards
            .iter()
            .map(|card| MenuRow {
                cells: [card.kind().into(), String::new(), String::new()],
                look: Some(card.look()),
                ..plain(card.name(), card.about())
            })
            .collect(),
        MenuKind::Pack => run
            .pockets()
            .into_iter()
            .map(|pocket| MenuRow {
                look: Some(pocket.look()),
                ..plain(pocket.name(), pocket.about())
            })
            .collect(),
        MenuKind::Craft => run
            .entries()
            .into_iter()
            .map(|entry| entry_row(entry, run))
            .collect(),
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
            menu.open(kind, &run);
            if kind == MenuKind::Craft {
                menu.go_to(run.first_entry(), &run);
            }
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
    let (is_pack, is_craft) = (kind == MenuKind::Pack, kind == MenuKind::Craft);
    let closes = controls.pause
        || mouse.clicked && mouse.beside
        || is_pack && wants_pack
        || is_craft && wants_craft;
    let is_torn_away = player.dazed > 0.0 && kind != MenuKind::Pause;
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
    if is_craft && (controls.step != 0 || controls.turn != 0) {
        menu.walk(controls.step, controls.turn, &run);
        cues.write(by(Cue::MenuMove));
        menu.keep_in_sight(&run);
    } else if controls.step != 0 {
        menu.cursor = (menu.cursor as i32 + controls.step).rem_euclid(rows.len() as i32) as usize;
        cues.write(by(Cue::MenuMove));
        menu.keep_in_sight(&run);
    }
    if mouse.scroll != 0 && !is_pack {
        menu.scroll(mouse.scroll, &run);
    }
    // Keys and mouse mean the rows that are shown.
    let first = menu.first_row();
    let is_a_row = |row: &usize| *row < rows.len();
    let by_digit = digit
        .filter(|_| !is_pack && !is_craft)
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
    if !rows[menu.cursor].enabled {
        cues.write(by(Cue::MenuRefuse));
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
        Pocket::Goods(..) | Pocket::Flares | Pocket::Worn(_) => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_list_only_moves_when_it_has_to() {
        let rows = ROWS + 4;
        let run = Run::new(1, crate::legacy::Legacy::default());
        let mut menu = Menu {
            cursor: ROWS + 1,
            ..default()
        };
        menu.keep_in_sight(&run);
        assert_eq!((menu.first_row(), menu.hidden(rows)), (2, (2, 2)));
        // The mouse points at the first row that is shown.
        menu.cursor = 2;
        menu.keep_in_sight(&run);
        assert_eq!(menu.first_row(), 2);
        menu.scroll_rows(99, rows);
        assert_eq!((menu.cursor, menu.hidden(rows)), (4, (4, 0)));
        menu.scroll_rows(-99, rows);
        assert_eq!((menu.cursor, menu.hidden(rows)), (4, (0, 4)));
    }

    #[test]
    fn every_row_of_a_long_page_can_be_brought_into_sight() {
        let mut run = Run::new_hunted(1, crate::legacy::Legacy::default());
        run.unpacked = crate::train::FOUND.to_vec();
        for row in 0..run.entries().len() {
            let mut menu = Menu::default();
            menu.open(MenuKind::Craft, &run);
            menu.go_to(row, &run);
            let (half, line) = find(&run.page(), row).unwrap();
            let top = menu.first_lines()[half];
            assert!((top..top + LINES).contains(&line), "{row}");
        }
    }
}
