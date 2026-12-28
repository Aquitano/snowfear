//! Pages with a few rows to pick from.

use bevy::prelude::*;

use crate::{
    arms::{Item, Part},
    art::icons::Icon,
    controls::{Button, Controls},
    country::degrees,
    effects::{Banner, Gain, Say},
    furnish::{Placing, What},
    goal::{Entry, Page, Wish},
    haunt::Disguise,
    hud::pointer::DOUBLE_CLICK,
    interact::Target,
    intro::Opening,
    iso::Pos,
    journey::hours_to,
    learn::{Card, Recipe},
    party::Party,
    player::Player,
    room::Item as Standing,
    run::{Journey, Loot, Run, SLOTS},
    sound::{By, Cue, by},
    steps,
    stops::{Land, Stop},
    strangers::Stranger,
    train::Kind,
    turns::Away,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuKind {
    /// Before a round.
    Title,
    /// The land in which the round begins.
    Lands,
    /// Skills kept between rounds.
    Legacy,
    /// How several get on the same train.
    Friend,
    Crew {
        forget: bool,
    },
    /// Waits for the other one, or for an answer.
    Call,
    /// The other one is here.
    Together,
    /// A newer version is on its way.
    Update,
    Routes,
    /// Three cards, one of them stays.
    Learn,
    /// Two shared blueprints found at a facility.
    Blueprints,
    /// What the player and the train have.
    Pack,
    /// What one puts up with one's own hands.
    Build,
    /// What is made at one of the stations.
    Station(Kind),
    Pause,
    /// How loud each kind of sound is. In a round it lies behind the pause, else behind the title.
    Sound {
        in_round: bool,
    },
    /// What the player here has earned in all rounds, and what they wear.
    Trophies,
    Album(Land),
    /// What each key does.
    Controls,
    /// Anything in the game at once, for trying it out.
    Try,
    TryStop,
    TryNewStop,
    TryEvent,
}

/// The most rows a list has.
pub const ROWS: usize = 4;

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
    /// Its name, what it is for in one line, and its picture.
    pub fn facts(self) -> (&'static str, &'static str, Icon) {
        let about = |recipe: Recipe| Card::Recipe(recipe).facts();
        match self {
            Pocket::Goods(Loot::Coal, ..) => (
                "Coal",
                "Goes into the stove. One piece is one block of the fire.",
                Icon::Coal,
            ),
            Pocket::Goods(Loot::Wood, ..) => (
                "Wood",
                "For building. It also burns, but not for long.",
                Icon::Wood,
            ),
            Pocket::Goods(Loot::Scrap, ..) => {
                ("Scrap", "For building, and for rounds.", Icon::Scrap)
            }
            Pocket::Goods(..) => ("Rounds", "All your guns use them.", Icon::Rounds),
            Pocket::Flares => (
                "Flares",
                "F throws one. Nothing comes near while it burns.",
                Icon::Flare,
            ),
            Pocket::Item(Item::Bar) => (
                "Bar",
                "Never leaves you. The right button always strikes with it.",
                Icon::SharpBar,
            ),
            Pocket::Item(Item::Gun(gun)) => about(gun.recipe()),
            Pocket::Part(part) => about(part.recipe()),
            Pocket::Worn(recipe) => about(recipe),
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
            (Loot::Rounds, self.me.rounds),
        ];
        let goods = goods.map(|(loot, stored)| {
            let carried = self.me.bag.iter().filter(|other| **other == loot).count();
            Pocket::Goods(loot, carried as u32, stored)
        });
        let worn = [
            Recipe::Edge,
            Recipe::Coat,
            Recipe::Tin,
            Recipe::Counter,
            Recipe::PitLamp,
        ]
        .into_iter()
        .filter(|recipe| self.has_made(*recipe))
        .map(Pocket::Worn);
        let parts = self.me.loose.iter().map(|part| Pocket::Part(*part));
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

    /// Learns before the first stop, from the rounds before this one.
    pub fn remembers(&self) -> bool {
        self.trips == 0 && self.me.level == 1
    }
}

#[derive(Resource, Default, Clone)]
pub struct Menu {
    pub kind: Option<MenuKind>,
    pub cursor: usize,
    /// Seconds it has been open.
    pub age: f32,
    /// The age at which somebody chose something they cannot take back and was asked once more.
    pub asked_at: Option<f32>,
}

/// A page that opens by itself takes no key before this, so nobody chooses what they have not seen.
pub const TIME_TO_LOOK: f32 = 0.45;

impl Menu {
    pub fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    pub fn stops_the_world(&self) -> bool {
        matches!(
            self.kind,
            Some(
                MenuKind::Pause
                    | MenuKind::Sound { in_round: true }
                    | MenuKind::Controls
                    | MenuKind::Learn
                    | MenuKind::Blueprints
                    | MenuKind::Try
                    | MenuKind::TryStop
                    | MenuKind::TryNewStop
                    | MenuKind::TryEvent
            )
        )
    }

    pub fn open(&mut self, kind: MenuKind) {
        *self = Self {
            kind: Some(kind),
            ..default()
        };
    }

    /// Left and right visit every choice. Up and down follow the rows
    /// on the printed page, including wrapped rows of small icons.
    fn walk(&mut self, step: i32, turn: i32, entries: &[Entry]) {
        let next = |from: usize, by: i32, count: usize| {
            (from as i32 + by).rem_euclid(count as i32) as usize
        };
        self.cursor = next(self.cursor, turn, entries.len());
        if step == 0 {
            return;
        }
        let mut rows = Vec::new();
        let mut start = 0;
        for group in entries.chunk_by(|a, b| a.group() == b.group()) {
            for line in group.chunks(group[0].group().columns()) {
                rows.push(start..start + line.len());
                start += line.len();
            }
        }
        let at = rows.partition_point(|row| row.end <= self.cursor);
        let column = self.cursor - rows[at].start;
        let target = &rows[next(at, step, rows.len())];
        self.cursor = (target.start + column).min(target.end - 1);
    }

    /// What can be chosen on the open page.
    pub fn rows(&self, run: &Run) -> Vec<MenuRow> {
        self.kind.map_or(Vec::new(), |kind| menu_rows(kind, run))
    }
}

/// What the mouse does on the open page.
#[derive(Resource, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Mouse {
    /// The row under it, if it has just moved or clicked.
    pub row: Option<usize>,
    pub clicked: bool,
    /// It is not over the page.
    pub beside: bool,
    /// It is on something that presses a key.
    pub on_a_key: bool,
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
            MenuKind::Lands => "BEGIN IN",
            MenuKind::Legacy => "LEGACY",
            MenuKind::Friend | MenuKind::Call | MenuKind::Together => "WITH FRIENDS",
            MenuKind::Crew { forget: false } => "SAVED CREW",
            MenuKind::Crew { forget: true } => "FORGET A FRIEND",
            MenuKind::Update => "UPDATE",
            MenuKind::Routes => "ROUTE",
            MenuKind::Learn => "YOU LEARN",
            MenuKind::Blueprints => "FACILITY DRAWINGS",
            MenuKind::Pack => "PACK",
            MenuKind::Build => "BUILD",
            MenuKind::Station(kind) => kind.make().title,
            MenuKind::Pause => "PAUSE",
            MenuKind::Sound { .. } => "SOUND",
            MenuKind::Trophies => "TROPHIES",
            MenuKind::Album(_) => "STAMP BOOK",
            MenuKind::Controls => "CONTROLS",
            MenuKind::Try => "TRY THINGS",
            MenuKind::TryStop | MenuKind::TryNewStop => "GO TO",
            MenuKind::TryEvent => "MAKE IT HAPPEN",
        }
    }

    pub fn note(self, run: &Run) -> String {
        match self {
            MenuKind::Routes => {
                // Pieces of coal, because they are what somebody can do about it.
                let (_, needs) = run.fire_for_a_ride();
                let coal = run.holds(Loot::Coal);
                match needs {
                    0 => "The fire lasts until there.".into(),
                    _ if coal < needs => format!("TOO SHORT: takes {needs} coal, you have {coal}."),
                    _ => format!("Takes {needs} more coal, you have {coal}."),
                }
            }
            MenuKind::Learn if run.remembers() => "You have been here before.".into(),
            MenuKind::Learn => format!("Level {}. Take one.", run.me.level),
            MenuKind::Blueprints => "Choose one. The crew shares it.".into(),
            MenuKind::Build | MenuKind::Station(_) => String::new(),
            MenuKind::Pack => match run.me.bag.len() {
                0 => "Your bag is empty.".into(),
                carried => format!("Bag: {carried} of {}", run.bag_size()),
            },
            _ => String::new(),
        }
    }

    /// Whether the note is something to worry about.
    pub fn is_urgent(self, run: &Run) -> bool {
        self == MenuKind::Routes && run.fire_for_a_ride().1 > run.holds(Loot::Coal)
    }

    pub fn headings(self) -> [&'static str; 3] {
        match self {
            MenuKind::Routes => ["coal", "wood", "scrap"],
            _ => [""; 3],
        }
    }

    /// The page of things to make, if it is one.
    pub fn page(self) -> Option<Page> {
        match self {
            MenuKind::Build => Some(Page::Build),
            MenuKind::Station(kind) => Some(Page::Station(kind)),
            _ => None,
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
        Entry::Found(kind) => row(
            kind.make().icon,
            kind.make().title.into(),
            kind.make().about,
        ),
        Entry::Wish(wish) => row(wish.icon(run), wish.name(run), wish.about()),
    }
}

