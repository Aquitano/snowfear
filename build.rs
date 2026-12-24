//! Gives the game a number that changes with its rules. Two computers only stay in the same world if
//! theirs is the same. Also puts every drawn figure into the game that lies in `assets/figures`.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=Cargo.lock");
    let mut hash = 0xcbf2_9ce4_8422_2325;
    add(Path::new("src"), &mut hash);
    add(Path::new("Cargo.lock"), &mut hash);
    println!("cargo::rustc-env=SNOWFEAR_BUILD={hash}");
    include_figures();
}

fn include_figures() {
    // Cargo runs this again for a folder that is not there yet.
    println!("cargo::rerun-if-changed=assets/figures");
    let root = env::var("CARGO_MANIFEST_DIR").expect("cargo sets it");
    let folder = Path::new(&root).join("assets/figures");
    let notes = fs::read_to_string(folder.join("figures.json")).unwrap_or_default();
    let entries = fs::read_dir(folder);
    let mut paths: Vec<_> = entries
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    paths.sort();
    let mut list = String::from("&[");
    for path in paths {
        let name = path.file_name().and_then(|name| name.to_str());
        // Pictures that the notes do not name are only there to look at.
        let is_named = |name: &&str| notes.contains(&format!("{name:?}"));
        let Some(name) = name.filter(|name| *name == "figures.json" || is_named(name)) else {
            continue;
        };
        write!(list, "({name:?}, include_bytes!({path:?}) as &[u8]),").expect("a string grows");
    }
    list.push(']');
    let out = env::var("OUT_DIR").expect("cargo sets it");
    fs::write(Path::new(&out).join("figures.rs"), list).expect("the build folder can be written");
}

fn add(path: &Path, hash: &mut u64) {
    if path.is_dir() {
        let entries = fs::read_dir(path).expect("src can be read");
        let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            add(&path, hash);
        }
        return;
    }
    // Editors and file managers leave things of their own behind.
    let is_ours = |end| path.extension().is_some_and(|other| other == end);
    if !["rs", "wesl", "lock"].into_iter().any(is_ours) {
        return;
    }
    // Git may have changed the ends of the lines on Windows.
    let bytes = fs::read(path).expect("a source file can be read");
    for byte in bytes.into_iter().filter(|byte| *byte != b'\r') {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
    }
}
