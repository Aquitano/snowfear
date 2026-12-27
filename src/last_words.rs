//! What went wrong when the game stops on its own. The window is simply gone then, and nobody could say
//! why, so it lies in `crash.txt` beside what the game remembers.

use std::{backtrace::Backtrace, fs, panic, path::Path, sync::Once};

use crate::{update::Version, volume::folder};

/// Only the first thing that goes wrong counts, since the others often follow from it.
static FIRST: Once = Once::new();

pub fn keep() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |about| {
        FIRST.call_once(|| {
            if let Some(folder) = folder() {
                write(&folder, &about.to_string());
            }
        });
        usual(about);
    }));
}

fn write(folder: &Path, about: &str) {
    let version = Version::here().map_or("a build without a version".into(), |it| it.to_string());
    let (system, trace) = (std::env::consts::OS, Backtrace::force_capture());
    let text = format!("Snowfear {version} on {system}\n{about}\n\n{trace}\n");
    // There is nobody left to tell if this fails too.
    let _ = fs::create_dir_all(folder).and_then(|()| fs::write(folder.join("crash.txt"), text));
}