/// Rounds that hands file out of one piece of scrap.
pub const RIVETS: u32 = 3;

/// Lays out what has been picked, or gives it into the hands if it can stand in the train. Says whether
/// the page is done.
fn pick_entry(
    run: &mut Run,
    player: &mut Player,
    at: Pos,
    entry: Entry,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
    gains: &mut MessageWriter<Gain>,
) -> bool {
    let what = match entry {
        Entry::Wish(Wish::Make(Recipe::Rivets)) => {
            let has_scrap = run.use_up(Loot::Scrap);
            cues.write(by(match has_scrap {
                true => Cue::HitsIron,
                false => Cue::MenuRefuse,
            }));
            if has_scrap {
                run.me.rounds += RIVETS;
                gains.write(Gain {
                    line: format!("+{RIVETS} rounds"),
                    at,
                });
            }
            return false;
        }
        Entry::Wish(Wish::Make(recipe)) => {
            let bench = recipe.bench();
            if run.job(bench).is_none_or(|job| job.recipe != recipe) {
                run.lay_out(recipe);
                cues.write(by(Cue::Chalk));
            }
            run.want(Wish::Make(recipe));
            return true;
        }
        Entry::Wish(Wish::Car) => return true,
        Entry::Found(kind) => What::Unpacked(kind),
        Entry::Wish(Wish::Build(kind)) => {
            run.want(Wish::Build(kind));
            match run.drawn(kind) {
                Some(id) => What::Lifted(id),
                None => What::Plan(kind),
            }
        }
    };
    if player.aboard {
        take_up(run, player, what, false, say, cues);
    } else {
        say.write(Say::new("You can put it up in the train."));
    }
    true
}

