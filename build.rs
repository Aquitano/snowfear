//! Gives the game a number that changes with its rules. Two computers only stay in the same world if
//! theirs is the same.

use std::{fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=src");
    println!("cargo::rerun-if-changed=Cargo.lock");
    let mut hash = 0xcbf2_9ce4_8422_2325;
    add(Path::new("src"), &mut hash);
    add(Path::new("Cargo.lock"), &mut hash);
    println!("cargo::rustc-env=SNOWFEAR_BUILD={hash}");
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
