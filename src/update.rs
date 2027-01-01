//! Newer versions of the game. `kit_update` finds and loads them. When the game starts it asks in the
//! background whether there is one, and loads it once the player wants it.

// A page in a browser is always the newest one.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

pub use kit_update::{FOLLOWS, Updater, Version};
#[cfg(not(target_arch = "wasm32"))]
pub use kit_update::{say_version, tidy_up, wake_up};

pub static GAME: kit_update::Game = kit_update::Game {
    name: "Snowfear",
    program: "Snowfear",
    address: "https://github.com/Aquitano/snowfear/releases/latest/download/latest.json",
    key: include_str!("../assets/update-key.txt"),
    release: option_env!("SNOWFEAR_RELEASE"),
    build: env!("SNOWFEAR_BUILD"),
};

/// The number of this release. A game made at home is no release: it has none and never asks.
pub fn here() -> Option<Version> {
    GAME.version()
}

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::keep_up;

#[cfg(not(target_arch = "wasm32"))]
mod desktop {
    use bevy::prelude::*;

    use super::Updater;
    use crate::{
        menu::{Menu, MenuKind},
        party::Party,
        run::Run,
        volume::Volume,
    };

    /// The new version starts only while the page about it is open, so never in a round.
    pub fn keep_up(
        mut updater: ResMut<Updater>,
        menu: Res<Menu>,
        run: Res<Run>,
        volume: Res<Volume>,
        mut party: ResMut<Party>,
        mut exit: MessageWriter<AppExit>,
    ) {
        let Some(new) = updater.go_on(menu.kind == Some(MenuKind::Update)) else {
            return;
        };
        // Pass on the latest settings even if this computer couldn't write them to disk.
        let legacy = party.own_legacy().map_or(run.legacy, |own| *own);
        let memory = [
            ("SNOWFEAR_LEGACY", legacy.write()),
            ("SNOWFEAR_SOUND", volume.write()),
        ];
        if updater.hand_over(new, memory) {
            exit.write(AppExit::Success);
        }
    }
}

/// `kit_update` reads what a script of the workflow writes. It runs on Linux.
#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::process::Command;

    const ZIP: &[u8] = b"as good as a zip";

    #[test]
    fn the_game_reads_what_the_workflow_writes() {
        let folder = std::env::temp_dir().join(format!("snowfear-offer-{}", std::process::id()));
        let github = folder.join(".github");
        std::fs::create_dir_all(folder.join("assets")).unwrap();
        std::fs::create_dir_all(&github).unwrap();
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/.github/offer.sh");
        std::fs::copy(script, github.join("offer.sh")).unwrap();
        for system in ["windows", "mac"] {
            std::fs::write(folder.join(format!("Snowfear-{system}.zip")), ZIP).unwrap();
        }
        let pem = Command::new("openssl")
            .args(["genpkey", "-algorithm", "ed25519"])
            .output();
        let pem = String::from_utf8(pem.unwrap().stdout).unwrap();
        let offer = |key: &str| {
            std::fs::write(folder.join("assets/update-key.txt"), key).unwrap();
            let mut offers = Command::new(github.join("offer.sh"));
            offers.args(["0.4.1", "18446744073709551615"]).arg(&folder);
            offers
                .arg("https://example.com/v0.4.1")
                .env("UPDATE_KEY", &pem);
            offers.output().unwrap().status.success()
        };
        assert!(!offer(&"0".repeat(64)), "the game has another key");
        // The command from docs/updates.md.
        std::fs::write(folder.join("key.pem"), &pem).unwrap();
        let public = "openssl pkey -in key.pem -pubout -outform DER | tail -c 32 | od -An -v -tx1 | tr -d ' \\n'";
        let public = Command::new("sh")
            .args(["-c", public])
            .current_dir(&folder)
            .output();
        let public = String::from_utf8(public.unwrap().stdout).unwrap();
        assert!(offer(&format!("{public}\n")));
        let letter = std::fs::read(folder.join("latest.json")).unwrap();
        let manifest = kit_update::open(&letter, &public).unwrap();
        assert_eq!(manifest.version, "0.4.1");
        let file = &manifest.files["mac"];
        assert_eq!(file.address, "https://example.com/v0.4.1/Snowfear-mac.zip");
        assert_eq!(file.size, ZIP.len() as u64);
        let zip = folder.join("Snowfear-mac.zip");
        let sum = Command::new("sha256sum").arg(zip).output().unwrap();
        let sum = String::from_utf8(sum.stdout).unwrap();
        assert_eq!(sum.split(' ').next(), Some(file.sha256.as_str()));
        std::fs::remove_dir_all(folder).unwrap();
    }
}
