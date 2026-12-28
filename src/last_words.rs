//! What went wrong when the game stops on its own. The window is simply gone then, and nobody could say
//! why, so it lies in `crash.txt` beside what the game remembers.

use std::{
    backtrace::Backtrace,
    fs::{self, File},
    io::Write,
    panic,
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
};

use bevy::{
    prelude::*,
    render::error_handler::{RenderErrorHandler, RenderErrorPolicy},
};

use crate::{update::Version, volume::folder};

/// The game may live on without one of its threads, so what goes wrong later is written below the first.
static HAS_WRITTEN: AtomicBool = AtomicBool::new(false);

pub fn keep() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |about| {
        note(&about.to_string());
        usual(about);
    }));
}

/// When the graphics card refuses something, Bevy closes the game like the player would, without a panic.
pub fn when_drawing_fails() -> RenderErrorHandler {
    RenderErrorHandler(|error, world, _| {
        note(&format!("drawing failed: {error:?}"));
        world.write_message(AppExit::error());
        RenderErrorPolicy::StopRendering
    })
}

fn note(about: &str) {
    if let Some(folder) = folder() {
        write(&folder, about);
    }
}

fn write(folder: &Path, about: &str) {
    let version = Version::here().map_or("a build without a version".into(), |it| it.to_string());
    let (system, trace) = (std::env::consts::OS, Backtrace::force_capture());
    let text = format!("Snowfear {version} on {system}\n{about}\n\n{trace}\n");
    // There is nobody left to tell if this fails too.
    let _ = fs::create_dir_all(folder);
    let is_first = !HAS_WRITTEN.swap(true, Ordering::Relaxed);
    let mut how = File::options();
    how.create(true)
        .write(true)
        .truncate(is_first)
        .append(!is_first);
    let _ = how
        .open(folder.join("crash.txt"))
        .and_then(|mut file| file.write_all(text.as_bytes()));
}
