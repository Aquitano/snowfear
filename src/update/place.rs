//! Puts a new version in the place of the running one. On Windows that is one file, on a Mac the whole
//! bundle. The new one is unpacked beside the old one, and then the two change places. The old one goes
//! away at the next start, because Windows deletes no program that is still running.

use std::{
    fs,
    io::{Cursor, Result as Done},
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use bevy::log::warn;
use zip::ZipArchive;

use super::Version;

/// The start of the name of the folder beside the game. The number of the process follows, because
/// somebody may have opened the game twice.
const FOLDER: &str = ".snowfear-update-";
/// What the workflow puts into the zip files.
const PROGRAM: &str = if cfg!(windows) {
    "Snowfear.exe"
} else {
    "snowfear"
};
const BUNDLE: &str = "Snowfear.app";
/// Where the program lies in the bundle of a Mac.
const INSIDE: &str = "Contents/MacOS";

pub struct Place {
    /// The running program.
    program: PathBuf,
    /// What makes room for the new version: the bundle around the program, or the program itself.
    whole: PathBuf,
    folder: PathBuf,
}

/// The new version lies beside the old one and has shown that it starts.
pub struct Unpacked(Place);

impl Place {
    pub fn here() -> Done<Self> {
        Ok(Self::of(std::env::current_exe()?))
    }

    fn of(program: PathBuf) -> Self {
        let bundle = program.parent().filter(|it| it.ends_with(INSIDE));
        let bundle = bundle.and_then(|it| it.ancestors().nth(2));
        let bundle = bundle.filter(|it| it.extension().is_some_and(|end| end == "app"));
        let whole = bundle.unwrap_or(&program).to_path_buf();
        let folder = format!("{FOLDER}{}", std::process::id());
        Self {
            folder: whole.with_file_name(folder),
            whole,
            program,
        }
    }

    /// Finds out whether the game can be replaced at all, before anything is loaded.
    pub fn prepare(&self) -> Result<(), String> {
        self.forget();
        fs::create_dir(&self.folder).map_err(|why| {
            warn!("Nothing can be written beside {:?}: {why}", self.whole);
            // A Mac runs what comes from the internet in a place of its own until somebody moves it.
            let line = match self.is_bundle() && !self.whole.starts_with("/Applications") {
                true => "Move Snowfear to Applications first and open it from there.",
                false => "The game cannot change its own folder. Move it to another one first.",
            };
            line.into()
        })
    }

    pub fn unpack(self, zip: &[u8], version: Version) -> Result<Unpacked, String> {
        let unpacked =
            ZipArchive::new(Cursor::new(zip)).and_then(|mut it| it.extract(&self.folder));
        if let Err(why) = unpacked {
            warn!("The new version could not be unpacked: {why}");
            self.forget();
            return Err("The new version could not be unpacked. Is the disk full?".into());
        }
        // On a Mac this also finds out whether the signature of the bundle is still good.
        let says = Command::new(self.new_program()).arg("--version").output();
        let says = says.map(|it| String::from_utf8_lossy(&it.stdout).into_owned());
        let promised = version.to_string();
        if !says
            .as_ref()
            .is_ok_and(|it| it.split(' ').next() == Some(&promised))
        {
            warn!("Not {promised}: {says:?}");
            self.forget();
            return Err("The new version does not start here. You still have the old one.".into());
        }
        Ok(Unpacked(self))
    }

    pub fn forget(&self) {
        // Nothing may be there.
        let _ = fs::remove_dir_all(&self.folder);
    }

    fn is_bundle(&self) -> bool {
        self.whole != self.program
    }

    fn new_whole(&self) -> PathBuf {
        let name = if self.is_bundle() { BUNDLE } else { PROGRAM };
        self.folder.join(name)
    }

    fn new_program(&self) -> PathBuf {
        match self.program.strip_prefix(&self.whole) {
            Ok(inside) if self.is_bundle() => self.new_whole().join(inside),
            _ => self.new_whole(),
        }
    }
}

impl Unpacked {
    /// Puts it in its place and starts it. If that fails the old one is where it was.
    pub fn take_over<'a>(
        self,
        memory: impl IntoIterator<Item = (&'a str, String)>,
    ) -> Result<(), String> {
        let Self(place) = self;
        if let Err(why) = change_places(&place.new_whole(), &place.whole, &place.folder) {
            warn!("The new version could not be put in place: {why}");
            // If even the old one could not go back, it is the only one there is.
            if place.whole.exists() {
                place.forget();
            }
            return Err("The game could not be replaced. You still have the old version.".into());
        }
        let started = Command::new(&place.program).envs(memory).spawn();
        started.map(drop).map_err(|why| {
            warn!("The new version is there but did not start: {why}");
            "The new version is in place. Close the game and open it again.".into()
        })
    }
}

/// In one step, so there is a whole game at every moment.
#[cfg(unix)]
fn change_places(new: &Path, old: &Path, _: &Path) -> Done<()> {
    use rustix::fs::{CWD, RenameFlags, renameat_with};
    Ok(renameat_with(CWD, new, CWD, old, RenameFlags::EXCHANGE)?)
}

/// Windows lets nobody write into a program that is running, but it can be moved.
#[cfg(any(windows, test))]
#[cfg_attr(unix, allow(dead_code))]
fn move_aside(new: &Path, old: &Path, folder: &Path) -> Done<()> {
    let aside = folder.join("old.exe");
    fs::rename(old, &aside)?;
    fs::rename(new, old).inspect_err(|_| {
        if let Err(why) = fs::rename(&aside, old) {
            warn!("The old version is now at {aside:?}: {why}");
        }
    })
}

#[cfg(windows)]
use move_aside as change_places;

/// Takes away what the version before this one has left. That one may need a moment to end.
pub fn clean_up() {
    const TRIES: usize = 20;
    let Ok(place) = Place::here() else { return };
    let Some(beside) = place.whole.parent() else {
        return;
    };
    for _ in 0..TRIES {
        // The player may already be at the next one.
        let left = leftovers(beside).filter(|folder| *folder != place.folder);
        let left: Vec<PathBuf> = left.collect();
        if left.iter().all(|folder| fs::remove_dir_all(folder).is_ok()) {
            return;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn leftovers(beside: &Path) -> impl Iterator<Item = PathBuf> {
    let entries = fs::read_dir(beside).into_iter().flatten().flatten();
    let is_ours = |name: &str| {
        let number = name.strip_prefix(FOLDER);
        number.is_some_and(|it| it.parse::<u32>().is_ok())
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
            let name = format!("snowfear-{name}-{}", std::process::id());
            let folder = std::env::temp_dir().join(name);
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
        if !place.folder.with_file_name("may-be-replaced").exists() {
            return;
        }
        place.prepare().unwrap();
        let name = HOMES[usize::from(place.is_bundle())].1;
        let mut zip = ZipArchive::new(Cursor::new(zip_of(name, b"the new one"))).unwrap();
        zip.extract(&place.folder).unwrap();
        change_places(&place.new_whole(), &place.whole, &place.folder).unwrap();
        // It still runs, and finds what it needs.
        assert_eq!(fs::read(&place.program).unwrap(), b"the new one");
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
            fs::remove_dir_all(&left[0]).unwrap();
            assert_eq!(fs::read_dir(&folder.0).unwrap().count(), 3);
        }
    }

    #[test]
    fn the_old_one_comes_back_if_the_new_one_cannot_take_its_place() {
        let folder = Folder::new("aside");
        let (old, new) = (folder.0.join("old"), folder.0.join("new"));
        fs::write(&old, "old").unwrap();
        for change in [move_aside, change_places] {
            assert!(
                change(&new, &old, &folder.0).is_err(),
                "there is no new one"
            );
            assert_eq!(fs::read(&old).unwrap(), b"old");
        }
        fs::write(&new, "new").unwrap();
        move_aside(&new, &old, &folder.0).unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"new");
    }

    #[test]
    fn a_mac_is_replaced_as_a_whole_and_told_to_move() {
        let place =
            Place::of("/private/AppTranslocation/7/d/Snowfear.app/Contents/MacOS/snowfear".into());
        assert!(place.whole.ends_with("d/Snowfear.app"));
        assert!(
            place
                .new_program()
                .ends_with("Snowfear.app/Contents/MacOS/snowfear")
        );
        assert!(place.prepare().unwrap_err().contains("to Applications"));
        let place = Place::of("/nowhere/Snowfear.app/snowfear".into());
        assert_eq!(place.whole, place.program, "only looks like a bundle");
        assert!(place.prepare().unwrap_err().contains("another one"));
    }

    /// Only here can a few words be a program.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_new_version_has_to_start_and_be_the_promised_one() {
        let folder = Folder::new("starts");
        let program = folder.0.join(PROGRAM);
        let version = Version::read("0.4.1").unwrap();
        let unpack = |zip: &[u8]| {
            fs::write(&program, "old").unwrap();
            let place = Place::of(program.clone());
            place.prepare().unwrap();
            place.unpack(zip, version)
        };
        let script = |says: &str| {
            let marks = folder.0.join("started");
            let says = format!(
                "#!/bin/sh\n[ \"$1\" ] && echo {says} || echo $SNOWFEAR_LEGACY > {}\n",
                marks.display()
            );
            zip_of(PROGRAM, says.as_bytes())
        };
        for bad in [
            script("0.4.0 77"),
            zip_of(PROGRAM, b"no program"),
            zip_of("other", b""),
            b"no zip".to_vec(),
        ] {
            assert!(unpack(&bad).is_err());
            assert_eq!(fs::read(&program).unwrap(), b"old");
            assert_eq!(leftovers(&folder.0).count(), 0, "it leaves nothing behind");
        }
        let new = unpack(&script("0.4.1 77")).unwrap();
        assert_eq!(
            fs::read(&program).unwrap(),
            b"old",
            "nobody has asked for it yet"
        );
        new.take_over([("SNOWFEAR_LEGACY", "1 2 3".into())])
            .unwrap();
        for _ in 0..100 {
            std::thread::sleep(Duration::from_millis(20));
            if fs::read(folder.0.join("started")).is_ok_and(|it| it == b"1 2 3\n") {
                return;
            }
        }
        panic!("the new one has not started with what the old one remembers");
    }
}
