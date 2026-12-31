//! Who plays together, and how all computers stay in the same world. Each runs the whole game, and they
//! tell each other nothing but what the players do. A step happens when all know what everybody does in
//! it. Guests only talk to the host, who passes everything on. The order in which that comes is the same
//! for everybody, so whoever joins or leaves does it in the same step everywhere.

mod crew;

use std::{
    collections::VecDeque,
    hash::{DefaultHasher, Hash, Hasher},
    time::Duration,
};

use bevy::{clipboard::Clipboard, prelude::*};

use crate::{
    choices::Choice,
    controls::Deeds,
    effects::Say,
    iso::Pos,
    legacy::{Legacy, Progress},
    link::{LONGEST_DELAY, Link, News, Note, Start, TO_THE_HOST, Why},
    menu::{Menu, MenuKind},
    player::Player,
    run::{Run, SEATS, Screen},
    steps::PER_SECOND,
    strangers::Stranger,
    trophies::Outfit,
    wardrobe::{Skin, Wardrobe},
};

/// Steps from one comparison of the worlds to the next.
const COMPARE_EVERY: u32 = PER_SECOND;
/// Nobody is further away than the delay, so whoever sends this much more is not our game.
const MOST_IN_STORE: usize = 8 * LONGEST_DELAY as usize;
/// Waiting longer than this is worth a word.
const PATIENCE: Duration = Duration::from_millis(700);
/// A line that has kept the others waiting for so long altogether gets more time for its keys. Of one
/// wait only the beginning counts, so a single hiccup changes nothing.
const TOO_LATE: Duration = Duration::from_millis(300);
const COUNTS_OF_A_WAIT: Duration = Duration::from_millis(100);
/// How many steps more it gets each time.
const LATER: u32 = 2;
/// The keys count a step sooner again if at least so many were in store everywhere for so many steps.
const TO_SPARE: usize = 3;
const SPARE_FOR: u32 = 20 * PER_SECOND;
/// After this the host can go on without them, and calls nobody in who has been silent for so long.
const HICCUP: Duration = Duration::from_secs(3);
/// After this the host goes on without them anyway. Long enough for a gap in the host's own wifi, in which
/// all of them are silent.
const LONGEST_WAIT: Duration = Duration::from_secs(30);
/// How often the host asks who is still at the door.
const ASKS_EVERY: Duration = Duration::from_secs(1);
const BROKEN: &str = "Connection lost. Call again.";

#[derive(Resource, Default)]
pub struct Party {
    pub crew: crew::Crew,
    /// The seat of the player at this computer. The host has the first one.
    pub me: usize,
    contact: Contact,
    /// What all of them count together, from the moment in which they have met.
    session: Option<Session>,
    /// Which of the sessions of this evening that is.
    number: u8,
    /// Has come up in the keys of the host, and everybody begins anew on the next title page.
    start: Option<Start>,
    /// Some are already in the next session, and this is what they have said in it.
    early: VecDeque<(usize, Note)>,
    /// Whoever has this can join, as long as the host is here. A guest can come back with it.
    code: Option<String>,
    /// How the last call went.
    news: String,
    /// Who left last, and why.
    gone: Option<(Skin, Why)>,
    /// What the player here has chosen on the page about it.
    pub wants: Option<Choice>,
    /// What this computer remembers of the rounds before they met.
    alone: Option<(Legacy, bool)>,
    /// What each of them wears. It is only for the picture, so it comes over the line beside the keys.
    wears: [u8; SEATS],
    /// In which session the others were told that, and what.
    told: Option<(u8, [u8; SEATS])>,
    /// This computer's results. Personal ranks must stay outside the shared Run checksum.
    pub reward: Option<(Progress, Progress)>,
}

#[derive(Default)]
enum Contact {
    #[default]
    Alone,
    /// Has called a host, or plays with them.
    Guest(Link),
    Host(Host),
}

struct Host {
    link: Link,
    guests: Vec<Guest>,
    /// The guests who come in with the next start, by their lines.
    called: Vec<usize>,
    /// Steps until a key counts in this session, once all have got what the host said about it.
    delay: u32,
    /// What it was by the ways alone.
    floor: u32,
    /// The fewest keys that anybody had in store, since this step.
    spare: (usize, u32),
    rng: fastrand::Rng,
}

struct Guest {
    line: usize,
    progress: Progress,
    /// How long it takes to them and back.
    way: Duration,
    /// Waits at the door as long as `is_in` is false, and has no seat if none is free yet.
    seat: Option<usize>,
    is_in: bool,
    /// At the door: for how long nothing has come from them, and since when nobody has asked.
    silent: Duration,
    asked: Duration,
    /// How many of our keys they had in store when they last wrote.
    in_store: usize,
    /// For how long the others have waited for their keys lately.
    late: Duration,
    /// What the world added up to, here and there, until the other half of the pair is known.
    sums: [VecDeque<(u32, u64)>; 2],
}

struct Session {
    taken: [bool; SEATS],
    /// Only sent on joining. From then on all peers apply the same choices and rewards.
    guests: [Progress; SEATS - 1],
    /// What comes from each seat in the next steps.
    coming: [VecDeque<Entry>; SEATS],
    /// For how long nothing has come from there.
    waited: [Duration; SEATS],
    #[cfg(target_arch = "wasm32")]
    checking: [Option<tokio::sync::oneshot::Receiver<()>>; SEATS],
    /// How many of our keys the host had in store.
    in_store_there: usize,
    /// Steps until a key counts, and how many entries of each seat nobody reads so that it became less.
    delay: u32,
    skips: [u32; SEATS],
    /// The last step, and for how many more it goes on like that because keys count later.
    last: [Deeds; SEATS],
    repeats: u32,
    steps: u32,
}

