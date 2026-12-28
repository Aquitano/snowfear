//! Private contacts for repeat games. This identity is never used to host a clipboard invite.
use std::{fs, time::Duration};

use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use tailcat_rust::{Address, Admission, Identity, PeerKey, Server, ServerConfig};

use super::{CARD_BYTES, Card, tunnel::relays};

pub const LIMIT: usize = 6;

#[derive(Clone, Serialize, Deserialize)]
pub struct Book {
    identity: [u8; 32],
    secret: [u8; 32],
    mine: String,
    friends: Vec<String>,
}

fn address(code: &str) -> Result<Address> {
    ensure!(code.len() <= CARD_BYTES, "long invite");
    let address = Address::parse(code)?;
    ensure!(address.region_id().is_some(), "expected a relay map");
    Ok(address)
}

impl Card {
    fn new(code: &str) -> Self {
        let mut card = Self([0; CARD_BYTES]);
        card.0[..code.len()].copy_from_slice(code.as_bytes());
        card
    }

    fn code(&self) -> Result<&str> {
        Ok(std::str::from_utf8(&self.0)?.trim_end_matches('\0'))
    }
}

/// Stable call signs instead of sharing a login or computer name.
fn name(key: PeerKey) -> String {
    let names = [
        "Pine", "Snow", "Hare", "Fox", "Owl", "Wolf", "Birch", "Elk", "Pike", "Crow", "Lynx",
        "Ash", "Seal", "Oak", "Deer", "Bear",
    ];
    let [a, b, c, ..] = key.to_bytes();
    format!(
        "{} {:04X}",
        names[usize::from(a % 16)],
        u16::from_le_bytes([b, c])
    )
}

impl Book {
    pub(super) fn invite(&self) -> &str {
        &self.mine
    }

    pub fn len(&self) -> usize {
        self.friends.len()
    }

    /// Have Tailcat select a region and issue its own invitation. No listener is opened.
    async fn new() -> Result<Self> {
        let key = Identity::generate();
        let secret = Identity::generate().export_secret();
        let config = ServerConfig {
            key: Some(key.clone()),
            preshared_key: Some(secret.into()),
            derp_map_url: relays(),
            ..Default::default()
        };
        let server = tokio::time::timeout(Duration::from_secs(12), Server::start(config)).await??;
        let mine = server.address().encode();
        server.close().await?;
        address(&mine)?;
        Ok(Self {
            identity: key.export_secret(),
            secret,
            mine,
            friends: vec![],
        })
    }

    pub fn card(&self) -> Card {
        Card::new(&self.mine)
    }

    pub fn name(&self) -> String {
        name(self.key().unwrap().public_key())
    }

    pub fn names(&self) -> Vec<String> {
        self.friends
            .iter()
            .map(|code| name(address(code).unwrap().peer_key()))
            .collect()
    }

    pub(super) fn key(&self) -> Result<Identity> {
        Ok(Identity::from_secret(self.identity)?)
    }

    pub(super) fn friend(&self, index: usize) -> Result<Address> {
        address(self.friends.get(index).context("No such friend")?)
    }

    pub(super) fn server(&self) -> Result<ServerConfig> {
        let identity = self.key()?;
        let mine = identity.public_key();
        let mut allowed = std::collections::BTreeSet::new();
        for friend in &self.friends {
            let key = address(friend)?.peer_key();
            ensure!(key != mine && allowed.insert(key), "duplicate friend");
        }
        Ok(ServerConfig {
            key: Some(identity),
            preshared_key: Some(self.secret.into()),
            region_id: address(&self.mine)?.region_id().unwrap(),
            derp_map_url: relays(),
            admission: Admission::Only(allowed),
            ..Default::default()
        })
    }

    fn read(bytes: &[u8]) -> Result<Self> {
        let book: Self = serde_json::from_slice(bytes)?;
        ensure!(book.friends.len() <= LIMIT, "too many contacts");
        ensure!(
            address(&book.mine)?.peer_key() == book.key()?.public_key(),
            "wrong identity"
        );
        book.server()?;
        Ok(book)
    }

    fn remember(&mut self, card: Card) -> Result<()> {
        let code = card.code()?;
        let key = address(code)?.peer_key();
        ensure!(key != self.key()?.public_key(), "own invite");
        for friend in &self.friends {
            if address(friend)?.peer_key() == key {
                // The card of an identity never changes. Another one for the same friend is forged.
                ensure!(friend == code, "two cards for one friend");
                return Ok(());
            }
        }
        ensure!(self.friends.len() < LIMIT, "crew full");
        self.friends.push(code.into());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        legacy::Progress,
        link::{Link, News, Note},
    };
    use std::sync::{Arc, atomic::AtomicU8};

    #[test]
    fn unreadable_contacts_are_rejected() {
        assert!(Book::read(b"{}").is_err());
        assert!(Card([0xff; CARD_BYTES]).code().is_err());
        assert!(address("tc-truncated").is_err());
        assert_eq!(format!("{:?}", Card([42; CARD_BYTES])), "Card");
    }

