//! Who plays together, and how two computers stay in the same world. Both run the whole game and tell
//! each other nothing but what the players do. A step happens when both know what the other one does in it.

use std::{
    collections::VecDeque,
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

use bevy::{clipboard::Clipboard, prelude::*};

use crate::{
    choices::Choice,
    controls::Deeds,
    iso::Pos,
    legacy::Legacy,
    link::{LONGEST_DELAY, Link, News, Note},
    menu::{Menu, MenuKind},
    player::Player,
    run::{Run, SEATS, Screen},
    steps::PER_SECOND,
    strangers::Stranger,
};

/// Steps from one comparison of the two worlds to the next.
const COMPARE_EVERY: u32 = PER_SECOND;
/// The two are never further apart than the delay, so whoever sends this much more is not our game.
const MOST_IN_STORE: usize = 8 * LONGEST_DELAY as usize;
/// Waiting longer than this is worth a word.
const PATIENCE: Duration = Duration::from_millis(700);

#[derive(Resource, Default)]
pub struct Party {
    /// The player at this computer.
    pub me: usize,
    contact: Contact,
    /// How the last call went.
    news: String,
    /// What the player here has chosen on the page about it.
    pub wants: Option<Choice>,
    /// They have just met, and the world begins anew for both, with this seed.
    has_met: Option<u64>,
    /// What this computer remembers of the rounds before they met.
    alone: Option<(Legacy, bool)>,
}

#[derive(Default)]
enum Contact {
    #[default]
    Alone,
    /// Waits for somebody, or for an answer, to play as the first or the second one.
    Calling(Link, usize),
    Together(Friend),
    #[cfg(test)]
    AtTheTable(Table),
}

/// Stands for the connection between more than two, as long as there is none: the keys of everybody
/// lie on one table, and there is a row for each computer from which it takes them.
#[cfg(test)]
#[derive(Clone)]
pub struct Table {
    players: usize,
    rows: std::sync::Arc<std::sync::Mutex<Vec<[VecDeque<Deeds>; SEATS]>>>,
    steps: u32,
}

#[cfg(test)]
impl Table {
    pub fn set_for(players: usize, delay: usize) -> Self {
        let nothing = VecDeque::from(vec![Deeds::default(); delay]);
        let row = std::array::from_fn(|_| nothing.clone());
        Self {
            players,
            rows: std::sync::Arc::new(std::sync::Mutex::new(vec![row; players])),
            steps: 0,
        }
    }

    /// The others press nothing for ever.
    pub fn with_nobody_else(self) -> Self {
        for row in self.rows.lock().unwrap().iter_mut() {
            for keys in &mut row[1..] {
                keys.resize(10_000, Deeds::default());
            }
        }
        self
    }

    fn next(&mut self, me: usize, here: impl FnOnce() -> Deeds) -> Option<[Deeds; SEATS]> {
        let mut rows = self.rows.lock().unwrap();
        if rows[me][..self.players].iter().any(VecDeque::is_empty) {
            return None;
        }
        let deeds = here();
        rows.iter_mut().for_each(|row| row[me].push_back(deeds));
        self.steps += 1;
        Some(std::array::from_fn(|who| match who < self.players {
            true => rows[me][who].pop_front().unwrap_or_default(),
            false => Deeds::default(),
        }))
    }
}

struct Friend {
    link: Link,
    /// What each player does in the next steps.
    coming: [VecDeque<Deeds>; 2],
    /// How many of our keys they had in store when they last wrote.
    in_store_there: usize,
    steps: u32,
    /// What the world added up to, here and there, until the other half of the pair is known.
    sums: [VecDeque<(u32, u64)>; 2],
    waited: Duration,
}

impl Party {
    pub fn is_alone(&self) -> bool {
        matches!(self.contact, Contact::Alone)
    }

    pub fn is_together(&self) -> bool {
        match self.contact {
            Contact::Together(_) => true,
            #[cfg(test)]
            Contact::AtTheTable(_) => true,
            _ => false,
        }
    }

    /// What the title says about it.
    pub fn news(&self) -> &str {
        match &self.contact {
            Contact::Together(_) => "Your friend is here.",
            _ => &self.news,
        }
    }

    pub fn forget_news(&mut self) {
        self.news.clear();
    }

    pub fn host(&mut self, seed: u64) {
        self.contact = Contact::Calling(Link::host(seed), 0);
        self.news = "Making a code ...".into();
    }

    pub fn join(&mut self, code: &str) {
        self.contact = Contact::Calling(Link::join(code.into()), 1);
        self.news = "Looking for your friend ...".into();
    }

    /// Waits at the end of a link that somebody else has made.
    #[cfg(test)]
    pub fn call(&mut self, me: usize, link: Link) {
        self.contact = Contact::Calling(link, me);
    }

    /// Everybody meets without a line between them.
    #[cfg(test)]
    pub fn sit_at(&mut self, table: Table, me: usize, seed: u64) {
        self.me = me;
        self.contact = Contact::AtTheTable(table);
        self.has_met = Some(seed);
    }

    #[cfg(test)]
    pub fn steps(&self) -> u32 {
        match &self.contact {
            Contact::Together(friend) => friend.steps,
            Contact::AtTheTable(table) => table.steps,
            _ => 0,
        }
    }

    pub fn leave(&mut self, news: impl Into<String>) {
        *self = Self {
            news: news.into(),
            alone: self.alone,
            ..default()
        };
    }

    /// Whether the game stands still because nothing comes from the other one.
    pub fn is_waiting(&self) -> bool {
        matches!(&self.contact, Contact::Together(friend) if friend.waited > PATIENCE)
    }

    fn begin(&mut self, link: Link, delay: u32) {
        // Nobody can have pressed anything for the first steps yet.
        let nothing = VecDeque::from(vec![Deeds::default(); delay as usize]);
        self.contact = Contact::Together(Friend {
            link,
            coming: [nothing.clone(), nothing],
            in_store_there: delay as usize,
            steps: 0,
            sums: default(),
            waited: Duration::ZERO,
        });
        self.news.clear();
    }

    /// Which seats are taken in the next round.
    pub fn seats(&self) -> [bool; SEATS] {
        let players = match &self.contact {
            Contact::Together(_) => 2,
            #[cfg(test)]
            Contact::AtTheTable(table) => table.players,
            _ => 1,
        };
        std::array::from_fn(|who| who < players)
    }

    /// What everybody does in the next step, by their seats, or nothing if that is not known yet. Takes
    /// the keys of the player here only if the step happens.
    pub fn next(&mut self, here: impl FnOnce() -> Deeds) -> Option<[Deeds; SEATS]> {
        let mut all = [Deeds::default(); SEATS];
        let friend = match &mut self.contact {
            Contact::Together(friend) => friend,
            #[cfg(test)]
            Contact::AtTheTable(table) => return table.next(self.me, here),
            _ => {
                all[0] = here();
                return Some(all);
            }
        };
        let (me, other) = (self.me, 1 - self.me);
        let theirs = friend.coming[other].pop_front()?;
        let deeds = here();
        friend.coming[me].push_back(deeds);
        friend.link.send(Note::Keys {
            deeds,
            in_store: friend.coming[other].len() as u32,
        });
        friend.steps += 1;
        all[other] = theirs;
        all[me] = friend.coming[me].pop_front().unwrap_or_default();
        Some(all)
    }

    /// Whoever is ahead of the other one goes a little slower. Otherwise they would run into the end
    /// of the other one's keys again and again.
    pub fn pace(&self) -> f64 {
        match &self.contact {
            Contact::Together(friend)
                if friend.coming[1 - self.me].len() + 1 < friend.in_store_there =>
            {
                0.95
            }
            _ => 1.0,
        }
    }

    /// Adds up the world now and then, and tells the other side.
    pub fn compare(&mut self, world: &mut World) {
        let Contact::Together(friend) = &mut self.contact else {
            return;
        };
        if friend.steps.is_multiple_of(COMPARE_EVERY) {
            let (step, sum) = (friend.steps, add_up(world));
            friend.link.send(Note::Sum { step, sum });
            friend.sums[0].push_back((step, sum));
        }
    }
}

/// The run, the people in it and the strangers as one number, whatever order they are in. Sooner or
/// later every difference gets there, and the dice are the first to show it.
pub fn add_up(world: &mut World) -> u64 {
    let hash = |thing: String| {
        let mut hasher = DefaultHasher::new();
        thing.hash(&mut hasher);
        hasher.finish()
    };
    let mut run = world.resource_mut::<Run>();
    let turn = run.turn();
    run.turn_to(0);
    let mut sum = hash(format!("{:?} {}", *run, run.rng.get_seed()));
    run.turn_to(turn);
    let mut players = world.query::<(&Player, &Pos)>();
    let mut strangers = world.query::<(&Stranger, &Pos)>();
    for (player, pos) in players.iter(world) {
        sum = sum.wrapping_add(hash(format!("{player:?} {pos:?}")));
    }
    for (stranger, pos) in strangers.iter(world) {
        let health = stranger.health();
        sum = sum.wrapping_add(hash(format!("{:?} {health} {pos:?}", stranger.breed)));
    }
    sum
}

/// Does what has been chosen on the page about the friend. ESC leaves a friend who does not answer.
pub fn use_telephone(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut clipboard: ResMut<Clipboard>,
    mut party: ResMut<Party>,
    mut menu: ResMut<Menu>,
    mut next: ResMut<NextState<Screen>>,
) {
    let gives_up = party.is_waiting() && keys.just_pressed(KeyCode::Escape);
    match party.wants.take() {
        _ if gives_up => party.leave(""),
        Some(Choice::HangUp) => party.leave(""),
        Some(Choice::Invite) if party.is_alone() => {
            party.host(time.elapsed().as_nanos() as u64);
            menu.open(MenuKind::Call);
            return;
        }
        Some(Choice::Join) if party.is_alone() => {
            let copied = clipboard.fetch_text().poll_result();
            match copied.and_then(Result::ok).as_deref().map(find_code) {
                Some(Some(code)) => {
                    party.join(code);
                    menu.open(MenuKind::Call);
                }
                _ => party.news = "Copy the code of your friend first.".into(),
            }
            return;
        }
        _ => return,
    }
    next.set(Screen::Title);
}

/// People copy a bit more than the code now and then.
fn find_code(text: &str) -> Option<&str> {
    text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-' && letter != '_')
        .find(|word| word.starts_with("tc") && word.len() > 40)
}

/// Hears what comes from the other side. Runs once a frame, before the steps.
pub fn keep_in_touch(world: &mut World) {
    world.resource_scope(|world, mut party: Mut<Party>| party.hear(world));
    let mut party = world.resource_mut::<Party>();
    let is_together = party.is_together();
    if let Some(seed) = party.has_met.take() {
        // Whatever either of them has done before, from here on both have the same world.
        let alone = crate::begin_anew(world, seed);
        let mut party = world.resource_mut::<Party>();
        party.alone.get_or_insert(alone);
    } else if !is_together && let Some(alone) = party.alone.take() {
        crate::go_on_alone(world, alone);
    }
}

impl Party {
    fn hear(&mut self, world: &mut World) {
        loop {
            let link = match &mut self.contact {
                Contact::Alone => return,
                #[cfg(test)]
                Contact::AtTheTable(_) => return,
                Contact::Calling(link, _) => link,
                Contact::Together(friend) => &mut friend.link,
            };
            let Some(news) = link.hear() else { break };
            match news {
                News::Code(code) => {
                    let copied = world.resource_mut::<Clipboard>().set_text(code).is_ok();
                    self.news = if copied {
                        "The code is copied. Send it to your friend and wait."
                    } else {
                        "The code could not be copied."
                    }
                    .into();
                }
                News::Note(note) => self.read(note, world),
                News::Gone(why) => {
                    let was_together = matches!(self.contact, Contact::Together(_));
                    self.leave(match why {
                        Some(why) => format!("{why}."),
                        None if was_together => "Your friend has left.".into(),
                        None => String::new(),
                    });
                    world.resource_mut::<NextState<Screen>>().set(Screen::Title);
                }
            }
        }
        let passed = world.resource::<Time<Real>>().delta();
        if let Contact::Together(friend) = &mut self.contact {
            let is_waiting = friend.coming[1 - self.me].is_empty();
            friend.waited = if is_waiting {
                friend.waited + passed
            } else {
                Duration::ZERO
            };
        }
    }

    fn break_off(&mut self, why: &str, world: &mut World) {
        self.leave(why);
        world.resource_mut::<NextState<Screen>>().set(Screen::Title);
    }

    fn read(&mut self, note: Note, world: &mut World) {
        const BROKEN: &str = "The connection is broken. Call again.";
        if let Note::Start { seed, delay } = note
            && matches!(self.contact, Contact::Calling(..))
            && let Contact::Calling(link, me) = std::mem::take(&mut self.contact)
        {
            self.me = me;
            self.begin(link, delay.min(LONGEST_DELAY));
            self.has_met = Some(seed);
            return;
        }
        let Contact::Together(friend) = &mut self.contact else {
            return self.break_off(BROKEN, world);
        };
        match note {
            Note::Keys { deeds, in_store } => {
                friend.coming[1 - self.me].push_back(deeds);
                friend.in_store_there = in_store as usize;
            }
            Note::Sum { step, sum } => friend.sums[1].push_back((step, sum)),
            // Whoever says anything else now is not our game.
            _ => return self.break_off(BROKEN, world),
        }
        if friend.coming[1 - self.me].len().max(friend.sums[1].len()) > MOST_IN_STORE {
            return self.break_off(BROKEN, world);
        }
        while let [Some(here), Some(there)] = [friend.sums[0].front(), friend.sums[1].front()] {
            if here != there {
                error!("The worlds are different after step {}", here.0);
                return self
                    .break_off("Your two trains are no longer the same. Call again.", world);
            }
            friend.sums.iter_mut().for_each(|sums| {
                sums.pop_front();
            });
        }
    }
}
