//! Puts a new version in the place of the running one. On Windows that is one file, on a Mac the whole
//! bundle. The new one is unpacked beside the old one, and then the two change places. The old one goes
//! away once the new one has shown its title page for a while, and until then it lies in a folder beside
//! it.

use std::{
    fs::{self, File, OpenOptions},
    io::{Cursor, ErrorKind, Read, Result as Done},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use bevy::log::warn;
use zip::ZipArchive;

use super::Version;

/// The start of the name of the folder beside the game. The number of the process follows, because
/// somebody may have opened the game twice, and a number for each try.
const FOLDER: &str = ".snowfear-update-";
/// Lies in it, and is locked for as long as somebody needs the folder. The system lets go of it when
/// they end, however that happens.
const LOCK: &str = "in-use";
/// Tells the new version that there is something to clean up.
const FOLLOWS: &str = "SNOWFEAR_FOLLOWS_AN_UPDATE";
/// What the workflow puts into the zip files.
const PROGRAM: &str = if cfg!(windows) {
    "Snowfear.exe"
} else {
    "snowfear"
};
const BUNDLE: &str = "Snowfear.app";
/// Where the program lies in the bundle of a Mac.
const INSIDE: &str = "Contents/MacOS";
/// So long a virus scanner may hold on to a program that is new to it.
#[cfg(any(windows, test))]
const HELD_FOR: Duration = Duration::from_secs(5);
/// So long the new version may take to say what it is.
const ANSWERS_IN: Duration = Duration::from_secs(20);
const PAUSE: Duration = Duration::from_millis(50);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Place {
    /// The running program.
    program: PathBuf,
    /// What makes room for the new version: the bundle around the program, or the program itself.
    whole: PathBuf,
}

/// One try to replace the game, with a folder of its own. It goes away with the try, unless the old
/// version is in it by then.
pub struct Attempt {
    place: Place,
    folder: PathBuf,
    lock: Option<File>,
    is_kept: bool,
}

/// The new version is where the old one was, and has not been started yet.
pub struct Replaced(PathBuf);

impl Place {
    pub fn here() -> Done<Self> {
        Ok(Self::of(std::env::current_exe()?))
    }

    fn of(program: PathBuf) -> Self {
        let bundle = program.parent().filter(|it| it.ends_with(INSIDE));
        let bundle = bundle.and_then(|it| it.ancestors().nth(2));
        let bundle = bundle.filter(|it| it.extension().is_some_and(|end| end == "app"));
        let whole = bundle.unwrap_or(&program).to_path_buf();
        Self { whole, program }
    }

    /// Finds out whether the game can be replaced at all, before anything is loaded.
    pub fn prepare(self) -> Result<Attempt, String> {
        // Windows opens a program inside a zip file from a folder that it forgets again.
        if cfg!(windows) && is_inside(&self.program, &std::env::temp_dir()) {
            return Err("Unpack the zip file first and open the game from there.".into());
        }
        let mut number = 0;
        let folder = loop {
            let name = format!("{FOLDER}{}-{number}", std::process::id());
            let folder = self.whole.with_file_name(name);
            match fs::create_dir(&folder) {
                Err(why) if why.kind() == ErrorKind::AlreadyExists => number += 1,
                Err(why) => return Err(self.cannot_change(&why)),
                Ok(()) => break folder,
            }
        };
        let lock = File::create(folder.join(LOCK)).and_then(|lock| lock.lock().map(|()| lock));
        let problem = lock.as_ref().err().map(|why| self.cannot_change(why));
        let attempt = Attempt {
            place: self,
            folder,
            lock: lock.ok(),
            is_kept: false,
        };
        problem.map_or(Ok(attempt), Err)
    }

    fn cannot_change(&self, why: &std::io::Error) -> String {
        warn!("Nothing can be written beside {:?}: {why}", self.whole);
        // A Mac runs what comes from the internet in a place of its own until somebody moves it.
        let line = match self.is_bundle() && !self.whole.starts_with("/Applications") {
            true => "Move Snowfear to Applications first and open it from there.",
            false => "The game cannot change its own folder. Move it to another one first.",
        };
        line.into()
    }

    fn is_bundle(&self) -> bool {
        self.whole != self.program
    }
}

/// Whatever short names the way there has.
fn is_inside(program: &Path, folder: &Path) -> bool {
    let whole = |path: &Path| path.canonicalize().unwrap_or(path.into());
    program.starts_with(folder) || whole(program).starts_with(whole(folder))
}

impl Attempt {
    /// All of it: unpacks the new version, asks it what it is, and puts it in the place of the old one.
    /// Stops when nobody wants it any more.
    pub fn replace(
        mut self,
        zip: &[u8],
        version: Version,
        is_wanted: impl Fn() -> bool,
    ) -> Result<Replaced, String> {
        self.unpack(zip)?;
        // On a Mac this also finds out whether the signature of the bundle is still good.
        let says = ask_version(&self.new_program(), &is_wanted);
        if !says.as_ref().is_ok_and(|it| *it == version.to_string()) {
            warn!("Not {version}: {says:?}");
            return Err("The new version does not start here. You still have the old one.".into());
        }
        self.change_places(is_wanted)?;
        Ok(Replaced(self.place.program.clone()))
    }

    fn unpack(&self, zip: &[u8]) -> Result<(), String> {
        let unpacked = ZipArchive::new(Cursor::new(zip))
            .and_then(|mut it| it.extract(&self.folder))
            .map_err(|why| why.to_string());
        let written =
            unpacked.and_then(|()| write_down(&self.new_whole()).map_err(|why| why.to_string()));
        written.map_err(|why| {
            warn!("The new version could not be unpacked: {why}");
            "The new version could not be unpacked. Is the disk full?".into()
        })
    }

    fn change_places(&mut self, is_wanted: impl Fn() -> bool) -> Result<(), String> {
        let (new, old) = (self.new_whole(), &self.place.whole);
        let aside = self.folder.join("old.exe");
        match change_places(&new, old, &aside, is_wanted) {
            Ok(()) => {}
            Err(Lost(false)) => {
                return Err(
                    "The game could not be replaced. You still have the old version.".into(),
                );
            }
            Err(Lost(true)) => {
                // It is the only one there is, and without the lock nobody ever cleans it up.
                self.is_kept = true;
                self.lock = None;
                let _ = fs::remove_file(self.folder.join(LOCK));
                let aside = aside.display();
                return Err(format!(
                    "Move the old game back by hand. It is now here: {aside}"
                ));
            }
        }
        // The old one is in there now and still runs, so nobody lets go of it before it ends.
        self.is_kept = true;
        std::mem::forget(self.lock.take());
        if let Some(beside) = old.parent() {
            write_down_names(beside);
        }
        Ok(())
    }

    fn new_whole(&self) -> PathBuf {
        let is_bundle = self.place.is_bundle();
        self.folder.join(if is_bundle { BUNDLE } else { PROGRAM })
    }

    fn new_program(&self) -> PathBuf {
        match self.place.program.strip_prefix(&self.place.whole) {
            Ok(inside) if self.place.is_bundle() => self.new_whole().join(inside),
            _ => self.new_whole(),
        }
    }
}

impl Drop for Attempt {
    fn drop(&mut self) {
        // Windows deletes nothing that is open.
        self.lock = None;
        if !self.is_kept {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }
}

impl Replaced {
    pub fn start<'a>(
        self,
        memory: impl IntoIterator<Item = (&'a str, String)>,
    ) -> Result<(), String> {
        let mut starts = Command::new(&self.0);
        let started = starts.envs(memory).env(FOLLOWS, "1").spawn();
        started.map(drop).map_err(|why| {
            warn!("The new version is there but did not start: {why}");
            "The new version is in place. Close the game and open it again.".into()
        })
    }
}

/// What it says to `--version`, up to the first space. It has some time for that, and is ended if it
/// takes longer or if nobody wants to know any more.
fn ask_version(program: &Path, is_wanted: impl Fn() -> bool) -> Done<String> {
    let mut asks = Command::new(program);
    let mut runs = asks.arg("--version").stdout(Stdio::piped()).spawn()?;
    let since = Instant::now();
    while runs.try_wait()?.is_none() {
        if since.elapsed() > ANSWERS_IN || !is_wanted() {
            runs.kill()?;
            runs.wait()?;
            return Err(ErrorKind::TimedOut.into());
        }
        std::thread::sleep(PAUSE);
    }
    let mut says = String::new();
    if let Some(out) = runs.stdout.take() {
        out.take(1000).read_to_string(&mut says)?;
    }
    Ok(says.split(' ').next().unwrap_or_default().into())
}

/// Waits until all of it is on the disk, so that a computer that goes out has a whole game.
fn write_down(path: &Path) -> Done<()> {
    if !path.is_dir() {
        // Windows only does it for somebody who may write.
        return OpenOptions::new().write(true).open(path)?.sync_all();
    }
    for entry in fs::read_dir(path)? {
        write_down(&entry?.path())?;
    }
    write_down_names(path);
    Ok(())
}

/// Not every system can do this for a folder, and Windows needs no help with it.
fn write_down_names(folder: &Path) {
    if let Ok(folder) = File::open(folder) {
        let _ = folder.sync_all();
    }
}

/// The two have not changed places. Says whether the old one is not even back in its own.
#[derive(Debug)]
struct Lost(bool);

/// In one step, so there is a whole game at every moment.
#[cfg(unix)]
fn change_places(new: &Path, old: &Path, _: &Path, _: impl Fn() -> bool) -> Result<(), Lost> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    renameat_with(CWD, new, CWD, old, RenameFlags::EXCHANGE).map_err(|why| {
        warn!("The new version could not be put in place: {why}");
        Lost(false)
    })
}

/// Windows lets nobody write into a program that is running, but it can be moved.
#[cfg(any(windows, test))]
#[cfg_attr(unix, allow(dead_code))]
fn move_aside(
    new: &Path,
    old: &Path,
    aside: &Path,
    is_wanted: impl Fn() -> bool,
) -> Result<(), Lost> {
    let failed = |why: std::io::Error| warn!("The new version could not be put in place: {why}");
    rename(old, aside, &is_wanted).map_err(|why| {
        failed(why);
        Lost(false)
    })?;
    rename(new, old, &is_wanted).map_err(|why| {
        failed(why);
        // Whether anybody waits for it or not.
        let is_back = rename(aside, old, || true);
        if let Err(why) = &is_back {
            warn!("The old version is now at {aside:?}: {why}");
        }
        Lost(is_back.is_err())
    })
}

#[cfg(windows)]
use move_aside as change_places;

/// Tries again for a while if somebody else holds on to it.
#[cfg(any(windows, test))]
#[cfg_attr(unix, allow(dead_code))]
fn rename(from: &Path, to: &Path, is_wanted: impl Fn() -> bool) -> Done<()> {
    let since = Instant::now();
    loop {
        match fs::rename(from, to) {
            Err(why)
                if why.kind() != ErrorKind::NotFound
                    && since.elapsed() < HELD_FOR
                    && is_wanted() =>
            {
                std::thread::sleep(PAUSE);
            }
            done => return done,
        }
    }
}

/// Takes away what is left of the versions before. The last one may need a moment to end.
pub fn clean_up() {
    const TRIES: usize = 20;
    // A Mac may ask the player whether the game may look into the folder it lies in.
    if cfg!(target_os = "macos") && std::env::var_os(FOLLOWS).is_none() {
        return;
    }
    let Ok(place) = Place::here() else { return };
    let Some(beside) = place.whole.parent() else {
        return;
    };
    for _ in 0..TRIES {
        let mut left = leftovers(beside).peekable();
        if left.peek().is_none() {
            return;
        }
        for folder in left.filter(|folder| is_over(folder)) {
            let _ = fs::remove_dir_all(folder);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// Whether nobody needs the folder any more. After a day that is so in any case.
fn is_over(folder: &Path) -> bool {
    let Ok(lock) = File::open(folder.join(LOCK)) else {
        return false;
    };
    let changed = lock.metadata().and_then(|it| it.modified());
    let is_old = changed.is_ok_and(|at| at.elapsed().is_ok_and(|age| age > DAY));
    is_old || lock.try_lock().is_ok()
}

fn leftovers(beside: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = fs::read_dir(beside).into_iter().flatten().flatten();
    let is_ours = |name: &str| {
        let numbers = name.strip_prefix(FOLDER).and_then(|it| it.split_once('-'));
        let is_number = |it: &str| it.parse::<u32>().is_ok();
        numbers.is_some_and(|(process, number)| is_number(process) && is_number(number))
    };
    entries
        .filter(move |entry| entry.file_name().to_str().is_some_and(is_ours))
        .map(|entry| entry.path())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;

    /// An empty folder that goes away with the test.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str) -> Self {
            let name = format!("test-{name}-{}", std::process::id());
            // Not where Windows opens zip files.
            let folder = std::env::current_exe().unwrap().with_file_name(name);
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).unwrap();
            // The program inside learns where it is without any links on the way.
            Self(folder.canonicalize().unwrap())
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn zip_of(name: &str, content: &[u8]) -> Vec<u8> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let may_run = SimpleFileOptions::default().unix_permissions(0o755);
        zip.start_file(name, may_run).unwrap();
        zip.write_all(content).unwrap();
        zip.finish().unwrap().into_inner()
    }

    /// Where the program lies on a Windows computer or in a bundle, and what it is called in the zip.
    const HOMES: [(&str, &str); 2] = [
        (PROGRAM, PROGRAM),
        (
            "My Snowfear.app/Contents/MacOS/snowfear",
            "Snowfear.app/Contents/MacOS/snowfear",
        ),
    ];

    /// This runs in a copy of the program with the tests, which puts something else in its own place.
    #[test]
    #[ignore = "the test below starts it"]
    fn replace_the_program_that_runs_this() {
        let place = Place::here().unwrap();
        // Whoever runs all ignored tests must not lose the program with the tests.
        if !place.whole.with_file_name("may-be-replaced").exists() {
            return;
        }
        let name = HOMES[usize::from(place.is_bundle())].1;
        let mut attempt = place.prepare().unwrap();
        attempt.unpack(&zip_of(name, b"the new one")).unwrap();
        attempt.change_places(|| true).unwrap();
        // It still runs, and finds what it needs. Nobody takes the old one away before it ends.
        let (program, folder) = (attempt.place.program.clone(), attempt.folder.clone());
        assert_eq!(fs::read(program).unwrap(), b"the new one");
        drop(attempt);
        assert!(!is_over(&folder));
    }

    /// On Windows this shows whether a program can make room for another one while it runs.
    #[test]
    fn a_running_program_is_replaced_and_the_old_one_goes_away_later() {
        for (home, _) in HOMES {
            let folder = Folder::new("replace");
            let program = folder.0.join(home);
            fs::create_dir_all(program.parent().unwrap()).unwrap();
            fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
            fs::write(folder.0.join("may-be-replaced"), "").unwrap();
            fs::write(folder.0.join(".snowfear-update-notes"), "not ours").unwrap();
            let test = "update::place::tests::replace_the_program_that_runs_this";
            let mut runs = Command::new(&program);
            let ended = runs.args([test, "--exact", "--ignored"]).output().unwrap();
            assert!(ended.status.success(), "{ended:?}");
            assert_eq!(fs::read(&program).unwrap(), b"the new one", "{home}");
            let left: Vec<_> = leftovers(&folder.0).collect();
            assert_eq!(left.len(), 1, "the old one is still there");
            assert!(is_over(&left[0]), "but it runs no more");
            fs::remove_dir_all(&left[0]).unwrap();
            assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 3);
        }
    }

    #[test]
    fn the_old_one_comes_back_if_the_new_one_cannot_take_its_place() {
        let folder = Folder::new("aside");
        let [old, new, aside] = ["old", "new", "aside"].map(|name| folder.0.join(name));
        fs::write(&old, "old").unwrap();
        let there_is_no_new_one = [
            move_aside(&new, &old, &aside, || true),
            change_places(&new, &old, &aside, || true),
        ];
        for changed in there_is_no_new_one {
            assert!(matches!(changed, Err(Lost(false))));
            assert_eq!(fs::read(&old).unwrap(), b"old");
        }
        fs::write(&new, "new").unwrap();
        move_aside(&new, &old, &aside, || true).unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"new");
        assert_eq!(fs::read(&aside).unwrap(), b"old");
    }

    /// Only Windows keeps others from moving a file that somebody has open.
    #[cfg(windows)]
    #[test]
    fn a_virus_scanner_that_holds_on_to_the_new_one_costs_no_game() {
        use std::os::windows::fs::OpenOptionsExt;
        let folder = Folder::new("held");
        let game = folder.0.join(PROGRAM);
        let attempt = || {
            fs::write(&game, "old").unwrap();
            let attempt = Place::of(game.clone()).prepare().unwrap();
            fs::write(attempt.new_whole(), "new").unwrap();
            let mut holds = OpenOptions::new();
            let holds = holds.read(true).share_mode(0);
            let held = holds.open(attempt.new_whole()).unwrap();
            (attempt, held)
        };
        // It lets go after a while.
        let (mut slow, held) = attempt();
        let scans = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(1));
            drop(held);
        });
        slow.change_places(|| true).unwrap();
        scans.join().unwrap();
        assert_eq!(fs::read(&game).unwrap(), b"new");
        // It does not let go, or the player has enough.
        for is_patient in [true, false] {
            let (mut stuck, held) = attempt();
            let since = Instant::now();
            let why = stuck.change_places(|| is_patient).unwrap_err();
            assert!(why.contains("still have the old version"), "{why}");
            assert_eq!(since.elapsed() >= HELD_FOR, is_patient);
            assert_eq!(fs::read(&game).unwrap(), b"old");
            drop(held);
        }
        // Meanwhile something else has taken the place, so there is no way back either.
        let (mut lost, held) = attempt();
        let place = game.clone();
        let takes = std::thread::spawn(move || {
            while fs::create_dir(&place).is_err() {
                std::thread::yield_now();
            }
            fs::write(place.join("something"), "").unwrap();
        });
        let why = lost.change_places(|| true).unwrap_err();
        takes.join().unwrap();
        drop(held);
        let (_, aside) = why.split_once("now here: ").unwrap();
        drop(lost);
        assert_eq!(fs::read(aside).unwrap(), b"old");
        assert!(
            !is_over(Path::new(aside).parent().unwrap()),
            "nobody cleans it up"
        );
    }

    #[test]
    fn a_mac_is_replaced_as_a_whole_and_told_to_move() {
        let of = |path: &str| Place::of(path.into());
        let place = of("/private/AppTranslocation/7/d/Snowfear.app/Contents/MacOS/snowfear");
        assert!(place.whole.ends_with("d/Snowfear.app"));
        let why = place.prepare().err().unwrap();
        assert!(why.contains("to Applications"), "{why}");
        let place = of("/nowhere/Snowfear.app/snowfear");
        assert_eq!(place.whole, place.program, "only looks like a bundle");
        let why = place.prepare().err().unwrap();
        assert!(why.contains("another one"), "{why}");
    }

    #[test]
    fn a_game_that_windows_has_opened_from_the_zip_file_is_told_to_unpack_it() {
        let temp = std::env::temp_dir();
        assert!(is_inside(
            &temp.join("Temp1_Snowfear-windows.zip/Snowfear.exe"),
            &temp
        ));
        assert!(!is_inside(&std::env::current_exe().unwrap(), &temp));
        if cfg!(windows) {
            let program = temp.join(PROGRAM);
            fs::write(&program, "").unwrap();
            let why = Place::of(program.clone()).prepare().err().unwrap();
            fs::remove_file(program).unwrap();
            assert!(why.contains("Unpack the zip file"), "{why}");
        }
    }

    #[test]
    fn every_try_has_a_folder_that_goes_away_when_nobody_needs_it() {
        let folder = Folder::new("tries");
        let prepare = || Place::of(folder.0.join(PROGRAM)).prepare().unwrap();
        let (one, two) = (prepare(), prepare());
        assert_ne!(one.folder, two.folder);
        assert!(!is_over(&one.folder) && !is_over(&two.folder), "both run");
        let first = one.folder.clone();
        drop(one);
        assert!(!first.exists() && two.folder.exists());
        // After a day it does not count that somebody holds on to it.
        let long_ago = std::time::SystemTime::now() - 2 * DAY;
        two.lock.as_ref().unwrap().set_modified(long_ago).unwrap();
        assert!(is_over(&two.folder));
    }

    /// Only here can a few words be a program.
    #[cfg(unix)]
    #[test]
    fn a_new_version_has_to_start_and_be_the_promised_one() {
        let folder = Folder::new("starts");
        let program = folder.0.join(PROGRAM);
        let version = Version::read("0.4.1").unwrap();
        let replace = |zip: &[u8], is_wanted: bool| {
            fs::write(&program, "old").unwrap();
            let attempt = Place::of(program.clone()).prepare().unwrap();
            attempt.replace(zip, version, || is_wanted)
        };
        let script = |says: &str| {
            let marks = folder.0.join("started");
            let says = format!(
                "#!/bin/sh\n[ \"$1\" ] && {says} || echo $SNOWFEAR_LEGACY > '{}'\n",
                marks.display()
            );
            zip_of(PROGRAM, says.as_bytes())
        };
        let since = Instant::now();
        for (bad, is_wanted) in [
            (script("echo 0.4.0 77"), true),
            (zip_of(PROGRAM, b"no program"), true),
            (zip_of("other", b""), true),
            (b"no zip".to_vec(), true),
            // The player leaves the page while it does not answer.
            (script("exec sleep 60"), false),
        ] {
            assert!(replace(&bad, is_wanted).is_err());
            assert_eq!(fs::read(&program).unwrap(), b"old");
            assert_eq!(leftovers(&folder.0).count(), 0, "it leaves nothing behind");
        }
        assert!(since.elapsed() < ANSWERS_IN);
        let new = replace(&script("echo 0.4.1 77"), true).unwrap();
        assert_ne!(fs::read(&program).unwrap(), b"old");
        assert_eq!(leftovers(&folder.0).count(), 1, "the old one");
        new.start([("SNOWFEAR_LEGACY", "1 2 3".into())]).unwrap();
        for _ in 0..100 {
            std::thread::sleep(Duration::from_millis(20));
            if fs::read(folder.0.join("started")).is_ok_and(|it| it == b"1 2 3\n") {
                return;
            }
        }
        panic!("the new one has not started with what the old one remembers");
    }
}
