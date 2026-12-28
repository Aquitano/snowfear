//! Local menu state. Pair only the host and seated guests who both asked on this connection.
use std::{
    collections::HashMap,
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering},
    },
};

use super::{Choice, Contact, Link, Menu, MenuKind, News, Note, Party, Progress, TO_THE_HOST};
use crate::link::{
    Card,
    crew::{self, Book, Edit, LIMIT},
};

#[derive(Default)]
struct Pair {
    asked_here: bool,
    asked_there: bool,
    sent: bool,
    received: bool,
}

struct Work {
    change: Edit,
    job: tokio::sync::oneshot::Receiver<anyhow::Result<Option<Book>>>,
}

#[derive(Default)]
pub struct Crew {
    pub private: bool,
    status: Option<Arc<AtomicU8>>,
    pairs: HashMap<usize, Pair>,
    pending: Vec<Card>,
    book: Option<Book>,
    work: Option<Work>,
    browsing: Option<Link>,
    names: Vec<String>,
    labels: Vec<String>,
}

impl Crew {
    fn ask(&mut self, link: &Link, line: usize) {
        let pair = self.pairs.entry(line).or_default();
        if !pair.asked_here {
            pair.asked_here = true;
            link.send(line, Note::Remember);
        }
    }

    pub(super) fn disconnected(&mut self, line: usize) {
        self.pairs.remove(&line);
    }

    pub fn rows(&self, forget: bool) -> &'static [Choice] {
        use Choice::*;
        const BOARD: &[Choice] = &[
            Contact(5),
            Contact(4),
            Contact(3),
            Contact(2),
            Contact(1),
            Contact(0),
            OpenCrew,
            Refresh,
            Manage,
            Back,
        ];
        const REMOVE: &[Choice] = &[
            Contact(5),
            Contact(4),
            Contact(3),
            Contact(2),
            Contact(1),
            Contact(0),
            Back,
        ];
        if self.names.is_empty() {
            return &[Back];
        }
        let rows = if forget { REMOVE } else { BOARD };
        &rows[LIMIT - self.names.len()..]
    }

    pub fn label(&self, index: usize, forget: bool) -> &str {
        if forget {
            &self.names[index]
        } else {
            &self.labels[index]
        }
    }

    fn edit(&mut self, change: Edit) {
        let previous = match change {
            Edit::Read | Edit::Prepare => None,
            Edit::Add(_) | Edit::Forget(_) => self.book.clone(),
        };
        let (send, job) = tokio::sync::oneshot::channel();
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            let _ = send.send(crew::edit(change, previous.as_ref()));
        });
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let _ = send.send(crew::edit(change, previous.as_ref()).await);
        });
        self.work = Some(Work { change, job });
    }

    fn finish(
        &mut self,
        change: Edit,
        result: Option<anyhow::Result<Option<Book>>>,
        news: &mut String,
        on_board: bool,
    ) {
        let Some(Ok(book)) = result else {
            self.pending.clear();
            // Consent from the other side still belongs to this line. Let the player retry
            // after a storage failure without making both sides leave the lobby.
            for pair in self.pairs.values_mut() {
                pair.asked_here = false;
                pair.received = false;
                pair.sent = false;
            }
            *news = match change {
                Edit::Add(_) if self.names.len() == LIMIT => "Crew full. Forget a friend first.",
                Edit::Prepare => "Could not prepare crew. Check your connection and try again.",
                Edit::Forget(_) => "Could not forget friend. Reopen Saved crew and try again.",
                _ => "Could not read or save crew. Try again or use a code.",
            }
            .into();
            self.book = None;
            self.names.clear();
            self.labels.clear();
            return;
        };
        self.book = book;
        self.names = self.book.as_ref().map(Book::names).unwrap_or_default();
        self.labels = self.names.clone();
        match change {
            Edit::Read | Edit::Forget(_) if on_board => {
                if let Some(book) = &self.book
                    && !self.names.is_empty()
                {
                    *news = format!("You are {}. Pick a friend to join.", book.name());
                    self.labels = self
                        .names
                        .iter()
                        .map(|name| format!("{name}    ..."))
                        .collect();
                    self.browsing = Some(Link::browse(book.clone()));
                } else {
                    *news = "No saved friends. Join by code, then both choose Remember crew under With friends.".into();
                }
            }
            Edit::Add(_) if self.pending.is_empty() => *news = self.saved_message(),
            _ => {}
        }
    }

    fn saved_message(&self) -> String {
        self.book.as_ref().map_or_else(String::new, |book| {
            format!(
                "Crew saved. You are {}. Next time choose Saved crew.",
                book.name()
            )
        })
    }

    fn poll(&mut self, news: &mut String, on_board: bool) {
        if !on_board {
            self.browsing = None;
        }
        if let Some(work) = &mut self.work {
            use tokio::sync::oneshot::error::TryRecvError;
            match work.job.try_recv() {
                Err(TryRecvError::Empty) => {}
                result => {
                    let change = work.change;
                    self.work = None;
                    self.finish(change, result.ok(), news, on_board);
                }
            }
        }
        if self.work.is_none()
            && let Some(card) = self.pending.pop()
        {
            self.edit(Edit::Add(card));
        }
        while let Some(event) = self.browsing.as_mut().and_then(Link::hear) {
            match event {
                News::Listing(index, label) => {
                    self.labels[index] = format!("{}    {label}", self.names[index]);
                }
                News::Gone(_) => self.browsing = None,
                _ => {}
            }
        }
    }
}