/// Takes something into the hands to put it somewhere.
fn take_up(
    run: &mut Run,
    player: &mut Player,
    what: What,
    is_fake: bool,
    say: &mut MessageWriter<Say>,
    cues: &mut MessageWriter<By>,
) {
    if player.is_threatened {
        say.write(Say::new("Not while something is in here."));
        return;
    }
    if let What::Lifted(id) = what
        && (is_fake || run.copy_of(id) == Some(Disguise::Swap))
    {
        run.flush_out();
        cues.write(by(Cue::CopyRises));
        say.write(Say::new("It holds on to your hands."));
        return;
    }
    player.placing = match what {
        What::Lifted(id) => Placing::lift(run, id),
        _ => Some(Placing::new(what)),
    };
    if player.placing.is_none() {
        say.write(Say::new("Someone else is moving it."));
        cues.write(by(Cue::MenuRefuse));
        return;
    }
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
                let land = fork.stop.land().name();
                let leads = match fork.stop {
                    Stop::Station => "The end".into(),
                    _ if fork.pencil => format!("{land} boss"),
                    stop if run.leaves_the_land(stop) => format!("On to: {land}"),
                    _ => format!("Still {land}"),
                };
                let label = format!("{}  {cold}°  {leads}", fork.stop.name());
                let detail = if fork.pencil {
                    let clue = fork
                        .stop
                        .branch_clue()
                        .unwrap_or("The route is marked by hand.");
                    // Its land has shown the crew its rule already, and there is room for two lines.
                    format!("{} {clue} Boss: 3 scrap, 2 embers each.", fork.stop.about())
                } else {
                    let fears = run.guardian_fears().filter(|_| fork.stop == Stop::Station);
                    match (fork.stop.rule(), fears) {
                        (Some(rule), _) => format!("{} {}", fork.hint(), rule.objective()),
                        (_, Some(fears)) => format!("{} {fears}", fork.hint()),
                        _ => fork.hint().to_owned(),
                    }
                };
                plain(label, detail)
            })
            .collect(),
        MenuKind::Learn => run
            .me
            .cards
            .iter()
            .map(|card| {
                let (name, about, icon) = card.facts();
                MenuRow {
                    kind: card.kind(),
                    icon: Some(icon),
                    ..plain(name, about)
                }
            })
            .collect(),
        MenuKind::Blueprints => run
            .blueprint_offer
            .into_iter()
            .flatten()
            .map(|recipe| MenuRow {
                label: recipe.name().to_uppercase(),
                kind: "blueprint",
                detail: recipe.about().into(),
                icon: Some(recipe.icon()),
            })
            .collect(),
        MenuKind::Pack => run
            .pockets()
            .into_iter()
            .map(|pocket| {
                let (name, about, icon) = pocket.facts();
                MenuRow {
                    icon: Some(icon),
                    ..plain(name, about)
                }
            })
            .collect(),
        MenuKind::Build | MenuKind::Station(_) => kind
            .page()
            .map_or(Vec::new(), |page| run.entries(page))
            .into_iter()
            .map(|entry| entry_row(entry, run))
            .collect(),
        // The others have choices.
        _ => Vec::new(),
    }
}

