//! What bosses leave behind. In a round that is a gun or a part for everybody who has helped, and it is
//! the same on all computers. What stays for the next rounds each player keeps alone, in a small file or
//! in the browser: which bosses have fallen, what has been achieved, and what one wears. The rules know
//! nothing about that, so two computers with different trophies stay in the same world.

use std::path::{Path, PathBuf};

use bevy::prelude::*;

use crate::{
    effects::{Banner, Say},
    expedition::album::STAMPS,
    learn::Recipe,
    party::Party,
    run::{Journey, Run},
    sound::{By, Cue, by},
    stops::{BossKind, Stop, boss_breed, boss_kind},
    strangers::Stranger,
    tryout::Extras,
};

/// A boss that somebody has helped to beat in this round, and how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Deed {
    pub boss: BossKind,
    /// Nothing has hit them at that stop, and they have not fired a shot there.
    pub is_unhurt: bool,
    pub is_silent: bool,
    pub is_freezing: bool,
}

/// What somebody has done in this round. It is part of the shared world, unlike the trophies.
#[derive(Clone, Default, Debug)]
pub struct Feats {
    pub deeds: Vec<Deed>,
    pub shots: u32,
    /// The most bodies that one arc has jumped through.
    pub chain: u32,
    /// Has hit somebody with a blade that came back from a wall.
    pub banked: bool,
    /// The stops, by how many came before them, at which something has hit them and they have fired.
    hurt_at: Option<u32>,
    shot_at: Option<u32>,
}

/// What a boss leaves for each of them.
pub fn prize(boss: BossKind) -> Recipe {
    match boss {
        BossKind::Foundry => Recipe::Slag,
        BossKind::Sawmill => Recipe::Saw,
        BossKind::Breakwater => Recipe::Lance,
        BossKind::Skyline => Recipe::Arc,
        BossKind::Observatory => Recipe::Barrel,
        BossKind::Flooded => Recipe::Drum,
        BossKind::Crevasse => Recipe::Spike,
        BossKind::Vault => Recipe::Hot,
    }
}

/// Rounds that come with it, since a new gun is no use without them.
pub const PRIZE_ROUNDS: u32 = 12;

/// A boss falls. Whoever has helped gets something of their own. If nobody has touched it, because the ice
/// or a machine has done it, all of them have.
pub fn honour(run: &mut Run, banner: &mut Banner, other: &Stranger) {
    let Some(boss) = BossKind::ALL
        .into_iter()
        .find(|boss| boss_breed(*boss) == other.breed)
    else {
        return;
    };
    let is_nobodys = !run.taken().any(|who| other.fought_by[who]);
    run.for_each(|run| {
        if !is_nobodys && !other.fought_by[run.turn()] {
            return;
        }
        let here = Some(run.trips);
        let is_freezing = run.me.fallen.is_none() && run.warmth_share() < 25.0;
        let feats = &mut run.me.feats;
        feats.deeds.push(Deed {
            boss,
            is_unhurt: feats.hurt_at != here,
            is_silent: feats.shot_at != here,
            is_freezing,
        });
        run.me.rounds += PRIZE_ROUNDS;
        run.get_made(prize(boss));
        banner.hand(run.turn(), prize(boss));
    });
}

impl Run {
    pub fn note_a_shot(&mut self) {
        self.me.feats.shots += 1;
        if self.is_docked() {
            self.me.feats.shot_at = Some(self.trips);
        }
    }

    pub fn note_a_hit(&mut self) {
        if self.is_docked() {
            self.me.feats.hurt_at = Some(self.trips);
        }
    }

    pub fn note_a_chain(&mut self, bodies: u32) {
        self.me.feats.chain = self.me.feats.chain.max(bodies);
    }
}

/// Something that one can achieve once.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Achievement {
    Trophy,
    Three,
    TwoLands,
    City,
    Ice,
    Institute,
    Quiet,
    Bar,
    Freezing,
    Chain,
    Banked,
    All,
}

impl Achievement {
    pub const ALL: [Achievement; 12] = [
        Achievement::Trophy,
        Achievement::Three,
        Achievement::TwoLands,
        Achievement::City,
        Achievement::Ice,
        Achievement::Institute,
        Achievement::Quiet,
        Achievement::Bar,
        Achievement::Freezing,
        Achievement::Chain,
        Achievement::Banked,
        Achievement::All,
    ];