/// All computers read the same entries in the same order.
#[derive(Clone)]
enum Entry {
    Deeds(Deeds),
    /// Only the host says this.
    Start(Box<Start>),
    /// Only the host says this as well. From here on keys count so many steps later, or sooner.
    Shift(i8),
    /// There is nothing behind it, and from here on keys count so many steps earlier.
    Left(Why, u32),
}

/// What comes next in the world of everybody.
pub enum Next {
    /// It is not known yet.
    Wait,
    /// What everybody does in a step, by their seats.
    Step([Deeds; SEATS]),
    /// This seat is empty from here on.
    Left(usize, Why),
    Begin(Start),
}

impl Session {
    fn new(start: Start) -> Self {
        let Start {
            seats: taken,
            delay,
            guests,
            ..
        } = start;
        // Nobody can have pressed anything for the first steps yet. Everything counts as down, so that a
        // key which somebody still holds from before is no new one.
        let mut held = [0; Deeds::LENGTH];
        held[..4].fill(u8::MAX);
        let nothing = Entry::Deeds(Deeds::read(held));
        let nothing = VecDeque::from(vec![nothing; delay as usize]);
        Self {
            taken,
            guests,
            coming: taken.map(|is_taken| match is_taken {
                true => nothing.clone(),
                false => VecDeque::new(),
            }),
            waited: default(),
            #[cfg(target_arch = "wasm32")]
            checking: default(),
            in_store_there: delay as usize,
            delay,
            skips: default(),
            last: default(),
            repeats: 0,
            steps: 0,
        }
    }

    /// From here on every key counts so many steps earlier. The same entries of everybody are left out
    /// on all computers, whether they are here already or still on the way.
    fn count_sooner(&mut self, steps: u32) {
        let steps = steps.min(self.delay - 1);
        self.delay -= steps;
        self.skips.iter_mut().for_each(|skips| *skips += steps);
    }

    /// While the last step is repeated the new keys pile up, and from then on they count later.
    fn shift(&mut self, steps: i8) {
        let by = u32::from(steps.unsigned_abs());
        if steps < 0 {
            return self.count_sooner(by);
        }
        self.delay += by;
        self.repeats += by;
    }

    fn skip(&mut self) {
        for (coming, skips) in self.coming.iter_mut().zip(&mut self.skips) {
            while *skips > 0 && matches!(coming.front(), Some(Entry::Deeds(_))) {
                coming.pop_front();
                *skips -= 1;
            }
        }
    }

    fn seats(&self) -> impl Iterator<Item = usize> + use<> {
        let taken = self.taken;
        (0..SEATS).filter(move |who| taken[*who])
    }

    // A browser can draw many frames without delivering worker messages.
    // Save the last three seconds for follow-up reads in case the first
    // reply contains only part of the missing keys.
    #[cfg(target_arch = "wasm32")]
    fn check_inbox(&mut self, seat: usize) {
        let until_check = LONGEST_WAIT - HICCUP;
        if self.waited[seat].is_zero() {
            self.checking[seat] = None;
        } else if self.waited[seat] > until_check {
            let check = self.checking[seat].get_or_insert_with(Link::check_worker);
            if check.is_empty() {
                self.waited[seat] = until_check;
            }
        }
    }
}

impl Party {
    /// Neither with others nor waiting for any.
    pub fn is_alone(&self) -> bool {
        matches!(self.contact, Contact::Alone)
    }

    /// Whether there is more than one in the world of this computer. The same on all of them.
    pub fn is_together(&self) -> bool {
        let session = self.session.as_ref();
        session.is_some_and(|session| session.seats().count() > 1)
    }

    /// What the title says about it.
    pub fn news(&self) -> &str {
        &self.news
    }

    pub fn forget_news(&mut self) {
        self.news.clear();
    }

    /// A guest has chosen to begin.
    pub fn leave_it_to_the_host(&mut self) {
        self.news = "Whoever has invited you begins.".into();
    }

    pub fn host(&mut self, seed: u64) {
        self.open(Link::host(), seed);
        self.news = "Making a code ...".into();
    }

    pub fn join(&mut self, code: &str, progress: Progress) {
        self.call(Link::join(code.into(), progress));
        self.code = Some(code.into());
        self.news = "Calling ...".into();
    }

    /// Waits for guests at this link.
    pub fn open(&mut self, link: Link, seed: u64) {
        self.contact = Contact::Host(Host {
            link,
            guests: Vec::new(),
            called: Vec::new(),
            delay: 1,
            floor: 1,
            spare: (usize::MAX, 0),
            rng: fastrand::Rng::with_seed(seed),
        });
    }

    /// Waits for the host at the other end of this link.
    pub fn call(&mut self, link: Link) {
        self.contact = Contact::Guest(link);
    }

    #[cfg(test)]
    pub fn steps(&self) -> u32 {
        self.session.as_ref().map_or(0, |session| session.steps)
    }

    /// Steps until a key counts.
    #[cfg(test)]
    pub fn delay(&self) -> u32 {
        self.session.as_ref().map_or(0, |session| session.delay)
    }

    #[cfg(test)]
    pub fn number(&self) -> u8 {
        self.number
    }

    pub fn leave(&mut self, news: impl Into<String>) {
        *self = Self {
            news: news.into(),
            code: self.code.take(),
            gone: self.gone,
            alone: self.alone,
            ..default()
        };
    }

    /// What whoever sits there wears over what they came in.
    pub fn wear(&self, who: usize) -> Outfit {
        Outfit::unpack(self.wears[who])
    }

    /// What this computer has to tell the others. A guest speaks for itself, and the host for all.
    fn wears_from_here(&self, mine: u8) -> [u8; SEATS] {
        std::array::from_fn(|who| match who {
            _ if who == self.me => mine,
            _ if self.is_host() => self.wears[who],
            _ => 0,
        })
    }

    pub fn has_to_tell(&self, mine: u8) -> bool {
        let is_told = || self.told == Some((self.number, self.wears_from_here(mine)));
        self.wears[self.me] != mine || self.session.is_some() && !is_told()
    }

