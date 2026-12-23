//! Who plays together, and how two computers stay in the same world. Both run the whole game and tell
//! each other nothing but the keys. A step happens when both know what the other one does in it.

use std::{
    collections::VecDeque,
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

use bevy::{clipboard::Clipboard, prelude::*};

use crate::{
    controls::{Hands, Input},
    iso::Pos,
    link::{LONGEST_DELAY, Link, News, Note},
    player::Player,
    run::{NAMES, Run, Screen},
    steps::{Clock, PER_SECOND},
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
    /// They have just met, and the world begins anew for both.
    has_met: bool,
}

#[derive(Default)]
enum Contact {
    #[default]
    Alone,
    /// Waits for somebody, or for an answer.
    Calling(Link),
    Together(Friend),
}

struct Friend {
    link: Link,
    /// What each player does in the next steps.
    coming: [VecDeque<Input>; 2],
    /// How many of our keys they had in store when they last wrote.
    in_store_there: usize,
    steps: u32,
    /// What the world added up to, here and there, until the other half of the pair is known.
    sums: [VecDeque<(u32, u64)>; 2],
    waited: Duration,
}

impl Party {
    pub fn players(&self) -> usize {
        match self.contact {
            Contact::Together(_) => 2,
            _ => 1,
        }
    }

    pub fn is_alone(&self) -> bool {
        matches!(self.contact, Contact::Alone)
    }

    #[cfg(test)]
    pub fn is_together(&self) -> bool {
        matches!(self.contact, Contact::Together(_))
    }

    pub fn title_line(&self) -> String {
        match &self.contact {
            Contact::Together(_) if self.me == 0 => {
                format!("{} is here. E begins for both of you.", NAMES[1])
            }
            Contact::Together(_) => {
                format!("You are with {}. E begins for both of you.", NAMES[0])
            }
            _ => self.news.clone(),
        }
    }

    pub fn is_calling(&self) -> bool {
        matches!(self.contact, Contact::Calling(_))
    }

    pub fn host(&mut self, seed: u64) {
        self.me = 0;
        self.contact = Contact::Calling(Link::host(seed));
        self.news = "Getting a code for the other one...".into();
    }

    pub fn join(&mut self, code: &str) {
        self.me = 1;
        self.contact = Contact::Calling(Link::join(code.into()));
        self.news = "Calling...".into();
    }

    /// Waits at the end of a link that somebody else has made.
    #[cfg(test)]
    pub fn call(&mut self, me: usize, link: Link) {
        self.me = me;
        self.contact = Contact::Calling(link);
    }

    #[cfg(test)]
    pub fn steps(&self) -> u32 {
        match &self.contact {
            Contact::Together(friend) => friend.steps,
            _ => 0,
        }
    }

    pub fn leave(&mut self, news: impl Into<String>) {
        *self = Self {
            news: news.into(),
            ..default()
        };
    }

    /// The name of the other one if the game stands still because nothing comes from them.
    pub fn waits_for(&self) -> Option<&'static str> {
        match &self.contact {
            Contact::Together(friend) if friend.waited > PATIENCE => Some(NAMES[1 - self.me]),
            _ => None,
        }
    }

    fn begin(&mut self, link: Link, delay: u32) {
        // Nobody can have pressed anything for the first steps yet.
        let nothing = VecDeque::from(vec![Input::default(); delay as usize]);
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

    /// What both do in the next step, or nothing if that is not known yet. Takes the keys of the
    /// player here only if the step happens.
    pub fn next(&mut self, here: impl FnOnce() -> Input) -> Option<[Input; 2]> {
        let Contact::Together(friend) = &mut self.contact else {
            return Some([here(), Input::default()]);
        };
        let (me, other) = (self.me, 1 - self.me);
        let theirs = friend.coming[other].pop_front()?;
        let input = here();
        friend.coming[me].push_back(input);
        friend.link.send(Note::Keys {
            input,
            in_store: friend.coming[other].len() as u32,
        });
        friend.steps += 1;
        let mut both = [theirs; 2];
        both[me] = friend.coming[me].pop_front().unwrap_or_default();
        Some(both)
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
    let run = world.resource::<Run>();
    let mut sum = hash(format!("{run:?} {}", run.rng.get_seed()));
    let mut players = world.query::<(&Player, &Pos)>();
    let mut strangers = world.query::<(&Stranger, &Pos)>();
    for (player, pos) in players.iter(world) {
        // The sledge has another number on another computer.
        let pulls = player.rope.is_some();
        let player = Player {
            rope: None,
            ..player.clone()
        };
        sum = sum.wrapping_add(hash(format!("{player:?} {pulls} {pos:?}")));
    }
    for (stranger, pos) in strangers.iter(world) {
        sum = sum.wrapping_add(hash(format!("{stranger:?} {pos:?}")));
    }
    sum
}

/// H asks for a code, J calls the one in the clipboard, and ESC hangs up.
pub fn use_telephone(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    time: Res<Time<Real>>,
    mut clipboard: ResMut<Clipboard>,
    mut party: ResMut<Party>,
    mut next: ResMut<NextState<Screen>>,
) {
    let is_title = *screen.get() == Screen::Title;
    let is_alone = party.is_alone();
    let calls = keys.any_just_pressed([KeyCode::KeyH, KeyCode::KeyJ]);
    // tailcat has no straight way from a browser to another computer.
    if cfg!(target_arch = "wasm32") && calls {
        party.news = "Two can play in the desktop version, not in a browser.".into();
        return;
    }
    if keys.just_pressed(KeyCode::Escape) && !is_alone && (is_title || party.waits_for().is_some())
    {
        party.leave("");
        next.set(Screen::Title);
    } else if is_title && is_alone && keys.just_pressed(KeyCode::KeyH) {
        party.host(time.elapsed().as_nanos() as u64);
    } else if is_title && is_alone && keys.just_pressed(KeyCode::KeyJ) {
        let copied = clipboard.fetch_text().poll_result();
        match copied.and_then(Result::ok).as_deref().map(find_code) {
            Some(Some(code)) => party.join(code),
            _ => party.news = "Copy the code of the other one first, then press J.".into(),
        }
    }
}

/// People copy a bit more than the code now and then.
fn find_code(text: &str) -> Option<&str> {
    text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-' && letter != '_')
        .find(|word| word.starts_with("tc") && word.len() > 40)
}

/// Hears what comes from the other side. Runs once a frame, before the steps.
pub fn keep_in_touch(world: &mut World) {
    world.resource_scope(|world, mut party: Mut<Party>| party.hear(world));
    if std::mem::take(&mut world.resource_mut::<Party>().has_met) {
        world.run_schedule(OnEnter(Screen::Title));
    }
}

impl Party {
    fn hear(&mut self, world: &mut World) {
        loop {
            let link = match &mut self.contact {
                Contact::Alone => return,
                Contact::Calling(link) => link,
                Contact::Together(friend) => &mut friend.link,
            };
            let Some(news) = link.hear() else { break };
            match news {
                News::Code(code) => {
                    let copied = world.resource_mut::<Clipboard>().set_text(code).is_ok();
                    self.news = if copied {
                        "The code is copied. Send it to the other one and wait here."
                    } else {
                        "The code could not be copied. ESC and try again."
                    }
                    .into();
                }
                News::Note(note) => self.read(note, world),
                News::Gone(why) => {
                    let was_together = matches!(self.contact, Contact::Together(_));
                    let name = NAMES[1 - self.me];
                    self.leave(match why {
                        Some(why) => format!("{why}."),
                        None if was_together => format!("{name} has left."),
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

    fn read(&mut self, note: Note, world: &mut World) {
        if let Note::Start { seed, delay } = note
            && self.is_calling()
            && let Contact::Calling(link) = std::mem::take(&mut self.contact)
        {
            self.begin(link, delay.min(LONGEST_DELAY));
            // Whatever either of them has done before, from here on both have the same world.
            world.resource_mut::<Run>().rng.seed(seed);
            world.insert_resource(Hands::default());
            world.insert_resource(Clock::default());
            self.has_met = true;
            return;
        }
        let Contact::Together(friend) = &mut self.contact else {
            return;
        };
        match note {
            Note::Keys { input, in_store } => {
                friend.coming[1 - self.me].push_back(input);
                friend.in_store_there = in_store as usize;
            }
            Note::Sum { step, sum } => friend.sums[1].push_back((step, sum)),
            _ => {}
        }
        if friend.coming[1 - self.me].len().max(friend.sums[1].len()) > MOST_IN_STORE {
            self.leave("The other game sends too much. Connect again.");
            world.resource_mut::<NextState<Screen>>().set(Screen::Title);
            return;
        }
        while let [Some(here), Some(there)] = [friend.sums[0].front(), friend.sums[1].front()] {
            if here != there {
                error!("The worlds are different after step {}", here.0);
                self.leave("Your two trains are no longer the same. Connect again.");
                world.resource_mut::<NextState<Screen>>().set(Screen::Title);
                return;
            }
            friend.sums.iter_mut().for_each(|sums| {
                sums.pop_front();
            });
        }
    }
}