    /// How it is written down, its name, and what it takes.
    pub fn facts(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Achievement::Trophy => ("trophy", "Big game", "Beat a boss"),
            Achievement::Three => ("three", "Three heads", "Three bosses in one round"),
            Achievement::TwoLands => (
                "lands",
                "Well travelled",
                "Bosses in two lands in one round",
            ),
            Achievement::City => ("city", "Clean streets", "City boss without being hit"),
            Achievement::Ice => ("ice", "Sure footing", "Ice boss without being hit"),
            Achievement::Institute => ("institute", "Sterile", "Institute boss without being hit"),
            Achievement::Quiet => ("quiet", "Not a sound", "Reach a boss without a shot"),
            Achievement::Bar => ("bar", "By hand", "A boss by hand, no shots"),
            Achievement::Freezing => ("freezing", "Cold blood", "A boss at warmth under 25"),
            Achievement::Chain => ("chain", "Short circuit", "One arc through four bodies"),
            Achievement::Banked => (
                "banked",
                "Round the corner",
                "A hit with a blade off a wall",
            ),
            Achievement::All => ("all", "Nothing left out there", "All eight bosses"),
        }
    }

    /// Whether whoever has this behind them in this round has done it. `fallen` are all bosses they have
    /// ever beaten.
    fn is_done(self, run: &Run, feats: &Feats, fallen: &[BossKind]) -> bool {
        let deeds = &feats.deeds;
        let beats = |boss: BossKind| deeds.iter().any(|it| it.boss == boss);
        let unhurt = |boss: BossKind| deeds.iter().any(|it| it.boss == boss && it.is_unhurt);
        match self {
            Achievement::Trophy => !deeds.is_empty(),
            Achievement::Three => BossKind::ALL.into_iter().filter(|it| beats(*it)).count() >= 3,
            Achievement::TwoLands => {
                let land = |boss: BossKind| {
                    let stop = Stop::ALL
                        .into_iter()
                        .find(|it| boss_kind(*it) == Some(boss));
                    stop.map(Stop::land)
                };
                let first = deeds.first().map(|it| land(it.boss));
                deeds.iter().any(|it| Some(land(it.boss)) != first)
            }
            Achievement::City => unhurt(BossKind::Skyline),
            Achievement::Ice => unhurt(BossKind::Crevasse),
            Achievement::Institute => unhurt(BossKind::Vault),
            Achievement::Quiet => {
                let is_there =
                    matches!(run.journey, Journey::Docked(stop) if boss_kind(stop).is_some());
                is_there && feats.shots == 0
            }
            Achievement::Bar => deeds.iter().any(|it| it.is_silent),
            Achievement::Freezing => deeds.iter().any(|it| it.is_freezing),
            Achievement::Chain => feats.chain >= 4,
            Achievement::Banked => feats.banked,
            Achievement::All => BossKind::ALL.iter().all(|boss| fallen.contains(boss)),
        }
    }
}

/// Something to wear. Each boss has left a cape, and some achievements bring something for the head. It changes
/// nothing but the picture (`src/art/wears.rs`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Wear {
    Cape(BossKind),
    /// One of `HATS`.
    Hat(Achievement),
}

/// Those that bring something for the head.
pub const HATS: [Achievement; 6] = [
    Achievement::Three,
    Achievement::Quiet,
    Achievement::Bar,
    Achievement::Freezing,
    Achievement::Chain,
    Achievement::All,
];

impl Wear {
    #[cfg(test)]
    pub fn all() -> impl Iterator<Item = Self> {
        let capes = BossKind::ALL.into_iter().map(Self::Cape);
        capes.chain(HATS.into_iter().map(Self::Hat))
    }