    pub fn tell_what_i_wear(&mut self, mine: u8) {
        self.wears[self.me] = mine;
        let Some(session) = &self.session else { return };
        let all = self.wears_from_here(mine);
        self.told = Some((self.number, all));
        let note = |seat: usize| Note::Wears {
            session: self.number,
            seat,
            wear: all[seat],
        };
        match &self.contact {
            Contact::Alone => {}
            Contact::Guest(link) => link.send(TO_THE_HOST, note(self.me)),
            Contact::Host(host) => {
                for (guest, its_own) in host.inside() {
                    for seat in session.seats().filter(|seat| *seat != its_own) {
                        host.link.send(guest.line, note(seat));
                    }
                }
            }
        }
    }

    /// Whether the game stands still because nothing comes from somebody.
    pub fn is_waiting(&self) -> bool {
        self.waits_for().is_some()
    }

    /// The seat for which everybody waits, once it is worth a word.
    pub fn waits_for(&self) -> Option<usize> {
        let session = self.session.as_ref()?;
        // Of two that are the same it is the first, since the host's line carries everybody's keys.
        let longer = |a: usize, b: usize| match session.waited[b] > session.waited[a] {
            true => b,
            false => a,
        };
        let longest = session.seats().reduce(longer)?;
        (session.waited[longest] > PATIENCE).then_some(longest)
    }

    /// Whom the host can put out now, because everybody has waited long enough for them.
    pub fn can_go_on_without(&self) -> Option<usize> {
        let (Contact::Host(_), Some(session)) = (&self.contact, &self.session) else {
            return None;
        };
        self.waits_for()
            .filter(|who| session.waited[*who] >= HICCUP)
    }

    /// Whether the one at this computer has invited the others.
    pub fn is_host(&self) -> bool {
        matches!(self.contact, Contact::Host(_))
    }

    /// Only for the host. The others go on in the same round.
    pub fn go_on_without(&mut self, who: usize) {
        let Contact::Host(host) = &self.contact else {
            return;
        };
        let line = host.inside().find(|(_, seat)| *seat == who);
        if let Some(line) = line.map(|(guest, _)| guest.line) {
            self.lose(line, Why::Silent);
        }
    }

    /// The profile to restore when this computer leaves the shared train.
    pub fn own_legacy(&mut self) -> Option<&mut Legacy> {
        let (legacy, _) = self.alone.as_mut()?;
        Some(legacy)
    }

    pub fn personal_progress(&self, run: &Run) -> Progress {
        self.alone
            .map_or(run.legacy.progress, |(own, _)| own.progress)
    }

    /// Whether the player at this computer has nothing behind them yet.
    pub fn is_first_round(&self, run: &Run) -> bool {
        let own = self.alone.map_or(run.legacy, |(own, _)| own);
        own.rounds == 0 && own.progress == Progress::default()
    }

    /// Lets this change what the player on turn keeps between rounds, and writes it down.
    pub fn change(&mut self, run: &mut Run, does: impl FnOnce(&mut Progress) -> bool) -> bool {
        // Every peer replays this seat's menu input. Only the owner writes to disk.
        let who = run.turn();
        let progress = match (who, &mut self.session) {
            (0, _) => &mut run.legacy.progress,
            (_, Some(session)) => &mut session.guests[who - 1],
            _ => return false,
        };
        if !does(progress) {
            return false;
        }
        let selected = *progress;
        if who == self.me {
            if let Some(own) = self.own_legacy() {
                own.progress = selected;
                own.save();
            } else {
                run.legacy.save();
            }
        }
        true
    }

    pub fn equip_guests(&self, run: &mut Run) {
        let Some(session) = &self.session else { return };
        for who in session.seats().filter(|&who| who != 0) {
            run.on_turn_of(who, |run| {
                run.start_with(session.guests[who - 1]);
            });
        }
    }

    pub fn reward_guests(&mut self, run: &Run) {
        if let Some(session) = &mut self.session {
            for who in session.seats().filter(|&who| who != 0) {
                let progress = &mut session.guests[who - 1];
                *progress = progress.after(run);
            }
        }
    }

    /// Which seats are taken in the next round.
    pub fn seats(&self) -> [bool; SEATS] {
        let session = self.session.as_ref();
        session.map_or([true, false, false, false], |session| session.taken)
    }

    /// How many wait until this round is over. Only the host knows.
    #[allow(dead_code)] // For the title page and the HUD.
    pub fn at_the_door(&self) -> usize {
        match &self.contact {
            Contact::Host(host) => host.at_the_door().count(),
            _ => 0,
        }
    }

    /// Who left last, and why.
    #[allow(dead_code)] // For the words on the screen.
    pub fn last_gone(&self) -> Option<(Skin, Why)> {
        self.gone
    }

    /// What comes next, or that it is not known yet. Takes the keys of the player here only if a step
    /// happens. Everything in here goes by the entries alone, and only once there is one from every
    /// seat, so it is the same on all computers.
    pub fn next(&mut self, is_title: bool, here: impl FnOnce() -> Deeds) -> Next {
        loop {
            if is_title
                && let Some(start) = self.start.take()
                // Whoever was called may have left again.
                && start.seats.contains(&true)
            {
                return Next::Begin(start);
            }
            let Some(session) = &mut self.session else {
                let mut all = [Deeds::default(); SEATS];
                all[0] = here();
                return Next::Step(all);
            };
            if session.repeats > 0 {
                return Next::Step(self.take_step(here()));
            }
            session.skip();
            if session.seats().any(|who| session.coming[who].is_empty()) {
                return Next::Wait;
            }
            for who in session.seats() {
                if let Some(Entry::Left(why, sooner)) = session.coming[who].front().cloned() {
                    session.count_sooner(sooner);
                    session.taken[who] = false;
                    session.coming[who].clear();
                    session.last[who] = default();
                    session.waited[who] = Duration::ZERO;
                    return Next::Left(who, why);
                }
            }
            match session.coming[0].front().cloned() {
                Some(Entry::Start(start)) => self.start = Some(*start),
                Some(Entry::Shift(steps)) => session.shift(steps),
                _ => return Next::Step(self.take_step(here())),
            }
            session.coming[0].pop_front();
        }
    }