    fn next(link: &mut Link) -> News {
        let since = std::time::Instant::now();
        loop {
            if let Some(news) = link.hear() {
                return news;
            }
            assert!(since.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    #[ignore = "needs a Tailcat relay (SNOWFEAR_RELAYS)"]
    fn saved_friends_can_browse_and_swap_hosts_after_restarting() -> Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let mut one = runtime.block_on(Book::new())?;
        let mut two = runtime.block_on(Book::new())?;
        assert!(one.remember(one.card()).is_err());
        one.remember(two.card())?;
        one.remember(two.card())?;
        two.remember(one.card())?;
        assert_eq!(one.len(), 1);
        let restore = |book: &Book| Book::read(&serde_json::to_vec(book)?);
        for (here, there) in [(&one, &two), (&two, &one)] {
            let mut host = Link::host_crew(restore(here)?, Arc::new(AtomicU8::new(1)));
            assert!(matches!(next(&mut host), News::Open(name) if name == here.name()));
            let mut browser = Link::browse(restore(there)?);
            assert!(matches!(next(&mut browser), News::Listing(0, label) if label == "1/4 Join"));
            drop(browser);
            assert!(host.hear().is_none());
            let mut guest = Link::join_friend(restore(there)?, 0, Progress::default());
            let News::Here(line, ..) = next(&mut host) else {
                panic!("no guest")
            };
            host.send(line, Note::Wait);
            assert!(matches!(next(&mut guest), News::Note(0, Note::Wait)));
        }
        // Keep a different friend on the list. The removed player still has the old invitation.
        let third = runtime.block_on(Book::new())?;
        one.remember(third.card())?;
        one.friends.remove(0);
        let mut host = Link::host_crew(restore(&one)?, Arc::new(AtomicU8::new(1)));
        assert!(matches!(next(&mut host), News::Open(_)));
        let mut browser = Link::browse(two.clone());
        assert!(matches!(next(&mut browser), News::Listing(0, label) if label == "No reply"));
        drop(browser);
        let mut guest = Link::join_friend(two, 0, Progress::default());
        assert!(matches!(next(&mut guest), News::Gone(Some(_))));
        assert!(host.hear().is_none());
        Ok(())
    }

    #[cfg(target_os = "linux")]
    #[test]
    #[ignore = "needs a Tailcat relay (SNOWFEAR_RELAYS)"]
    fn saved_crew_survives_a_reload_and_rejects_stale_edits() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;

        let folder = std::env::temp_dir().join(format!("snowfear-crew-{}", fastrand::u64(..)));
        fs::create_dir(&folder)?;
        let edit = |change, expected: Option<&Book>| edit_in(&folder, change, expected);
        assert!(edit(Edit::Read, None)?.is_none());
        let first = edit(Edit::Prepare, None)?.unwrap();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        let friend = runtime.block_on(Book::new())?;
        edit(Edit::Add(friend.card()), Some(&first))?;
        let saved = edit(Edit::Read, None)?.unwrap();
        assert_eq!(saved.card(), first.card());
        assert_eq!(saved.names(), [friend.name()]);
        let permissions = fs::metadata(folder.join("crew-v1"))?.permissions();
        assert_eq!(permissions.mode() & 0o777, 0o600);
        edit(Edit::Forget(0), Some(&saved))?;
        assert!(edit(Edit::Add(friend.card()), Some(&saved)).is_err());
        assert_eq!(edit(Edit::Read, None)?.unwrap().len(), 0);
        fs::remove_dir_all(folder)?;
        Ok(())
    }
}

#[derive(Clone, Copy)]
pub enum Edit {
    Read,
    Prepare,
    Add(Card),
    Forget(usize),
}

/// Run on a worker. Check the previous contents under a process lock so another window cannot
/// overwrite a removal or apply a stale row number to a different contact.
pub fn edit(change: Edit, expected: Option<&Book>) -> Result<Option<Book>> {
    let folder = crate::volume::folder().context("no settings folder")?;
    edit_in(&folder, change, expected)
}

fn edit_in(
    folder: &std::path::Path,
    change: Edit,
    expected: Option<&Book>,
) -> Result<Option<Book>> {
    fs::create_dir_all(folder)?;
    let path = folder.join("crew-v1");
    let lock = fs::File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join("crew.lock"))?;
    lock.try_lock()?;
    let stored = store::read(&path)?;
    let mut book = stored.as_deref().map(Book::read).transpose()?;
    if matches!(change, Edit::Read) {
        return Ok(book);
    }
    if let Some(old) = expected {
        ensure!(
            book.as_ref()
                .is_some_and(|now| now.mine == old.mine && now.friends == old.friends),
            "crew changed in another window"
        );
    }
    match change {
        Edit::Read => unreachable!(),
        Edit::Prepare if book.is_some() => return Ok(book),
        Edit::Prepare => {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()?;
            book = Some(runtime.block_on(Book::new())?);
        }
        Edit::Add(card) => book.as_mut().context("missing book")?.remember(card)?,
        Edit::Forget(index) => {
            let book = book.as_mut().context("missing book")?;
            ensure!(index < book.friends.len(), "missing friend");
            book.friends.remove(index);
        }
    }
    store::write(&path, &serde_json::to_vec(&book)?)?;
    Ok(book)
}

#[cfg(any(windows, target_os = "macos"))]
mod store {
    use anyhow::Result;
    use keyring::{Entry, Error};
    use std::path::Path;

    fn entry() -> keyring::Result<Entry> {
        Entry::new("Snowfear", "crew-v1")
    }

    pub fn read(_: &Path) -> Result<Option<Vec<u8>>> {
        match entry()?.get_secret() {
            Ok(bytes) => Ok(Some(bytes)),
            Err(Error::NoEntry) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn write(_: &Path, bytes: &[u8]) -> Result<()> {
        Ok(entry()?.set_secret(bytes)?)
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod store {
    use anyhow::Result;
    use std::{
        fs,
        io::{ErrorKind, Write},
        os::unix::fs::OpenOptionsExt,
        path::Path,
    };

    pub fn read(path: &Path) -> Result<Option<Vec<u8>>> {
        match fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub fn write(path: &Path, bytes: &[u8]) -> Result<()> {
        let temp = path.with_extension("tmp");
        if let Err(error) = fs::remove_file(&temp)
            && error.kind() != ErrorKind::NotFound
        {
            return Err(error.into());
        }
        let mut file = fs::File::options()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&temp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(fs::rename(temp, path)?)
    }
}
