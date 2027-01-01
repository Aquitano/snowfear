//! Puts the drawn figures, the icons and the recorded sounds into the game.

use std::{
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    include_folder("figures", "figures.json");
    include_folder("figures/strangers", "strangers.json");
    include_folder("figures/wears", "wears.json");
    include_folder("icons", "icons.json");
    include_folder("sound", "list.json");
    number_the_rules();
    name_the_last_release();
}

/// For the title page of a game that was built at home. Without git or tags it says nothing there.
fn name_the_last_release() {
    let mut git = Command::new("git");
    let said = git.args(["describe", "--tags", "--abbrev=0", "--match", "v[0-9]*"]);
    let said = said.output().ok().filter(|said| said.status.success());
    let tag = said.and_then(|said| String::from_utf8(said.stdout).ok());
    if let Some(number) = tag.as_deref().and_then(|tag| tag.trim().strip_prefix('v')) {
        println!("cargo::rustc-env=SNOWFEAR_AFTER={number}");
    }
}

/// Gives the game a number that changes with its rules. Two computers only stay in the same world if
/// theirs is the same. What comes from other repositories counts as well, because `Cargo.lock` has its version.
fn number_the_rules() {
    let mut hash = 0xcbf2_9ce4_8422_2325;
    for path in ["src", "assets", "Cargo.lock"] {
        println!("cargo::rerun-if-changed={path}");
        let mut paths = match Path::new(path).is_dir() {
            true => files_in(Path::new(path)),
            false => vec![path.into()],
        };
        paths.sort();
        // Editors and file managers leave things of their own behind.
        let is_ours = |path: &PathBuf| {
            let end = path.extension().and_then(|end| end.to_str());
            matches!(end, Some("rs" | "wesl" | "json" | "lock"))
        };
        for path in paths.iter().filter(|path| is_ours(path)) {
            // Git may have changed the ends of the lines on Windows.
            let bytes = fs::read(path).expect("a source file can be read");
            for byte in bytes.into_iter().filter(|byte| *byte != b'\r') {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    // With the page for trying things out the pages have other rows.
    if env::var_os("CARGO_FEATURE_DEBUG").is_some() {
        hash ^= 1;
    }
    println!("cargo::rustc-env=SNOWFEAR_BUILD={hash}");
}

/// Everything in this folder of `assets` that its notes name, and the notes.
fn include_folder(name: &str, notes_name: &str) {
    // Cargo runs this again for a folder that is not there yet.
    println!("cargo::rerun-if-changed=assets/{name}");
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets it");
    let folder = Path::new(&root).join("assets").join(name);
    let notes = fs::read_to_string(folder.join(notes_name)).unwrap_or_default();
    let mut paths = files_in(&folder);
    paths.sort();
    let mut list = String::from("&[");
    for path in paths {
        let file = path.strip_prefix(&folder).ok().and_then(Path::to_str);
        let file = file.map(|file| file.replace('\\', "/"));
        // Files that the notes do not name are only there to look at.
        let is_named = |name: &String| notes.contains(&format!("{name:?}"));
        let Some(file) = file.filter(|name| *name == notes_name || is_named(name)) else {
            continue;
        };
        write!(list, "({file:?}, include_bytes!({path:?}) as &[u8]),").expect("a string grows");
    }
    list.push(']');
    let out = env::var("OUT_DIR").expect("cargo sets it");
    let last = folder.file_name().and_then(|name| name.to_str());
    let last = last.expect("the folder has a name");
    fs::write(Path::new(&out).join(format!("{last}.rs")), list)
        .expect("the build folder can be written");
}

/// Also those in the folders inside. Empty if the folder is not there.
fn files_in(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    entries
        .map(|entry| entry.path())
        .flat_map(|path| match path.is_dir() {
            true => files_in(&path),
            false => vec![path],
        })
        .collect()
}