    fn take_step(&mut self, deeds: Deeds) -> [Deeds; SEATS] {
        let Some(session) = &mut self.session else {
            return default();
        };
        let all = match session.repeats {
            0 => session.coming.each_mut().map(|coming| {
                let Some(Entry::Deeds(deeds)) = coming.pop_front() else {
                    return Deeds::default();
                };
                deeds
            }),
            _ => {
                session.repeats -= 1;
                session.last.map(Deeds::held)
            }
        };
        session.last = all;
        session.coming[self.me].push_back(Entry::Deeds(deeds));
        session.steps += 1;
        let keys = |in_store: usize| Note::Keys {
            session: self.number,
            seat: self.me,
            deeds,
            in_store: in_store as u32,
        };
        match &self.contact {
            Contact::Alone => {}
            Contact::Guest(link) => link.send(TO_THE_HOST, keys(session.coming[0].len())),
            Contact::Host(host) => {
                for (guest, seat) in host.inside() {
                    host.link.send(guest.line, keys(session.coming[seat].len()));
                }
            }
        }
        all
    }

    /// Whoever is ahead of the others goes a little slower. Otherwise they would run into the end of
    /// the others' keys again and again. A guest compares itself with the host, and the host with the
    /// slowest guest.
    pub fn pace(&self) -> f64 {
        let Some(session) = &self.session else {
            return 1.0;
        };
        let is_ahead = |seat: usize, there: usize| session.coming[seat].len() + 1 < there;
        let is_ahead = match &self.contact {
            Contact::Host(host) => host
                .inside()
                .any(|(guest, seat)| is_ahead(seat, guest.in_store)),
            _ => is_ahead(0, session.in_store_there),
        };
        if is_ahead { 0.95 } else { 1.0 }
    }

    /// Adds up the world now and then. The host compares, and whoever has another one is put out.
    pub fn compare(&mut self, world: &mut World) {
        let step = match &self.session {
            Some(session) if session.steps.is_multiple_of(COMPARE_EVERY) => session.steps,
            _ => return,
        };
        match &mut self.contact {
            Contact::Alone => {}
            Contact::Guest(link) => {
                let (session, sum) = (self.number, add_up(world));
                link.send(TO_THE_HOST, Note::Sum { session, step, sum });
            }
            Contact::Host(host) => {
                if host.inside().next().is_none() {
                    return;
                }
                let sum = add_up(world);
                let mut lines = Vec::new();
                for guest in host.guests.iter_mut().filter(|guest| guest.is_in) {
                    guest.sums[0].push_back((step, sum));
                    lines.push(guest.line);
                }
                lines.into_iter().for_each(|line| self.check(line));
            }
        }
    }
}

impl Host {
    /// Those who play, with their seats.
    fn inside(&self) -> impl Iterator<Item = (&Guest, usize)> {
        let inside = self.guests.iter().filter(|guest| guest.is_in);
        inside.filter_map(|guest| Some((guest, guest.seat?)))
    }

    /// Those who wait and are still there.
    fn at_the_door(&self) -> impl Iterator<Item = &Guest> {
        let outside = self.guests.iter().filter(|guest| !guest.is_in);
        outside.filter(|guest| guest.silent < HICCUP)
    }

    /// How many steps earlier the keys can count for those who are still inside.
    fn sooner(&mut self) -> u32 {
        let delay = match self.inside().next() {
            Some(_) => delay_for(self.inside().map(|(guest, _)| guest.way)),
            // Nobody has to wait for keys that come from nowhere else.
            None => 1,
        };
        let sooner = self.delay.saturating_sub(delay);
        self.delay -= sooner;
        self.floor = self.floor.min(self.delay);
        sooner
    }

    fn tell_all_inside(&self, note: Note) {
        for (guest, _) in self.inside() {
            self.link.send(guest.line, note);
        }
    }
}

