//! The connection to the computers of the others, as the game sees it: notes go out, news come in. The
//! host has a line to each guest, and a guest has one to the host. Guests do not know each other's.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg_attr(target_arch = "wasm32", path = "link/browser_crew.rs")]
pub mod crew;
mod tunnel;

use std::{
    thread::JoinHandle,
    time::{Duration, Instant},
};

use tokio::sync::mpsc::{Receiver, UnboundedSender};

use crate::{
    controls::Deeds,
    legacy::{Legacy, Progress},
    run::SEATS,
    update::Version,
    wardrobe::Skin,
};

/// Steps until a key counts, at most.
pub const LONGEST_DELAY: u32 = 15;
/// The line of a guest to the host. The host counts its own from 1.
pub const TO_THE_HOST: usize = 0;
pub const CARD_BYTES: usize = 192;

/// A map-based Tailcat invitation, padded to a fixed wire size. Never print its secret.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Card(pub [u8; CARD_BYTES]);

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Card")
    }
}

pub const LIMIT: usize = 6;

impl Card {
    pub(super) fn new(code: &str) -> Self {
        let mut card = Self([0; CARD_BYTES]);
        card.0[..code.len()].copy_from_slice(code.as_bytes());
        card
    }

    pub(super) fn code(&self) -> anyhow::Result<&str> {
        Ok(std::str::from_utf8(&self.0)?.trim_end_matches('\0'))
    }
}

/// Stable call signs instead of sharing a login or computer name.
fn name(key: [u8; 32]) -> String {
    let names = [
        "Pine", "Snow", "Hare", "Fox", "Owl", "Wolf", "Birch", "Elk", "Pike", "Crow", "Lynx",
        "Ash", "Seal", "Oak", "Deer", "Bear",
    ];
    let [a, b, c, ..] = key;
    format!(
        "{} {:04X}",
        names[usize::from(a % 16)],
        u16::from_le_bytes([b, c])
    )
}

#[derive(Clone, Copy)]
pub enum Edit {
    Read,
    Prepare,
    Add(Card),
    Forget(usize),
}

/// How long the last words may take when the window closes.
const GOODBYE: Duration = Duration::from_millis(400);

/// Everybody begins in the same world, on the title page.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Start {
    /// The one that ends with it. The new one has the next number.
    pub session: u8,
    pub seed: u64,
    /// Every key counts this many steps after it was pressed.
    pub delay: u32,
    /// Who comes in. For somebody who has not been there that is everybody.
    pub seats: [bool; SEATS],
    /// Appearances of the crew already on the title page when somebody joins.
    pub skins: [Option<Skin>; SEATS],
    /// Where the one sits who gets this.
    pub you: usize,
    /// The shared rival history and the host's own starting skills.
    pub legacy: Legacy,
    pub guests: [Progress; SEATS - 1],
}

/// Why somebody is not there any more.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Why {
    Left,
    /// Four are there already.
    Full,
    /// Their world was another one.
    Differs,
    /// Everybody has waited too long for them.
    Silent,
    /// They have said what the game never says.
    Nonsense,
}

impl Why {
    const ALL: [Why; 5] = [
        Why::Left,
        Why::Full,
        Why::Differs,
        Why::Silent,
        Why::Nonsense,
    ];
}

/// What the computers tell each other. Whatever belongs to a session has its number, because there may
/// still be some of the last one on the way when the next one begins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// The number of the rules, and the version if it is a release.
    Build(u64, Option<Version>),
    Ping,
    Pong,
    /// Exchanged only between the host and a seated guest, outside the simulation.
    Remember,
    Card(Card),
    /// A round is running. They come in when it is over. The host says it every second, and whoever is
    /// still at the door answers with `Pong`.
    Wait,
    /// They cannot stay, and why.
    Out(Why),
    Start(Start),
    /// What the one on this seat does in their next step. How many keys of the reader the sender has
    /// in store only means something between the host and a guest.
    Keys {
        session: u8,
        seat: usize,
        deeds: Deeds,
        in_store: u32,
    },
    /// From here on every key counts so many steps later, or sooner if it is less than nothing.
    Shift {
        session: u8,
        steps: i8,
    },
    /// Nothing comes from this seat any more after what has come already. From there on every key counts
    /// so many steps earlier, if whoever has left had the slowest line.
    Left {
        session: u8,
        seat: usize,
        why: Why,
        sooner: u32,
    },
    /// What the world of the sender adds up to after this step.
    Sum {
        session: u8,
        step: u32,
        sum: u64,
    },
    /// What the one on this seat wears. Nothing but the picture depends on it.
    Wears {
        session: u8,
        seat: usize,
        wear: u8,
    },
    Bye,
}

impl Note {
    /// The session it belongs to, if it belongs to one.
    pub fn session(&self) -> Option<u8> {
        match *self {
            Note::Start(Start { session, .. })
            | Note::Keys { session, .. }
            | Note::Shift { session, .. }
            | Note::Left { session, .. }
            | Note::Sum { session, .. }
            | Note::Wears { session, .. } => Some(session),
            _ => None,
        }
    }
}

pub enum News {
    Listing(usize, String),
    Open(String),
    /// The host waits. Whoever has this code can join.
    Code(String),
    /// Somebody with the same game is at the door, and this is how long it takes to them and back.
    Here(usize, Duration, Progress),
    Note(usize, Note),
    /// A line of the host has ended, and why if it did not end by itself.
    Lost(usize, Option<String>),
    /// All of it is over, and why if it did not end by itself.
    Gone(Option<String>),
}

pub struct Link {
    out: Option<UnboundedSender<(usize, Note)>>,
    news: Receiver<News>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    /// The host ends a line with `Note::Bye`.
    pub fn send(&self, line: usize, note: Note) {
        if let Some(out) = &self.out {
            // If the other end is gone, the news say so.
            let _ = out.send((line, note));
        }
    }

    pub fn hear(&mut self) -> Option<News> {
        self.news.try_recv().ok()
    }

    /// An end with nothing behind it yet: what is sent comes out, and what goes in is heard.
    #[cfg(test)]
    pub fn loose() -> (
        Self,
        tokio::sync::mpsc::UnboundedReceiver<(usize, Note)>,
        tokio::sync::mpsc::Sender<News>,
    ) {
        let (out, notes) = tokio::sync::mpsc::unbounded_channel();
        let (tell, news) = tokio::sync::mpsc::channel(10_000);
        let link = Self {
            out: Some(out),
            news,
            thread: None,
        };
        (link, notes, tell)
    }
}

impl Drop for Link {
    /// Without a moment for the last words the other players would wait for somebody who has closed
    /// the window.
    fn drop(&mut self) {
        self.out = None;
        let Some(thread) = &self.thread else { return };
        let since = Instant::now();
        while !thread.is_finished() && since.elapsed() < GOODBYE {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