/// Offers something to learn on the ride, once everybody is aboard and nothing is after them. A stop
/// belongs to what one does there.
pub fn offer_lessons(
    time: Res<Time>,
    mut run: ResMut<Run>,
    mut menu: ResMut<Menu>,
    players: Query<&Player, Allow<Away>>,
    strangers: Query<&Stranger>,
    banner: Res<Banner>,
    opening: Res<Opening>,
    mut calm_for: Local<f32>,
) {
    let everybody_is_free = || {
        players.iter().all(|player| {
            player.aboard
                && player.leap.is_none()
                && player.placing.is_none()
                && !run.is_gone(player.who)
        })
    };
    if run.blueprint_offer.is_some()
        && menu.kind.is_none()
        && !strangers.iter().any(|other| other.is_hunting())
        && everybody_is_free()
    {
        menu.open(MenuKind::Blueprints);
        return;
    }
    let is_calm = !strangers.iter().any(|other| other.is_hunting())
        && matches!(run.journey, Journey::Leg { .. })
        && run.rival.phase.is_none()
        // For all at the same moment, so that the world only stops once.
        && players
            .iter()
            .all(|player| {
                let is_free = player.leap.is_none() && player.placing.is_none();
                player.aboard && is_free && !run.is_gone(player.who)
            })
        && !opening.is_on()
        // The first coal and all that wakes with it come before any page.
        && (run.trips > 0 || run.fire.turns_wheels())
        // What has just been finished has its moment first.
        && banner.is_empty()
        // And so has the card that was taken, before the next three.
        && menu.kind != Some(MenuKind::Learn);
    *calm_for = if is_calm {
        *calm_for + time.delta_secs()
    } else {
        0.0
    };
    let is_due = run.me.lessons > 0 && run.ending.is_none() && *calm_for > 0.9;
    if !is_due || menu.is_open() {
        return;
    }
    if run.me.cards.is_empty() {
        run.deal_cards();
    }
    if run.me.cards.is_empty() {
        run.me.lessons = 0;
        return;
    }
    menu.open(MenuKind::Learn);
}