/// Steps until a key counts, so that it has arrived everywhere by then. From one guest to another it
/// goes to the host and on from there, so the two slowest ways count, and with two guests the keys also
/// wait for the next frame of the host.
fn delay_for(ways: impl Iterator<Item = Duration>) -> u32 {
    let mut ways: Vec<Duration> = ways.collect();
    ways.sort_by_key(|way| std::cmp::Reverse(*way));
    let there_and_back: Duration = ways.iter().take(2).sum();
    let steps = there_and_back.as_secs_f32() / 2.0 * PER_SECOND as f32;
    let spare = if ways.len() > 1 { 3 } else { 2 };
    (steps.ceil() as u32)
        .saturating_add(spare)
        .clamp(3, LONGEST_DELAY)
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

/// Does what has been chosen on the page about the friends. When somebody does not answer, ESC is the way
/// out: a guest leaves, and the host goes on without whoever that is.
pub fn use_telephone(
    run: Res<Run>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    mut clipboard: ResMut<Clipboard>,
    mut party: ResMut<Party>,
    mut menu: ResMut<Menu>,
    mut next: ResMut<NextState<Screen>>,
) {
    #[cfg(target_arch = "wasm32")]
    if let Some(code) = snowfearTakeJoin()
        && party.is_alone()
        && matches!(menu.kind, Some(MenuKind::Title | MenuKind::Friend))
    {
        party.join(&code, run.legacy.progress);
        menu.open(MenuKind::Call);
        return;
    }
    let gives_up = party.is_waiting() && keys.just_pressed(KeyCode::Escape);
    if gives_up && party.is_host() {
        if let Some(who) = party.can_go_on_without() {
            party.go_on_without(who);
            // The game does not get to see it, or it would open the page of the pause.
            keys.reset(KeyCode::Escape);
        }
        return;
    }
    match party.wants.take() {
        _ if gives_up => party.leave(""),
        Some(Choice::HangUp) => party.leave(""),
        Some(
            choice @ (Choice::Refresh | Choice::Contact(_) | Choice::OpenCrew | Choice::Remember),
        ) => {
            party.use_crew(
                choice,
                &mut menu,
                run.legacy.progress,
                time.elapsed().as_nanos() as u64,
            );
            return;
        }
        Some(Choice::Invite) if party.is_alone() => {
            party.host(time.elapsed().as_nanos() as u64);
            menu.open(MenuKind::Call);
            return;
        }
        // One code is good for the whole evening, and everybody who is here has it.
        Some(Choice::Invite) => {
            if let Some(code) = party.code.clone() {
                party.news = copy(&mut clipboard, code).into();
            }
            return;
        }
        Some(Choice::Join) if party.is_alone() => {
            #[cfg(target_arch = "wasm32")]
            snowfearInvite(party.code.as_deref().unwrap_or_default(), false);
            #[cfg(not(target_arch = "wasm32"))]
            {
                let copied = clipboard.fetch_text().poll_result();
                let copied = copied.and_then(Result::ok);
                let code = copied.as_deref().and_then(find_code).map(String::from);
                // Whoever has lost their friends may have copied something else since.
                match code.or_else(|| party.code.clone()) {
                    Some(code) => {
                        party.join(&code, run.legacy.progress);
                        menu.open(MenuKind::Call);
                    }
                    _ => party.news = "Copy the code first.".into(),
                }
            }
            return;
        }
        _ => return,
    }
    next.set(Screen::Title);
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
extern "C" {
    fn snowfearInvite(code: &str, hosting: bool);
    fn snowfearTakeJoin() -> Option<String>;
}

#[cfg(target_arch = "wasm32")]
fn copy(_: &mut Clipboard, code: String) -> &'static str {
    snowfearInvite(&code, true);
    "Waiting for friends ..."
}

#[cfg(not(target_arch = "wasm32"))]
fn copy(clipboard: &mut Clipboard, code: String) -> &'static str {
    match clipboard.set_text(code) {
        Ok(_) => "Code copied. Send it to friends and wait.",
        Err(_) => "Could not copy the code.",
    }
}

/// People copy a bit more than the code now and then.
#[cfg(not(target_arch = "wasm32"))]
fn find_code(text: &str) -> Option<&str> {
    text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '-' && letter != '_')
        .find(|word| word.starts_with("tc") && word.len() > 40)
}

/// Hears what comes from the others. Runs once a frame, before the steps.
pub fn keep_in_touch(world: &mut World) {
    let passed = world.resource::<Time<Real>>().delta();
    let is_title = *world.resource::<State<Screen>>().get() == Screen::Title;
    world.resource_scope(|world, mut party: Mut<Party>| {
        party.update_crew(
            is_title,
            matches!(world.resource::<Menu>().kind, Some(MenuKind::Crew { .. })),
        );
        if party.is_alone() {
            return;
        }
        party.hear(is_title, &mut world.resource_mut::<Clipboard>());
        // As at the door, a stalled host cannot tell how long a guest was silent.
        party.count_the_wait(passed.min(ASKS_EVERY));
        party.make_up_for_the_lines(passed);
        party.ask_at_the_door(passed);
        party.call_in();
        if party.is_alone() {
            world.resource_mut::<NextState<Screen>>().set(Screen::Title);
        }
    });
    let mut party = world.resource_mut::<Party>();
    if party.is_alone()
        && let Some(alone) = party.alone.take()
    {
        crate::go_on_alone(world, alone);
        // It may have ended between two steps.
        world.resource_mut::<NextState<Screen>>().set(Screen::Title);
    }
}

/// Everybody begins anew in the same world, whatever they have done before.
pub fn begin(world: &mut World, mut start: Start) {
    // Read at the shared step where the new crew enters. Keys may have arrived since the invitation.
    if world.resource::<Party>().session.is_some() {
        start.skins = world.resource::<Run>().skins();
    }
    let legacy = world.resource::<Run>().legacy;
    let mut party = world.resource_mut::<Party>();
    let start = party.enter(start, legacy);
    world.insert_resource(Wardrobe::keeping(start.skins));
    let alone = crate::begin_anew(world, start.seed, start.legacy);
    world.resource_mut::<Party>().alone.get_or_insert(alone);
}

/// Takes somebody out of the round who has left it, between the same two steps on every computer.
pub fn say_goodbye(world: &mut World, who: usize, why: Why) {
    let run = world.resource::<Run>();
    let skin = run.skins()[who].unwrap_or(run.driver);
    let whose = format!("The {}", run.name(who));
    let line = match why {
        Why::Left | Why::Full => format!("{whose} has left."),
        Why::Differs => format!("{whose} is gone. Your trains were no longer the same."),
        Why::Silent => format!("{whose} is gone. There was no answer any more."),
        Why::Nonsense => format!("{whose} is gone. The connection was broken."),
    };
    let mut party = world.resource_mut::<Party>();
    party.gone = Some((skin, why));
    party.news = line.clone();
    crate::see_off(world, who);
    if *world.resource::<State<Screen>>().get() == Screen::Playing {
        world.write_message(Say::new(line));
    }
}

impl Party {
    fn hear(&mut self, is_title: bool, clipboard: &mut Clipboard) {
        loop {
            let link = match &mut self.contact {
                Contact::Alone => return,
                Contact::Guest(link) => link,
                Contact::Host(host) => &mut host.link,
            };
            let Some(news) = link.hear() else { return };
            match news {
                News::Open(name) => {
                    self.news = format!("Open to crew. Friends can join {name} from Saved crew.")
                }
                News::Listing(..) => {}
                News::Note(line, note @ (Note::Remember | Note::Card(_))) => {
                    self.pairing(line, note)
                }
                News::Code(code) => {
                    self.code = Some(code.clone());
                    self.news = copy(clipboard, code).into();
                }
                News::Here(line, way, progress) => {
                    self.open_the_door(line, way, progress, is_title)
                }
                News::Note(line, note) => self.read(line, note),
                News::Lost(line, why) => {
                    self.lose(line, Why::Left);
                    if let Some(why) = why {
                        self.news = format!("{why}.");
                    }
                }
                News::Gone(why) => {
                    let news = match why {
                        Some(why) => format!("{why}."),
                        None => "The host has left.".into(),
                    };
                    self.leave(news);
                }
            }
        }
    }

