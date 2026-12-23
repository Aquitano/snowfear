//! The connection to the computer of the other player, as the game sees it: notes go out, news come in.

#[cfg(not(target_arch = "wasm32"))]
mod tunnel;

use std::{
    thread::JoinHandle,
    time::{Duration, Instant},
};

#[cfg(any(test, target_arch = "wasm32"))]
use tokio::sync::mpsc;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::controls::Input;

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
        input: Input,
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
    #[cfg(target_arch = "wasm32")]
    pub fn host(_seed: u64) -> Self {
        Self::nowhere()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn join(_code: String) -> Self {
        Self::nowhere()
    }

    /// From a browser tailcat has no straight way to another computer.
    #[cfg(target_arch = "wasm32")]
    fn nowhere() -> Self {
        let (link, _, tell) = Self::loose();
        let why = "Two can play in the desktop version, not in a browser.";
        let _ = tell.send(News::Gone(Some(why.into())));
        link
    }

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
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn loose() -> (Self, UnboundedReceiver<Note>, UnboundedSender<News>) {
        let (out, notes) = mpsc::unbounded_channel();
        let (tell, news) = mpsc::unbounded_channel();
        let link = Self {
            out: Some(out),
            news,
            thread: None,
        };
        (link, notes, tell)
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
