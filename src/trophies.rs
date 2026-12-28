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
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
            Achievement::Bar => ("bar", "By hand", "A boss by hand, without a shot"),
            Achievement::Freezing => ("freezing", "Cold blood", "A boss with your warmth under 25"),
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

/// Something to wear. Each boss has left one, and it changes nothing but the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Wear(pub BossKind);

impl Wear {
    pub fn name(self) -> &'static str {
        match self.0 {
            BossKind::Foundry => "Cinder coat",
            BossKind::Sawmill => "Resin coat",
            BossKind::Observatory => "Midnight coat",
            BossKind::Breakwater => "Harbour coat",
            BossKind::Flooded => "Drowned coat",
            BossKind::Skyline => "Neon coat",
            BossKind::Crevasse => "Glacier coat",
            BossKind::Vault => "Quarantine coat",
        }
    }

    /// Where the boss is that has it, short enough for the page.
    pub fn lair(self) -> &'static str {
        match self.0 {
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

    /// Over the colour that the rules give whoever wears it. None is over 1, or it would look like a hit.
    pub fn over(self, color: Color) -> Color {
        let [red, green, blue] = match self.0 {
            BossKind::Foundry => [1.0, 0.56, 0.4],
            BossKind::Sawmill => [1.0, 0.82, 0.42],
            BossKind::Observatory => [0.62, 0.6, 1.0],
            BossKind::Breakwater => [0.5, 0.8, 1.0],
            BossKind::Flooded => [0.5, 0.95, 0.72],
            BossKind::Skyline => [1.0, 0.52, 0.94],
            BossKind::Crevasse => [0.66, 0.95, 1.0],
            BossKind::Vault => [0.78, 1.0, 0.36],
        };
        let under = color.to_srgba();
        Color::srgba(
            under.red * red,
            under.green * green,
            under.blue * blue,
            under.alpha,
        )
    }

    /// For the way to another computer. 0 is what they came in.
    pub fn pack(wear: Option<Self>) -> u8 {
        let place = wear.and_then(|it| BossKind::ALL.iter().position(|boss| *boss == it.0));
        place.map_or(0, |place| place as u8 + 1)
    }

    /// Anything unknown is what they came in.
    pub fn unpack(number: u8) -> Option<Self> {
        let place = usize::from(number).checked_sub(1)?;
        BossKind::ALL.get(place).copied().map(Self)
    }
}

fn key_of(boss: BossKind) -> String {
    format!("{boss:?}").to_lowercase()
}

fn boss_of(key: &str) -> Option<BossKind> {
    BossKind::ALL.into_iter().find(|boss| key_of(*boss) == key)
}

/// What the player at this computer has earned in all rounds.
#[derive(Resource, Default, Debug)]
pub struct Trophies {
    bosses: Vec<BossKind>,
    done: Vec<Achievement>,
    /// A stamp from each district case the crew has opened.
    stamps: Vec<Stop>,
    worn: Option<Wear>,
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

    pub fn can_wear(&self, wear: Option<Wear>) -> bool {
        wear.is_none_or(|wear| self.bosses.contains(&wear.0))
    }

    pub fn worn(&self) -> Option<Wear> {
        self.worn
    }

    /// Says whether they have it.
    pub fn wear(&mut self, wear: Option<Wear>) -> bool {
        let can = self.can_wear(wear);
        if can && self.worn != wear {
            self.worn = wear;
            self.save();
        }
        can
    }

    /// Somebody who has beaten these and wears what the last one has left.
    #[cfg(test)]
    pub fn with(bosses: &[BossKind]) -> Self {
        Self {
            bosses: bosses.to_vec(),
            worn: bosses.last().copied().map(Wear),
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
        let bosses = self.bosses.iter().map(|it| format!("boss {}", key_of(*it)));
        let done = self.done.iter().map(|it| format!("done {}", it.facts().0));
        let worn = self.worn.iter().map(|it| format!("wears {}", key_of(it.0)));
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
                ("wears", Some(boss), _) => self.worn = self.worn.or(Some(Wear(boss))),
                _ if self.unknown.len() < MOST_UNKNOWN => add(&mut self.unknown, line.to_owned()),
                _ => {}
            }
        }
        // Whoever has written it by hand gets nothing for it.
        self.worn = self.worn.filter(|wear| self.bosses.contains(&wear.0));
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
                    Wear(boss).name()
                );
                ("TROPHY", line)
            }
            News::Done(achievement) => {
                trophies.done.push(achievement);
                let (_, name, takes) = achievement.facts();
                ("ACHIEVED", format!("{name}. {takes}."))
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
    let mine = Wear::pack(trophies.worn);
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
        assert!(first.fallen_bosses().is_empty() && first.worn().is_none());
        assert!(!first.wear(Some(Wear(BossKind::Vault))), "not earned yet");
        first.bosses.push(BossKind::Vault);
        first.done.push(Achievement::Quiet);
        // The game is open a second time, and that one has beaten another one.
        let mut second = kept.open();
        assert!(first.wear(Some(Wear(BossKind::Vault))));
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
        assert!(trophies.has(Achievement::Quiet) && trophies.worn().is_none());
        // What a newer version has written is still there after this one has.
        trophies.wear(Some(Wear(BossKind::Vault)));
        let text = std::fs::read_to_string(&kept.0).unwrap();
        assert!(
            text.contains("boss moon") && text.contains("hat 7"),
            "{text}"
        );
        assert_eq!(kept.open().worn(), Some(Wear(BossKind::Vault)));

        // Half of it is no text. It is put aside, and the rest counts.
        std::fs::write(&kept.0, b"boss foundry\n\xff\xfe\x00\nboss sawmill").unwrap();
        let mut trophies = kept.open();
        assert_eq!(trophies.bosses, [BossKind::Foundry, BossKind::Sawmill]);
        assert!(kept.0.with_extension("broken").exists());
        trophies.save();
        assert_eq!(kept.open().bosses, trophies.bosses);

        // Nobody can earn a coat with a pen.
        std::fs::write(&kept.0, "wears vault").unwrap();
        assert_eq!(kept.open().worn(), None);

        // A folder can neither be read nor written like a file.
        let folder = kept.0.parent().map(Into::into);
        let mut trophies = Trophies::open(folder);
        trophies.bosses.push(BossKind::Vault);
        assert!(trophies.wear(Some(Wear(BossKind::Vault))));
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
        for wear in BossKind::ALL
            .map(|boss| Some(Wear(boss)))
            .into_iter()
            .chain([None])
        {
            assert_eq!(Wear::unpack(Wear::pack(wear)), wear);
        }
        assert_eq!(Wear::unpack(200), None);
    }
}
