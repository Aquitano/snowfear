//! Puts the drawn figures, the icons and the recorded sounds into the game.

use std::{
    env,
    fmt::Write,
    fs,
    path::{Path, PathBuf},
};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    include_folder("figures", "figures.json");
    include_folder("figures/strangers", "strangers.json");
    include_folder("icons", "icons.json");
    include_folder("sound", "list.json");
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