    pub fn name(self) -> &'static str {
        match self {
            Wear::Cape(BossKind::Foundry) => "Cinder cape",
            Wear::Cape(BossKind::Sawmill) => "Resin poncho",
            Wear::Cape(BossKind::Observatory) => "Midnight cape",
            Wear::Cape(BossKind::Breakwater) => "Harbour cape",
            Wear::Cape(BossKind::Flooded) => "Drowned cape",
            Wear::Cape(BossKind::Skyline) => "Neon cape",
            Wear::Cape(BossKind::Crevasse) => "Glacier cape",
            Wear::Cape(BossKind::Vault) => "Quarantine cape",
            Wear::Hat(Achievement::Three) => "Three plumes",
            Wear::Hat(Achievement::Quiet) => "Ear warmers",
            Wear::Hat(Achievement::Bar) => "Antlers",
            Wear::Hat(Achievement::Freezing) => "Frost halo",
            Wear::Hat(Achievement::Chain) => "Spark coil",
            Wear::Hat(_) => "Crown",
        }
    }

    /// What it is called in the files of its pictures and in what is kept.
    pub fn key(self) -> &'static str {
        match self {
            Wear::Cape(BossKind::Foundry) => "foundry",
            Wear::Cape(BossKind::Sawmill) => "sawmill",
            Wear::Cape(BossKind::Observatory) => "observatory",
            Wear::Cape(BossKind::Breakwater) => "breakwater",
            Wear::Cape(BossKind::Flooded) => "flooded",
            Wear::Cape(BossKind::Skyline) => "skyline",
            Wear::Cape(BossKind::Crevasse) => "crevasse",
            Wear::Cape(BossKind::Vault) => "vault",
            Wear::Hat(achievement) => achievement.facts().0,
        }
    }
}

/// Where the boss is that has a cape, short enough for the page.
pub fn lair(boss: BossKind) -> &'static str {
    match boss {
        BossKind::Foundry => "Foundry",
        BossKind::Sawmill => "Sawmill",
        BossKind::Observatory => "Observatory",
        BossKind::Breakwater => "Breakwater",
        BossKind::Flooded => "Flooded",
        BossKind::Skyline => "Skyline",
        BossKind::Crevasse => "Crevasse",
        BossKind::Vault => "Vault",
    }
}

/// All that somebody has put on.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub struct Outfit {
    pub cape: Option<Wear>,
    pub hat: Option<Wear>,
}

impl Outfit {
    fn place(&mut self, wear: Wear) -> &mut Option<Wear> {
        match wear {
            Wear::Cape(_) => &mut self.cape,
            Wear::Hat(_) => &mut self.hat,
        }
    }

    pub fn has(self, wear: Wear) -> bool {
        self.pieces().any(|it| it == wear)
    }

    pub fn pieces(self) -> impl Iterator<Item = Wear> {
        self.cape.into_iter().chain(self.hat)
    }

    /// The same with this on, in the place of what was there.
    pub fn with(mut self, wear: Wear) -> Self {
        *self.place(wear) = Some(wear);
        self
    }

    fn without(mut self, wear: Wear) -> Self {
        *self.place(wear) = None;
        self
    }

    /// For the way to another computer. 0 is what they came in, and up to 8 it is only a cape.
    pub fn pack(self) -> u8 {
        let number = |place: Option<usize>| place.map_or(0, |place| place as u8 + 1);
        let cape = number(
            BossKind::ALL
                .into_iter()
                .position(|it| self.cape == Some(Wear::Cape(it))),
        );
        let hat = number(
            HATS.into_iter()
                .position(|it| self.hat == Some(Wear::Hat(it))),
        );
        cape + hat * (BossKind::ALL.len() as u8 + 1)
    }

    /// Anything unknown is what they came in.
    pub fn unpack(number: u8) -> Self {
        let capes = BossKind::ALL.len() + 1;
        let (cape, hat) = (usize::from(number) % capes, usize::from(number) / capes);
        if hat > HATS.len() {
            return Self::default();
        }
        let of = |place: usize| place.checked_sub(1);
        Self {
            cape: of(cape).map(|place| Wear::Cape(BossKind::ALL[place])),
            hat: of(hat).map(|place| Wear::Hat(HATS[place])),
        }
    }
}

fn boss_of(key: &str) -> Option<BossKind> {
    BossKind::ALL
        .into_iter()
        .find(|boss| Wear::Cape(*boss).key() == key)
}

/// What the player at this computer has earned in all rounds.
#[derive(Resource, Default, Debug)]
pub struct Trophies {
    bosses: Vec<BossKind>,
    done: Vec<Achievement>,
    /// A stamp from each district case the crew has opened.
    stamps: Vec<Stop>,
    worn: Outfit,
    /// Lines that this version does not know. A newer one may have written them, so they are kept.
    unknown: Vec<String>,
    /// Without it nothing is kept.
    kept_in: Option<PathBuf>,
}

/// The first line of what is kept.
const HEAD: &str = "snowfear trophies 1";
/// More than this many unknown lines are no trophies.
const MOST_UNKNOWN: usize = 64;