    /// Somebody new is there. They get in on the next title page.
    fn open_the_door(&mut self, line: usize, way: Duration, progress: Progress, is_title: bool) {
        let Contact::Host(host) = &mut self.contact else {
            return;
        };
        if !is_title {
            host.link.send(line, Note::Wait);
        }
        host.guests.push(Guest {
            line,
            progress,
            way,
            seat: None,
            is_in: false,
            silent: Duration::ZERO,
            asked: Duration::ZERO,
            in_store: 0,
            late: Duration::ZERO,
            sums: default(),
        });
    }

    /// The host gives a seat to everybody at the door and calls them in. That goes into the host's own
    /// keys, so that it comes up in the same step everywhere. Asks anew whenever somebody has come to
    /// the door or left it.
    fn call_in(&mut self) {
        self.turn_away_a_fifth();
        let taken = self.seats();
        let Contact::Host(host) = &mut self.contact else {
            return;
        };
        // A seat is kept for nobody who has gone silent at the door.
        for guest in host.guests.iter_mut().filter(|guest| !guest.is_in) {
            guest.seat = guest.seat.filter(|_| guest.silent < HICCUP);
        }
        for index in 0..host.guests.len() {
            let is_free = |who: &usize| {
                !taken[*who] && host.guests.iter().all(|guest| guest.seat != Some(*who))
            };
            let guest = &host.guests[index];
            if guest.seat.is_none() && guest.silent < HICCUP {
                host.guests[index].seat = (1..SEATS).find(is_free);
            }
        }
        let called = host.at_the_door().filter(|it| it.seat.is_some());
        let lines: Vec<usize> = called.map(|guest| guest.line).collect();
        if lines == host.called {
            return;
        }
        let seed = host.rng.u64(..);
        let at_the_door = || host.at_the_door().filter(|it| it.seat.is_some());
        let start = Start {
            session: self.number,
            seed,
            delay: delay_for(
                host.inside()
                    .map(|(guest, _)| guest)
                    .chain(host.at_the_door())
                    .map(|guest| guest.way),
            ),
            seats: std::array::from_fn(|who| at_the_door().any(|it| it.seat == Some(who))),
            guests: std::array::from_fn(|i| {
                at_the_door()
                    .find(|it| it.seat == Some(i + 1))
                    .map(|it| it.progress)
                    .unwrap_or_default()
            }),
            skins: [None; SEATS],
            you: 0,
            // Everybody inside knows that already.
            legacy: Legacy::default(),
        };
        host.called = lines;
        let Some(session) = &mut self.session else {
            self.start = Some(start);
            return;
        };
        session.coming[0].push_back(Entry::Start(Box::new(start)));
        for (guest, seat) in host.inside() {
            let start = Start { you: seat, ..start };
            host.link.send(guest.line, Note::Start(start));
        }
    }

    /// There is no seat for whoever comes when four are here. While one of the four is silent, the new
    /// one may well be the same person, so they wait until that is known.
    fn turn_away_a_fifth(&mut self) {
        let Contact::Host(host) = &self.contact else {
            return;
        };
        let is_there = |guest: &&Guest| match (&self.session, guest.seat) {
            (Some(session), Some(seat)) if guest.is_in => session.waited[seat] < PATIENCE,
            _ => guest.silent < HICCUP,
        };
        if host.guests.iter().filter(is_there).count() < SEATS {
            return;
        }
        let last = host.guests.iter().rfind(|guest| guest.seat.is_none());
        if let Some(line) = last.map(|guest| guest.line) {
            self.lose(line, Why::Full);
        }
    }

    /// The next session begins, and those come in who have been called. Returns the start with
    /// everything in it that only those know who have been here.
    fn enter(&mut self, mut start: Start, legacy: Legacy) -> Start {
        let is_new = self.session.is_none() && matches!(self.contact, Contact::Guest(_));
        if !is_new {
            let taken = self.seats();
            if let Some(session) = &self.session {
                for who in session.seats().filter(|&who| who != 0) {
                    start.guests[who - 1] = session.guests[who - 1];
                }
            }
            start.seats = std::array::from_fn(|who| taken[who] || start.seats[who]);
            (start.you, start.legacy) = (self.me, legacy);
        }
        self.me = start.you;
        (self.wears, self.told) = default();
        self.number = start.session.wrapping_add(1);
        self.start = None;
        self.news.clear();
        let mut session = Session::new(start);
        if let Contact::Host(host) = &mut self.contact {
            (host.delay, host.floor) = (start.delay, start.delay);
            host.spare = (usize::MAX, 0);
            for guest in &mut host.guests {
                let is_there = guest.is_in || guest.silent < HICCUP;
                let seat = guest.seat.filter(|seat| start.seats[*seat] && is_there);
                let Some(seat) = seat else {
                    continue;
                };
                if !guest.is_in {
                    // This seat may have changed hands while the start was on its way.
                    // Leave it empty this time so call_in can send the new guest's skills.
                    if guest.progress != start.guests[seat - 1] {
                        continue;
                    }
                    let start = Start { you: seat, ..start };
                    host.link.send(guest.line, Note::Start(start));
                }
                guest.is_in = true;
                guest.in_store = start.delay as usize;
                guest.late = Duration::ZERO;
                guest.sums = default();
            }
            host.called.clear();
            // Somebody may have hung up after they were called.
            for seat in (1..SEATS).filter(|seat| start.seats[*seat]) {
                if host.inside().all(|(_, other)| other != seat) {
                    let (why, sooner) = (Why::Left, host.sooner());
                    session.coming[seat].push_back(Entry::Left(why, sooner));
                    host.tell_all_inside(Note::Left {
                        session: self.number,
                        seat,
                        why,
                        sooner,
                    });
                }
            }
        }
        self.session = Some(session);
        for (line, note) in std::mem::take(&mut self.early) {
            self.read(line, note);
        }
        start
    }