pub fn use_menu(
    mut controls: ResMut<Controls>,
    mut menu: ResMut<Menu>,
    mut run: ResMut<Run>,
    party: Res<Party>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
    mut gains: MessageWriter<Gain>,
    player: Single<(&mut Player, &Pos, &Target)>,
    items: Query<&Standing>,
) {
    let (mut player, at, target) = player.into_inner();
    // The last page has to come, or the round is not remembered.
    if run.ending.is_some() {
        menu.kind = None;
        return;
    }
    let wants_pack = controls.of(Button::Pack).just;
    let wants_craft = controls.of(Button::Craft).just;
    let Some(kind) = menu.kind else {
        let can_lift = wants_craft && player.placing.is_none() && player.leap.is_none();
        if let Some(id) = target.movable(&run).filter(|_| can_lift) {
            let item = target.entity.and_then(|entity| items.get(entity).ok());
            let is_fake = item.is_some_and(|item| item.fake);
            let what = What::Lifted(id);
            take_up(&mut run, &mut player, what, is_fake, &mut say, &mut cues);
            return;
        }
        let opens = match (controls.pause, wants_craft, wants_pack) {
            _ if player.placing.is_some() || player.leap.is_some() => None,
            (true, ..) => Some(MenuKind::Pause),
            (_, true, _) => Some(MenuKind::Build),
            (.., true) => Some(MenuKind::Pack),
            _ => None,
        };
        if let Some(kind) = opens {
            menu.open(kind);
            if let Some(page) = kind.page() {
                menu.cursor = run.first_entry(page);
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
    let may_close = kind != MenuKind::Learn && kind != MenuKind::Blueprints;
    let is_pack = kind == MenuKind::Pack;
    let page = kind.page();
    let is_craft = page.is_some();
    let closes = controls.pause
        || mouse.clicked && mouse.beside
        || is_pack && wants_pack
        || is_craft && wants_craft;
    let is_torn_away = player.dazed > 0.0;
    let other = match (wants_pack, wants_craft) {
        (true, _) if is_craft => Some(MenuKind::Pack),
        (_, true) if is_pack => Some(MenuKind::Build),
        _ => None,
    };
    if let Some(page) = page.filter(|_| closes || other.is_some()) {
        run.see_wishes(page);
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
    // Nobody takes something that they have not seen yet.
    if std::mem::take(&mut run.me.has_new_card) && kind == MenuKind::Learn {
        menu.open(kind);
    }
    let rows = menu.rows(&run);
    let is_too_late = kind == MenuKind::Routes && run.is_too_late_to_choose();
    if is_too_late {
        menu.kind = None;
        return;
    }
    if rows.is_empty() {
        // Somebody who has put up everything still gets to see that.
        if !is_craft {
            menu.kind = None;
        }
        return;
    }
    menu.cursor = menu.cursor.min(rows.len() - 1);
    let before = menu.cursor;
    // The cards lie side by side.
    let step = match kind {
        MenuKind::Learn if controls.step == 0 => controls.turn,
        _ => controls.step,
    };
    if let Some(page) = page.filter(|_| controls.step != 0 || controls.turn != 0) {
        menu.walk(controls.step, controls.turn, &run.entries(page));
        cues.write(by(Cue::MenuMove));
    } else if step != 0 {
        menu.cursor = (menu.cursor as i32 + step).rem_euclid(rows.len() as i32) as usize;
        cues.write(by(Cue::MenuMove));
    }
    let is_a_row = |row: &usize| *row < rows.len();
    let by_digit = digit
        .filter(|_| !is_pack && !is_craft)
        // Facility drawings are an automatically opened page. Give the player one readable beat
        // before a digit can commit the crew to a blueprint.
        .filter(|_| kind != MenuKind::Blueprints || menu.age >= TIME_TO_LOOK)
        .filter(is_a_row);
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
    if menu.cursor != before {
        menu.asked_at = None;
    }
    // Facility drawings are an automatically opened page. Mouse clicks and Enter need the same
    // readable beat as digit shortcuts, otherwise a click that lands as the page appears commits
    // the choice before either drawing can be understood.
    if kind == MenuKind::Blueprints && menu.age < TIME_TO_LOOK {
        return;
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
    // The key that has opened a page takes nothing from it with a second press.
    let is_hasty = controls.of(Button::Use).just || kind == MenuKind::Learn;
    if is_hasty && menu.age < TIME_TO_LOOK {
        return;
    }
    // Neither uses nor puts down anything behind the page.
    controls.spend(Button::Use);
    controls.spend(Button::Fire);
    cues.write(by(Cue::MenuConfirm));
    let row = menu.cursor;
    if is_pack {
        if let Some(pocket) = run.pockets().get(row).copied() {
            use_pocket(&mut run, pocket, &mut say);
        }
        return;
    }
    if let Some(page) = page {
        let entry = run.entries(page).get(row).copied();
        run.see_wishes(page);
        let is_done = entry.is_some_and(|entry| {
            let (run, player) = (&mut run, &mut player);
            pick_entry(run, player, *at, entry, &mut say, &mut cues, &mut gains)
        });
        if is_done {
            menu.kind = None;
        }
        return;
    }
    let fork = run.forks.get(row).filter(|_| kind == MenuKind::Routes);
    if fork.is_some_and(|fork| fork.stop == Stop::Station) {
        match menu.asked_at {
            None => {
                menu.asked_at = Some(menu.age);
                return;
            }
            // The second half of a double click is no answer.
            Some(asked_at) if menu.age - asked_at < DOUBLE_CLICK => return,
            Some(_) => {}
        }
    }
    menu.kind = None;
    match kind {
        MenuKind::Pack | MenuKind::Build | MenuKind::Station(_) => {}
        MenuKind::Routes => {
            let Some(fork) = run.forks.get(row).copied() else {
                return;
            };
            // Someone else may have gone out, started the cart or set off in the meantime.
            if run.waits_for_mate() || run.waits_for_cart() || !run.is_docked() {
                return;
            }
            run.depart(fork.stop);
            run.forks = vec![fork];
            say.write(Say::new(format!("Next stop: {}.", fork.stop.name())));
        }
        MenuKind::Learn => {
            let Some(card) = run.me.cards.get(row).copied() else {
                return;
            };
            run.learn(card);
            // A remote selection is spatially relayed by `from_afar`; the local opening cue already played.
            if party.me != run.turn() {
                cues.write(by(Cue::LevelUp));
            }
        }
        MenuKind::Blueprints => {
            let Some([first, second]) = run.blueprint_offer else {
                return;
            };
            let Some(recipe) = [first, second].get(row).copied() else {
                return;
            };
            run.know(recipe);
            run.blueprint_offer = None;
            say.write(Say::new(format!(
                "The crew chose the {} drawing.",
                recipe.name()
            )));
            cues.write(by(Cue::Found));
        }
        _ => {}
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