impl Trophies {
    /// The bosses that have fallen in any round so far, for whatever wants to build on that.
    pub fn fallen_bosses(&self) -> &[BossKind] {
        &self.bosses
    }

    #[cfg(all(test, feature = "measure"))]
    pub(crate) fn full_album() -> Self {
        Self {
            stamps: STAMPS.iter().map(|s| s.stop).collect(),
            ..default()
        }
    }

    pub fn stamped(&self, stop: Stop) -> bool {
        self.stamps.contains(&stop)
    }

    pub fn has(&self, achievement: Achievement) -> bool {
        self.done.contains(&achievement)
    }

    pub fn can_wear(&self, wear: Wear) -> bool {
        match wear {
            Wear::Cape(boss) => self.bosses.contains(&boss),
            Wear::Hat(achievement) => HATS.contains(&achievement) && self.has(achievement),
        }
    }

    pub fn worn(&self) -> Outfit {
        self.worn
    }

    /// Puts it on, or takes it off if it is on already. Nothing takes off all of it. Says whether they have it.
    pub fn wear(&mut self, wear: Option<Wear>) -> bool {
        let worn = match wear {
            None => Outfit::default(),
            Some(wear) if !self.can_wear(wear) => return false,
            Some(wear) if self.worn.has(wear) => self.worn.without(wear),
            Some(wear) => self.worn.with(wear),
        };
        if self.worn != worn {
            self.worn = worn;
            self.save();
        }
        true
    }

    /// Somebody who has beaten these and wears what the last one has left.
    #[cfg(test)]
    pub fn with(bosses: &[BossKind]) -> Self {
        Self {
            bosses: bosses.to_vec(),
            worn: Outfit {
                cape: bosses.last().copied().map(Wear::Cape),
                hat: None,
            },
            ..default()
        }
    }

    pub fn load() -> Self {
        // The tests leave alone what the player has.
        Self::open(place().filter(|_| !cfg!(test)))
    }

    fn open(place: Option<PathBuf>) -> Self {
        let mut trophies = Self::default();
        let Some(place) = place else { return trophies };
        match read(&place) {
            Ok(text) => trophies.take(&text.unwrap_or_default()),
            // It is there and cannot be read, so it must not be written over either.
            Err(why) => {
                warn!("The trophies in {} cannot be read: {why}", place.display());
                return trophies;
            }
        }
        trophies.kept_in = Some(place);
        trophies
    }

    fn write(&self) -> String {
        let bosses = self
            .bosses
            .iter()
            .map(|it| format!("boss {}", Wear::Cape(*it).key()));
        let done = self.done.iter().map(|it| format!("done {}", it.facts().0));
        let worn = self.worn.pieces().map(|it| format!("wears {}", it.key()));
        let stamps = STAMPS
            .iter()
            .filter(|stamp| self.stamped(stamp.stop))
            .map(|stamp| format!("stamp {}", stamp.key));
        let lines = [HEAD.to_owned()]
            .into_iter()
            .chain(bosses)
            .chain(done)
            .chain(stamps);
        let mut lines: Vec<_> = lines.chain(worn).chain(self.unknown.clone()).collect();
        lines.push(String::new());
        lines.join("\n")
    }

    /// Adds what is written there to what is known already. Each line counts for itself, so a broken one
    /// costs nothing but itself.
    fn take(&mut self, text: &str) {
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line == HEAD {
                continue;
            }
            let (what, key) = line.split_once(' ').unwrap_or((line, ""));
            if what == "stamp"
                && let Some(stamp) = STAMPS.iter().find(|stamp| stamp.key == key)
            {
                add(&mut self.stamps, stamp.stop);
                continue;
            }
            let achieved = Achievement::ALL.into_iter().find(|it| it.facts().0 == key);
            match (what, boss_of(key), achieved) {
                ("boss", Some(boss), _) => add(&mut self.bosses, boss),
                ("done", _, Some(achievement)) => add(&mut self.done, achievement),
                ("wears", Some(boss), _) => {
                    self.worn.cape = self.worn.cape.or(Some(Wear::Cape(boss)));
                }
                ("wears", _, Some(achievement)) if HATS.contains(&achievement) => {
                    self.worn.hat = self.worn.hat.or(Some(Wear::Hat(achievement)));
                }
                _ if self.unknown.len() < MOST_UNKNOWN => add(&mut self.unknown, line.to_owned()),
                _ => {}
            }
        }
        // Whoever has written it by hand gets nothing for it.
        for wear in self.worn.pieces() {
            if !self.can_wear(wear) {
                self.worn = self.worn.without(wear);
            }
        }
    }

    fn save(&mut self) {
        let Some(place) = self.kept_in.clone() else {
            return;
        };
        // The game may be open twice, and what the other one has written since stays.
        let worn = self.worn;
        if let Ok(Some(text)) = read(&place) {
            self.take(&text);
            self.worn = worn;
        }
        write(&place, &self.write());
    }
}