    /// Somebody is not there any more, or cannot stay. Their seat is empty after the last of their keys
    /// that everybody has got.
    fn lose(&mut self, line: usize, why: Why) {
        let Contact::Host(host) = &mut self.contact else {
            return;
        };
        let Some(index) = host.guests.iter().position(|guest| guest.line == line) else {
            return;
        };
        let guest = host.guests.remove(index);
        self.crew.disconnected(line);
        if why != Why::Left {
            host.link.send(line, Note::Out(why));
        }
        host.link.send(line, Note::Bye);
        self.early.retain(|(other, _)| *other != line);
        if let Some(session) = &mut self.session
            && let Some(seat) = guest.seat.filter(|_| guest.is_in)
        {
            let sooner = host.sooner();
            session.coming[seat].push_back(Entry::Left(why, sooner));
            host.tell_all_inside(Note::Left {
                session: self.number,
                seat,
                why,
                sooner,
            });
        }
    }

    /// Whoever says something that our game never says is no partner any more.
    fn refuse(&mut self, line: usize) {
        match self.contact {
            Contact::Host(_) => self.lose(line, Why::Nonsense),
            _ => self.leave(BROKEN),
        }
    }

    fn read(&mut self, line: usize, note: Note) {
        let is_known = match &mut self.contact {
            Contact::Alone => return,
            Contact::Guest(_) if self.session.is_none() => {
                return self.read_at_the_door(line, note);
            }
            Contact::Guest(_) => true,
            Contact::Host(host) => {
                let guest = host.guests.iter_mut().find(|guest| guest.line == line);
                let Some(guest) = guest else { return };
                // It may have been on the way when they came in.
                if note == Note::Pong {
                    guest.silent = Duration::ZERO;
                    return;
                }
                guest.is_in
            }
        };
        if let Some(session) = note.session().filter(|it| *it != self.number) {
            return self.keep_for_later(session, line, note);
        }
        let is_fine = is_known
            && match self.contact {
                Contact::Host(_) => self.read_a_guest(line, note),
                _ => match note {
                    Note::Out(why) => return self.leave(words_for(why)),
                    _ => self.read_the_host(note),
                },
            };
        if !is_fine {
            self.refuse(line);
        }
    }

    /// Some are a few steps ahead, and what they say already belongs to the next session. What belongs
    /// to the last one means nothing any more.
    fn keep_for_later(&mut self, session: u8, line: usize, note: Note) {
        if session != self.number.wrapping_add(1) {
            return;
        }
        self.early.push_back((line, note));
        let from_there = self.early.iter().filter(|(other, _)| *other == line);
        if from_there.count() > MOST_IN_STORE * SEATS {
            self.refuse(line);
        }
    }

    /// What a guest hears before the first start.
    fn read_at_the_door(&mut self, line: usize, note: Note) {
        match note {
            Note::Start(start)
                if self.start.is_none()
                    && start.you != 0
                    && start.seats[0]
                    && start.seats[start.you] =>
            {
                self.number = start.session;
                self.start = Some(Start {
                    delay: start.delay.clamp(1, LONGEST_DELAY),
                    ..start
                });
            }
            Note::Wait if self.start.is_none() => {
                self.news = "A round is running. You join the next one.".into();
                if let Contact::Guest(link) = &self.contact {
                    link.send(TO_THE_HOST, Note::Pong);
                }
            }
            Note::Out(why) => self.leave(words_for(why)),
            _ => match note.session().filter(|_| self.start.is_some()) {
                Some(session) => self.keep_for_later(session, line, note),
                None => self.refuse(line),
            },
        }
    }

    /// Says whether that is something that a host says.
    fn read_the_host(&mut self, note: Note) -> bool {
        let Some(session) = &mut self.session else {
            return false;
        };
        if let Note::Wears { seat, wear, .. } = note {
            // Whoever has just left may still have been in it.
            if seat != self.me {
                self.wears[seat] = wear;
            }
            return true;
        }
        let is_other = |seat: usize| seat != self.me && session.taken[seat];
        let (seat, entry) = match note {
            Note::Keys {
                seat,
                deeds,
                in_store,
                ..
            } if is_other(seat) => {
                if seat == 0 {
                    session.in_store_there = in_store as usize;
                }
                (seat, Entry::Deeds(deeds))
            }
            Note::Shift { steps, .. } => (0, Entry::Shift(steps)),
            Note::Left {
                seat, why, sooner, ..
            } if is_other(seat) && seat != 0 => (seat, Entry::Left(why, sooner)),
            Note::Start(start) if start.you == self.me => {
                let delay = start.delay.clamp(1, LONGEST_DELAY);
                (0, Entry::Start(Box::new(Start { delay, ..start })))
            }
            _ => return false,
        };
        // The host passes on as much as it takes itself, and this one may be some steps behind.
        let is_fine = session.coming[seat].len() < 2 * MOST_IN_STORE;
        if is_fine {
            session.coming[seat].push_back(entry);
        }
        is_fine
    }