impl Party {
    pub(super) fn use_crew(
        &mut self,
        choice: Choice,
        menu: &mut Menu,
        progress: Progress,
        seed: u64,
    ) {
        if self.crew.work.is_some() || !self.crew.pending.is_empty() {
            self.news = "Saving crew. Try again in a moment.".into();
            return;
        }
        if choice == Choice::Remember && self.is_together() && !self.crew.private {
            match &self.contact {
                Contact::Guest(link) => self.crew.ask(link, TO_THE_HOST),
                Contact::Host(host) => {
                    for (guest, _) in host.inside() {
                        self.crew.ask(&host.link, guest.line);
                    }
                }
                Contact::Alone => return,
            }
            self.news = if self.crew.pairs.values().all(|pair| pair.received) {
                self.crew.saved_message()
            } else {
                "Ask your friends to choose Remember crew too.".into()
            };
            if self.crew.book.is_none() {
                self.crew.edit(Edit::Prepare);
            }
            return;
        }
        if !self.is_alone() {
            return;
        }
        self.crew.browsing = None;
        if choice == Choice::Refresh {
            self.news = "Looking for crew ...".into();
            self.crew.edit(Edit::Read);
            return;
        }
        let Some(book) = self.crew.book.clone() else {
            return;
        };
        match choice {
            Choice::Contact(index) if menu.kind == Some(MenuKind::Crew { forget: true }) => {
                menu.open(MenuKind::Crew { forget: false });
                self.crew.edit(Edit::Forget(index));
                self.news = "Forgetting ...".into();
                return;
            }
            Choice::OpenCrew if book.len() > 0 => {
                let status = Arc::new(AtomicU8::new(1));
                self.crew.status = Some(status.clone());
                self.news = "Opening to saved crew ...".into();
                self.open(Link::host_crew(book, status), seed);
            }
            Choice::Contact(index) if index < book.len() => {
                self.news = format!("Calling {} ...", self.crew.names[index]);
                self.call(Link::join_friend(book, index, progress));
            }
            _ => return,
        }
        self.crew.private = true;
        self.code = None;
        menu.open(MenuKind::Call);
    }

    pub(super) fn pairing(&mut self, line: usize, note: Note) {
        if self.crew.private || !self.is_together() {
            return;
        }
        if let Contact::Host(host) = &self.contact
            && !host.inside().any(|(guest, _)| guest.line == line)
        {
            return;
        }
        let pair = self.crew.pairs.entry(line).or_default();
        match note {
            Note::Remember => {
                // A second request means the other computer needs another copy.
                pair.sent = false;
                if !pair.asked_there && !pair.asked_here {
                    self.news =
                        "A friend wants to pair. Choose With friends, Remember crew to agree."
                            .into();
                }
                pair.asked_there = true;
            }
            Note::Card(card) if pair.asked_here && pair.asked_there && !pair.received => {
                pair.received = true;
                self.crew.pending.push(card);
            }
            _ => {}
        }
    }

    pub(super) fn update_crew(&mut self, is_title: bool, on_board: bool) {
        self.crew.poll(&mut self.news, on_board);
        if let Some(status) = &self.crew.status {
            let count =
                self.seats().into_iter().filter(|taken| *taken).count() + self.at_the_door();
            status.store(
                count.min(super::SEATS) as u8 | if is_title { 0 } else { 0x80 },
                Ordering::Relaxed,
            );
        }
        if self.crew.pairs.is_empty() {
            return;
        }
        let Some(book) = &self.crew.book else { return };
        let link = match &self.contact {
            Contact::Alone => return,
            Contact::Guest(link) => link,
            Contact::Host(host) => &host.link,
        };
        for (&line, pair) in &mut self.crew.pairs {
            if pair.asked_here && pair.asked_there && !pair.sent {
                link.send(line, Note::Card(book.card()));
                pair.sent = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{legacy::Legacy, link::CARD_BYTES};
    use std::time::Duration;

    #[test]
    fn newest_friend_is_first_on_both_pages_and_back_is_always_available() {
        let mut crew = Crew::default();
        for count in 0..=LIMIT {
            for forget in [false, true] {
                let choices = crew.rows(forget);
                assert_eq!(choices.last(), Some(&Choice::Back));
                for (row, index) in (0..count).rev().enumerate() {
                    assert_eq!(choices[row], Choice::Contact(index));
                }
                assert_eq!(choices.contains(&Choice::OpenCrew), count > 0 && !forget);
            }
            crew.names.push(format!("Friend {count}"));
        }
    }

    #[test]
    fn pairing_needs_consent_from_both_on_the_same_seated_line() {
        let (link, mut outgoing, _incoming) = Link::loose();
        let mut party = Party::default();
        party.open(link, 1);
        party.open_the_door(1, Duration::ZERO, Progress::default(), true);
        party.call_in();
        party.enter(party.start.unwrap(), Legacy::default());
        assert!(party.is_together());
        let card = Card([42; CARD_BYTES]);
        party.pairing(1, Note::Remember);
        party.pairing(1, Note::Card(card));
        assert!(party.crew.pending.is_empty());

        let Contact::Host(host) = &party.contact else {
            unreachable!()
        };
        party.crew.ask(&host.link, 1);
        assert!(matches!(outgoing.try_recv(), Ok((1, Note::Start(_)))));
        assert_eq!(outgoing.try_recv().unwrap(), (1, Note::Remember));
        party.open_the_door(2, Duration::ZERO, Progress::default(), false);
        party.pairing(2, Note::Remember);
        party.pairing(2, Note::Card(card));
        assert!(party.crew.pending.is_empty());
        party.pairing(1, Note::Card(card));
        party.pairing(1, Note::Card(card));
        assert_eq!(party.crew.pending, [card]);
        party.leave("");
        assert!(party.crew.pairs.is_empty());
    }
}