fn add<T: PartialEq>(all: &mut Vec<T>, one: T) {
    if !all.contains(&one) {
        all.push(one);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn place() -> Option<PathBuf> {
    Some(crate::volume::folder()?.join("trophies.txt"))
}

/// Nothing if there is none yet. What is no text is put aside, and the next one begins anew.
#[cfg(not(target_arch = "wasm32"))]
fn read(place: &Path) -> std::io::Result<Option<String>> {
    let bytes = match std::fs::read(place) {
        Ok(bytes) => bytes,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(why) => return Err(why),
    };
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some(text)),
        Err(broken) => {
            std::fs::rename(place, place.with_extension("broken"))?;
            // What can still be read of it counts.
            Ok(Some(
                String::from_utf8_lossy(broken.as_bytes())
                    .lines()
                    .filter(|line| !line.contains(char::REPLACEMENT_CHARACTER))
                    .collect::<Vec<_>>()
                    .join("\n"),
            ))
        }
    }
}

/// First beside it and then in its place, so that a crash in between leaves the old one.
#[cfg(not(target_arch = "wasm32"))]
fn write(place: &Path, text: &str) {
    let beside = place.with_extension("new");
    let folder = place.parent().map_or(Ok(()), std::fs::create_dir_all);
    let written = folder
        .and_then(|()| std::fs::write(&beside, text))
        .and_then(|()| std::fs::rename(&beside, place));
    if let Err(why) = written {
        warn_once!("The trophies cannot be kept in {}: {why}", place.display());
    }
}

/// The name under which the browser keeps it.
#[cfg(target_arch = "wasm32")]
fn place() -> Option<PathBuf> {
    Some("snowfear-trophies".into())
}

#[cfg(target_arch = "wasm32")]
fn read(place: &Path) -> std::io::Result<Option<String>> {
    let kept = crate::legacy::store().zip(place.to_str());
    Ok(kept.and_then(|(store, key)| store.get_item(key).ok().flatten()))
}

#[cfg(target_arch = "wasm32")]
fn write(place: &Path, text: &str) {
    if let (Some(store), Some(key)) = (crate::legacy::store(), place.to_str()) {
        // A browser that keeps nothing forgets them with the page.
        let _ = store.set_item(key, text);
    }
}

/// Looks once a frame at what the player here has done in the round, and keeps it. It only reads the
/// world.
pub fn watch(
    run: Res<Run>,
    party: Res<Party>,
    extras: Res<Extras>,
    mut trophies: ResMut<Trophies>,
    mut say: MessageWriter<Say>,
    mut cues: MessageWriter<By>,
) {
    // Nobody has earned what they only tried out.
    if run.tries.is_used || extras.are_in(&party) {
        return;
    }
    let Some(person) = run.person(party.me) else {
        return;
    };
    let news = news_of(&run, &person.feats, &trophies);
    if news.is_empty() {
        return;
    }
    // Opening the case already plays its own catch.
    let cue = news.iter().any(|piece| !matches!(piece, News::Stamped(_)));
    for piece in news {
        let (speaker, line) = match piece {
            News::Stamped(stop) => {
                trophies.stamps.push(stop);
                ("STAMP", format!("{} filed under Trophies.", stop.name()))
            }
            News::Fallen(boss) => {
                trophies.bosses.push(boss);
                let line = format!(
                    "{}. You can wear the {} now.",
                    boss.title(),
                    Wear::Cape(boss).name()
                );
                ("TROPHY", line)
            }
            News::Done(achievement) => {
                trophies.done.push(achievement);
                let (_, name, takes) = achievement.facts();
                let line = match HATS.contains(&achievement) {
                    true => {
                        let hat = Wear::Hat(achievement).name();
                        format!("{name}. {takes}. You can wear this now: {hat}.")
                    }
                    false => format!("{name}. {takes}."),
                };
                ("ACHIEVED", line)
            }
        };
        say.write(Say {
            line,
            speaker: Some(speaker),
        });
    }
    if cue {
        cues.write(by(Cue::Found));
    }
    trophies.save();
}

