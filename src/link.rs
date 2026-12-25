//! The connection to the computer of the other player, as the game sees it: notes go out, news come in.

// In a browser there is nobody at the other end.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

#[cfg(not(target_arch = "wasm32"))]
mod tunnel;

use std::{
    thread::JoinHandle,
    time::{Duration, Instant},
};

use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::controls::Deeds;

/// Steps until a key counts, at most.
pub const LONGEST_DELAY: u32 = 15;
/// How long the last words may take when the window closes.
const GOODBYE: Duration = Duration::from_millis(400);

/// What the two computers tell each other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    Build(u64),
    Ping,
    Pong,
    /// Both begin in the same world, and every key counts this many steps after it was pressed.
    Start {
        seed: u64,
        delay: u32,
    },
    /// What the sender does in their next step, and how many of ours they have in store.
    Keys {
        deeds: Deeds,
        in_store: u32,
    },
    /// What the world of the sender adds up to after this step.
    Sum {
        step: u32,
        sum: u64,
    },
    Bye,
}

pub enum News {
    /// The host waits. Whoever has this code can join.
    Code(String),
    Note(Note),
    /// It is over, and why if it did not end by itself.
    Gone(Option<String>),
}

pub struct Link {
    out: Option<UnboundedSender<Note>>,
    news: UnboundedReceiver<News>,
    thread: Option<JoinHandle<()>>,
}

impl Link {
    pub fn send(&self, note: Note) {
        if let Some(out) = &self.out {
            // If the other end is gone, the news say so.
            let _ = out.send(note);
        }
    }

    pub fn hear(&mut self) -> Option<News> {
        self.news.try_recv().ok()
    }

    /// An end with nothing behind it yet: what is sent comes out, and what goes in is heard.
    #[cfg(test)]
    pub fn loose() -> (Self, UnboundedReceiver<Note>, UnboundedSender<News>) {
        use tokio::sync::mpsc::unbounded_channel;
        let (out, notes) = unbounded_channel();
        let (tell, news) = unbounded_channel();
        let link = Self {
            out: Some(out),
            news,
            thread: None,
        };
        (link, notes, tell)
    }
}

/// The title offers neither of the two in a browser.
#[cfg(target_arch = "wasm32")]
impl Link {
    pub fn host(_: u64) -> Self {
        unreachable!("nobody can call from a browser")
    }

    pub fn join(_: String) -> Self {
        unreachable!("nobody can join from a browser")
    }
}

impl Drop for Link {
    /// Without a moment for the last words the other player would wait for somebody who has closed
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