    /// Says whether that is something that a guest says, and passes it on.
    fn read_a_guest(&mut self, line: usize, note: Note) -> bool {
        let (Contact::Host(host), Some(session)) = (&mut self.contact, &mut self.session) else {
            return false;
        };
        let Some(guest) = host.guests.iter_mut().find(|guest| guest.line == line) else {
            return false;
        };
        match note {
            Note::Keys {
                seat,
                deeds,
                in_store,
                ..
            } if guest.seat == Some(seat) => {
                // What is not passed on must not count here either.
                if session.coming[seat].len() >= MOST_IN_STORE {
                    return false;
                }
                guest.in_store = in_store as usize;
                session.coming[seat].push_back(Entry::Deeds(deeds));
                for (other, _) in host.inside().filter(|(other, _)| other.line != line) {
                    host.link.send(other.line, note);
                }
                true
            }
            Note::Wears { seat, wear, .. } if guest.seat == Some(seat) => {
                self.wears[seat] = wear;
                true
            }
            Note::Sum { step, sum, .. } => {
                guest.sums[1].push_back((step, sum));
                let is_fine = guest.sums[1].len() <= MOST_IN_STORE;
                self.check(line);
                is_fine
            }
            _ => false,
        }
    }

    /// Compares what the world added up to here and at one of the guests.
    fn check(&mut self, line: usize) {
        let Contact::Host(host) = &mut self.contact else {
            return;
        };
        let Some(guest) = host.guests.iter_mut().find(|guest| guest.line == line) else {
            return;
        };
        let [here, there] = &mut guest.sums;
        while let (Some(ours), Some(theirs)) = (here.front(), there.front()) {
            if ours != theirs {
                error!(
                    "The world of line {line} is different after step {}",
                    ours.0
                );
                return self.lose(line, Why::Differs);
            }
            here.pop_front();
            there.pop_front();
        }
        if here.len() > MOST_IN_STORE {
            self.lose(line, Why::Nonsense);
        }
    }

    /// Asks those at the door now and then whether they are still there.
    fn ask_at_the_door(&mut self, passed: Duration) {
        let Contact::Host(host) = &mut self.contact else {
            return;
        };
        let mut silent = Vec::new();
        for guest in host.guests.iter_mut().filter(|guest| !guest.is_in) {
            // The host may have stood still itself, and nobody could answer.
            guest.silent += passed.min(ASKS_EVERY);
            guest.asked += passed;
            if guest.silent > LONGEST_WAIT {
                silent.push(guest.line);
            } else if guest.asked >= ASKS_EVERY {
                guest.asked = Duration::ZERO;
                host.link.send(guest.line, Note::Wait);
            }
        }
        for line in silent {
            self.lose(line, Why::Silent);
        }
    }

    /// If one line is dead nobody takes a step, so nothing comes from anybody any more. It is only the
    /// fault of the one whose keys are missing in the next step.
    fn count_the_wait(&mut self, passed: Duration) {
        let Some(session) = &mut self.session else {
            return;
        };
        for who in session.seats() {
            session.waited[who] = match session.coming[who].is_empty() {
                true => session.waited[who] + passed,
                false => Duration::ZERO,
            };
        }
        let Contact::Host(host) = &self.contact else {
            return;
        };
        let mut silent = Vec::new();
        for (guest, seat) in host.inside() {
            #[cfg(target_arch = "wasm32")]
            session.check_inbox(seat);
            if session.waited[seat] > LONGEST_WAIT {
                silent.push(guest.line);
            }
        }
        for line in silent {
            self.lose(line, Why::Silent);
        }
    }

    /// The ways were only measured when the guests came. If a line has become slower since then, the keys
    /// count later for all, so that nobody waits at every step. The host says when, among its own keys.
    fn make_up_for_the_lines(&mut self, passed: Duration) {
        let (Contact::Host(host), Some(session)) = (&mut self.contact, &mut self.session) else {
            return;
        };
        let mut in_store = usize::MAX;
        let mut is_late = false;
        for guest in host.guests.iter_mut().filter(|guest| guest.is_in) {
            let Some(seat) = guest.seat else { continue };
            let here = session.coming[seat].len();
            let waited = session.waited[seat];
            guest.late = match here == 0 && waited <= COUNTS_OF_A_WAIT {
                true => guest.late + passed.min(COUNTS_OF_A_WAIT),
                false => guest.late.saturating_sub(passed / 10),
            };
            is_late |= guest.late >= TOO_LATE;
            in_store = in_store.min(here).min(guest.in_store);
        }
        if in_store == usize::MAX {
            return;
        }
        let (fewest, since) = &mut host.spare;
        *fewest = in_store.min(*fewest);
        let is_over = session.steps - *since >= SPARE_FOR;
        let steps = match is_late {
            true => LATER.min(LONGEST_DELAY.saturating_sub(host.delay)) as i8,
            false if is_over && *fewest >= TO_SPARE && host.delay > host.floor => -1,
            false => 0,
        };
        if is_late || is_over {
            host.spare = (usize::MAX, session.steps);
        }
        if is_late {
            let inside = host.guests.iter_mut().filter(|guest| guest.is_in);
            inside.for_each(|guest| guest.late = Duration::ZERO);
        }
        if steps == 0 {
            return;
        }
        host.delay = host.delay.saturating_add_signed(steps.into());
        session.coming[0].push_back(Entry::Shift(steps));
        host.tell_all_inside(Note::Shift {
            session: self.number,
            steps,
        });
    }
}

/// What somebody reads who cannot stay.
fn words_for(why: Why) -> &'static str {
    match why {
        Why::Left => "You are out.",
        Why::Full => "The train is full. Four are on it already.",
        Why::Differs => "Your train is no longer the same as theirs. Join again.",
        Why::Silent => "The others waited too long. Join again.",
        Why::Nonsense => BROKEN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_longer_way_needs_more_steps() {
        let delay = |ways: &[u64]| delay_for(ways.iter().map(|ms| Duration::from_millis(*ms)));
        assert_eq!([0, 40, 100, 900].map(|ms| delay(&[ms])), [3, 4, 5, 15]);
        // From one guest over the host to the other, and the third one is faster anyway.
        assert_eq!(delay(&[40, 20]), 5);
        assert_eq!(delay(&[30, 10, 30]), 5);
        assert_eq!(delay(&[2_000, 2_000, 2_000]), 15);
    }
}