enum News {
    Stamped(Stop),
    Fallen(BossKind),
    Done(Achievement),
}

fn news_of(run: &Run, feats: &Feats, trophies: &Trophies) -> Vec<News> {
    let mut fallen = trophies.bosses.clone();
    let mut news = Vec::new();
    if run.expedition.opened
        && let Journey::Docked(stop) = run.journey
        && !trophies.stamped(stop)
        && STAMPS.iter().any(|item| item.stop == stop)
    {
        news.push(News::Stamped(stop));
    }
    for deed in &feats.deeds {
        if !fallen.contains(&deed.boss) {
            fallen.push(deed.boss);
            news.push(News::Fallen(deed.boss));
        }
    }
    let done = Achievement::ALL
        .into_iter()
        .filter(|it| !trophies.has(*it) && it.is_done(run, feats, &fallen));
    news.extend(done.map(News::Done));
    news
}

/// Tells the others what the player here wears.
pub fn show_off(trophies: Res<Trophies>, mut party: ResMut<Party>) {
    let mine = trophies.worn.pack();
    if party.has_to_tell(mine) {
        party.tell_what_i_wear(mine);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, strangers::new_stranger, wardrobe::Skin};

    /// A file of its own for each test. It goes away with it.
    struct Kept(PathBuf);

    impl Kept {
        fn new(name: &str) -> Self {
            let folder = format!("snowfear-trophies-{name}-{}", std::process::id());
            let kept = Self(std::env::temp_dir().join(folder).join("trophies.txt"));
            std::fs::create_dir_all(kept.0.parent().unwrap()).unwrap();
            kept
        }

        fn open(&self) -> Trophies {
            Trophies::open(Some(self.0.clone()))
        }
    }

    impl Drop for Kept {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
        }
    }

    #[test]
    fn stamps_merge_across_windows_and_preserve_unfamiliar_lines() {
        let kept = Kept::new("stamps");
        let mut book = kept.open();
        book.take("stamp kiln\nstamp kiln\nstamp future\n");
        assert_eq!(book.stamps, vec![Stop::Halt]);
        book.save();
        let mut second = kept.open();
        second.stamps.push(Stop::Village);
        second.save();
        book.stamps.push(Stop::Yard);
        book.save();

        let last = kept.open();
        assert_eq!(last.stamps.len(), 3);
        for stop in [Stop::Village, Stop::Halt, Stop::Yard] {
            assert!(last.stamped(stop));
        }
        assert!(last.write().contains("stamp future\n"));
    }

    #[test]
    fn trophies_are_still_there_the_next_time() {
        let kept = Kept::new("next-time");
        let mut first = kept.open();
        assert!(first.fallen_bosses().is_empty() && first.worn() == Outfit::default());
        assert!(
            !first.wear(Some(Wear::Cape(BossKind::Vault))),
            "not earned yet"
        );
        first.bosses.push(BossKind::Vault);
        first.done.push(Achievement::Quiet);
        // The game is open a second time, and that one has beaten another one.
        let mut second = kept.open();
        assert!(first.wear(Some(Wear::Cape(BossKind::Vault))));
        second.bosses.push(BossKind::Foundry);
        second.save();
        let last = kept.open();
        assert!(
            [BossKind::Vault, BossKind::Foundry]
                .iter()
                .all(|it| last.bosses.contains(it))
        );
        assert!(last.has(Achievement::Quiet) && !last.has(Achievement::All));
    }

    #[test]
    fn a_broken_or_strange_file_loses_nothing_that_can_be_read() {
        let kept = Kept::new("broken");
        let good =
            "snowfear trophies 1\nboss vault\nboss\n\nboss moon\ndone quiet\nwears moon\nhat 7\n";
        std::fs::write(&kept.0, good).unwrap();
        let mut trophies = kept.open();
        assert_eq!(trophies.fallen_bosses(), [BossKind::Vault]);
        assert!(trophies.has(Achievement::Quiet) && trophies.worn() == Outfit::default());
        // What a newer version has written is still there after this one has.
        trophies.wear(Some(Wear::Cape(BossKind::Vault)));
        let text = std::fs::read_to_string(&kept.0).unwrap();
        assert!(
            text.contains("boss moon") && text.contains("hat 7"),
            "{text}"
        );
        assert_eq!(kept.open().worn().cape, Some(Wear::Cape(BossKind::Vault)));

        // Half of it is no text. It is put aside, and the rest counts.
        std::fs::write(&kept.0, b"boss foundry\n\xff\xfe\x00\nboss sawmill").unwrap();
        let mut trophies = kept.open();
        assert_eq!(trophies.bosses, [BossKind::Foundry, BossKind::Sawmill]);
        assert!(kept.0.with_extension("broken").exists());
        trophies.save();
        assert_eq!(kept.open().bosses, trophies.bosses);

        // Nobody can earn a coat with a pen.
        std::fs::write(&kept.0, "wears vault").unwrap();
        assert_eq!(kept.open().worn(), Outfit::default());

        // A folder can neither be read nor written like a file.
        let folder = kept.0.parent().map(Into::into);
        let mut trophies = Trophies::open(folder);
        trophies.bosses.push(BossKind::Vault);
        assert!(trophies.wear(Some(Wear::Cape(BossKind::Vault))));
    }

    #[test]
    fn everybody_who_has_helped_gets_their_own() {
        let mut run = Run::new(1, Legacy::default());
        run.seat([
            Some(Skin::Lineman),
            Some(Skin::Officer),
            Some(Skin::Miner),
            None,
        ]);
        run.journey = Journey::Docked(Stop::Skyline);
        run.on_turn_of(2, Run::note_a_hit);
        let mut boss = new_stranger(boss_breed(BossKind::Skyline), false).branch_boss(&run);
        boss.hurt(1.0, Vec2::ZERO, false, Some(0));
        boss.hurt(1.0, Vec2::ZERO, false, Some(2));
        let mut banner = Banner::default();
        honour(&mut run, &mut banner, &boss);
        let has = |who: usize| run.person(who).unwrap().has_made(Recipe::Arc);
        assert_eq!([0, 1, 2].map(has), [true, false, true]);
        let reads = |who: usize| banner.of(who).is_some_and(|it| it.title == "ARC GUN");
        assert_eq!([0, 1, 2].map(reads), [true, false, true]);
        let trophies = Trophies::default();
        let done = |who: usize, it: Achievement| {
            it.is_done(&run, &run.person(who).unwrap().feats, &trophies.bosses)
        };
        assert_eq!(
            [0, 1, 2].map(|who| done(who, Achievement::City)),
            [true, false, false]
        );
        assert_eq!(
            [0, 1, 2].map(|who| done(who, Achievement::Trophy)),
            [true, false, true]
        );
    }

    #[test]
    fn what_somebody_wears_comes_over_the_line_as_it_was() {
        let capes = BossKind::ALL.map(|boss| Some(Wear::Cape(boss)));
        for cape in capes.into_iter().chain([None]) {
            for hat in HATS.map(|it| Some(Wear::Hat(it))).into_iter().chain([None]) {
                let outfit = Outfit { cape, hat };
                assert_eq!(Outfit::unpack(outfit.pack()), outfit);
            }
        }
        // Up to here it was one number for each cape.
        let vault = Outfit::default().with(Wear::Cape(BossKind::Vault));
        assert_eq!(Outfit::unpack(8), vault);
        assert_eq!(Outfit::unpack(200), Outfit::default());
    }

    #[test]
    fn a_cape_and_something_for_the_head_go_together_and_are_kept() {
        let kept = Kept::new("both");
        let mut trophies = kept.open();
        trophies.bosses.push(BossKind::Vault);
        let (cape, antlers) = (Wear::Cape(BossKind::Vault), Wear::Hat(Achievement::Bar));
        assert!(trophies.wear(Some(cape)) && !trophies.wear(Some(antlers)));
        trophies.done.push(Achievement::Bar);
        assert!(trophies.wear(Some(antlers)));
        assert_eq!(
            kept.open().worn(),
            Outfit::default().with(cape).with(antlers)
        );
        // The same row once more takes it off.
        trophies.wear(Some(cape));
        assert_eq!(kept.open().worn(), Outfit::default().with(antlers));
        trophies.wear(None);
        assert_eq!(kept.open().worn(), Outfit::default());
    }
}
