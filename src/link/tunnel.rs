//! The way to the other computers. tailcat finds it and encrypts what goes over it, without an account
//! and without a server of ours. It works in the background, on a thread or in a browser worker.

#[cfg(target_arch = "wasm32")]
use super::browser::{time, visit_board};
#[cfg(not(target_arch = "wasm32"))]
use bevy::platform::time::Instant;
use futures_util::{StreamExt, stream::FuturesUnordered};
use std::{collections::HashMap, time::Duration};
#[cfg(not(target_arch = "wasm32"))]
use tokio::time;

#[cfg(not(target_arch = "wasm32"))]
use anyhow::anyhow;
use anyhow::{Context, Result, bail, ensure};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU8, Ordering},
};
#[cfg(not(target_arch = "wasm32"))]
use tailcat_rust::{
    Address, Admission, Client, ClientConfig, Error, Identity, Server, ServerConfig, Stream,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    sync::mpsc::{self, Sender, UnboundedReceiver},
};

use super::{Card, GOODBYE, LONGEST_DELAY, Link, News, Note, Start, TO_THE_HOST, Why, crew::Book};
use crate::{
    controls::Deeds,
    legacy::{Legacy, Progress},
    run::SEATS,
    update::{self, Version},
    wardrobe::Skin,
};

/// Both ports are inside the tunnel. Looking up a train never takes a seat.
pub(super) const PORT: u16 = 7;
pub(super) const STATUS: u16 = 8;
/// Held while somebody looks who is there. This identity can only be in one place at a time.
pub(super) static BROWSING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
/// Two computers with different rules would soon be in different worlds.
pub(super) const BUILD: &str = env!("SNOWFEAR_BUILD");
const OTHER_VERSION: &str = "One of you has a different version of the game";
pub(super) const PINGS: usize = 12;
/// Two who have reached each other need no longer than this to compare their games.
pub(super) const PATIENCE: Duration = Duration::from_secs(10);
/// For how long a guest keeps trying. The host may still be on the way back to the page.
pub(super) const TRIES_FOR: Duration = Duration::from_secs(60);
/// Browsers also need a turn on the main thread to lock the identity and
/// receive the result from the worker.
const BOARD_WAIT: Duration = Duration::from_secs(if cfg!(target_arch = "wasm32") { 15 } else { 5 });
/// News that the game has not heard yet. Whoever sends more has to wait.
pub(super) const MOST_NEWS: usize = 1024;
/// As many can be at the door at once, also those who have hung up and are not gone yet.
const MOST_VISITORS: usize = 12;

/// What the code of this computer is made of. It stays the same as long as the game is open, so whoever
/// has lost their friends can join again with the code they already have.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone)]
struct Lock {
    key: Identity,
    secret: [u8; 32],
    /// The relay it was first reached at. Zero before that.
    region: i64,
}

#[cfg(not(target_arch = "wasm32"))]
static LOCK: Mutex<Option<Lock>> = Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
fn lock() -> std::sync::MutexGuard<'static, Option<Lock>> {
    LOCK.lock().unwrap_or_else(|broken| broken.into_inner())
}

/// Whoever runs relays of their own names the list of them here, on all computers.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn relays() -> Option<String> {
    std::env::var("SNOWFEAR_RELAYS").ok()
}

#[cfg(not(target_arch = "wasm32"))]
impl Link {
    pub fn host() -> Self {
        Self::open(host)
    }

    pub fn join(code: String, progress: Progress) -> Self {
        Self::open(move |end| async move {
            let address = Address::parse(&code).context("This is not a code")?;
            join(address, None, progress, end).await
        })
    }

    pub fn join_friend(book: Book, index: usize, progress: Progress) -> Self {
        Self::open(move |end| async move {
            drop(BROWSING.lock().await);
            join(book.friend(index)?, Some(book.key()?), progress, end).await
        })
    }

    pub fn host_crew(book: Book, status: Arc<AtomicU8>) -> Self {
        Self::open(move |mut end| async move {
            drop(BROWSING.lock().await);
            let start = async { Ok(Server::start(book.server()?).await?) };
            let Some(server) = end.unless_hung_up(start).await? else {
                return Ok(());
            };
            ensure!(
                server.address().encode() == book.invite(),
                "Crew address changed"
            );
            let mut lobby = server.listen(PORT).await?;
            let mut board = server.listen(STATUS).await?;
            let _ = end.tell.send(News::Open(book.name())).await;
            let ended = tokio::select! {
                result = welcome(end, async || Ok(lobby.accept().await?)) => result,
                result = display(&mut board, status) => result,
            };
            let _ = server.drain_tcp(GOODBYE / 2).await;
            let _ = server.close().await;
            ended
        })
    }

    fn open<F: Future<Output = Result<()>>>(talk: impl FnOnce(End) -> F + Send + 'static) -> Self {
        let (out, notes) = mpsc::unbounded_channel();
        let (tell, news) = mpsc::channel(MOST_NEWS);
        let end = End {
            notes,
            tell: tell.clone(),
        };
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let ended = match runtime {
                Ok(runtime) => runtime.block_on(talk(end)),
                Err(error) => Err(error.into()),
            };
            // Nobody listens any more if this side has hung up.
            let why = ended.err().map(|error| error.to_string());
            let _ = tell.blocking_send(News::Gone(why));
        });
        Self {
            out: Some(out),
            news,
            thread: Some(thread),
        }
    }
}

impl Link {
    pub fn browse(book: Book) -> Self {
        let mut link = Self::open(move |mut end| async move {
            let _alone = BROWSING.lock().await;
            // Check the most recently added friend first, in the order shown on screen.
            for index in (0..book.len()).rev() {
                let check = async {
                    let result = time::timeout(BOARD_WAIT, visit_board(&book, index)).await;
                    Ok(result
                        .ok()
                        .and_then(Result::ok)
                        .unwrap_or_else(|| "No reply".into()))
                };
                let Some(label) = end.unless_hung_up(check).await? else {
                    break;
                };
                let _ = end.tell.send(News::Listing(index, label)).await;
            }
            Ok(())
        });
        // There are no last words, so the picture does not wait for the end of it.
        link.thread = None;
        link
    }
}

type Notes = UnboundedReceiver<(usize, Note)>;

/// The end of a `Link` that belongs to the background.
pub(super) struct End {
    pub(super) notes: Notes,
    pub(super) tell: Sender<News>,
}

#[cfg(not(target_arch = "wasm32"))]
async fn host(mut end: End) -> Result<()> {
    let mine = lock()
        .get_or_insert_with(|| Lock {
            key: Identity::generate(),
            secret: Identity::generate().export_secret(),
            region: 0,
        })
        .clone();
    let config = ServerConfig {
        key: Some(mine.key),
        preshared_key: Some(mine.secret.into()),
        region_id: mine.region,
        derp_map_url: relays(),
        // The code has a secret in it that nobody else can know.
        admission: Admission::Any,
        ..ServerConfig::default()
    };
    let starts = async {
        let server = Server::start(config).await;
        let server = server.context("No connection to the internet")?;
        let listener = server.listen(PORT).await?;
        Ok((server, listener))
    };
    let Some((server, mut listener)) = end.unless_hung_up(starts).await? else {
        return Ok(());
    };
    let address = server.address();
    if let (Some(mine), Some(region)) = (lock().as_mut(), address.region_id()) {
        mine.region = region;
    }
    let _ = end.tell.send(News::Code(address.encode())).await;
    let ended = welcome(end, async || Ok(listener.accept().await?)).await;
    let _ = server.drain_tcp(GOODBYE / 2).await;
    let _ = server.close().await;
    ended
}

/// Keeps the door open for the whole evening, and a line to everybody who has come in.
pub(super) async fn welcome<S>(end: End, mut visitor: impl AsyncFnMut() -> Result<S>) -> Result<()>
where
    S: Visitor,
{
    let End { mut notes, tell } = end;
    let mut lines = HashMap::new();
    let mut talks = FuturesUnordered::new();
    let mut last = TO_THE_HOST;
    // Accept can already be waiting in a browser worker. Keep the same
    // request alive when a player sends a note or another line ends.
    let ended = 'waiting: loop {
        let mut incoming = std::pin::pin!(visitor());
        loop {
            tokio::select! {
                stream = &mut incoming => {
                    let stream = match stream {
                        Ok(stream) => stream,
                        Err(error) => break 'waiting Err(error),
                    };
                    if talks.len() >= MOST_VISITORS {
                        break;
                    }
                    last += 1;
                    let (out, notes) = mpsc::unbounded_channel();
                    lines.insert(last, out);
                    talks.push(receive(last, stream, notes, tell.clone()));
                    break;
                }
                note = notes.recv() => {
                    let Some((line, note)) = note else { break 'waiting Ok(()) };
                    // `talk` says goodbye itself when its notes end.
                    if note == Note::Bye {
                        lines.remove(&line);
                    } else if let Some(out) = lines.get(&line) {
                        let _ = out.send((line, note));
                    }
                }
                Some(line) = talks.next(), if !talks.is_empty() => {
                    lines.remove(&line);
                }
            }
        }
    };
    lines.clear();
    let all_have_gone = async { while talks.next().await.is_some() {} };
    let _ = time::timeout(GOODBYE / 2, all_have_gone).await;
    ended
}

/// From the first word of a visitor to the last. Returns the number of the line.
async fn receive(
    line: usize,
    mut stream: impl Visitor,
    mut notes: Notes,
    tell: Sender<News>,
) -> usize {
    let met = tokio::select! {
        met = stream.greet() => met,
        // Nothing is sent to somebody who is not here yet, so the host has hung up.
        _ = notes.recv() => return line,
    };
    let why = match met {
        Ok(Ok((way, progress))) => {
            let _ = tell.send(News::Here(line, way, progress)).await;
            // To the host it makes no difference how a guest goes.
            let _ = talk(stream, line, notes, tell.clone()).await;
            None
        }
        Ok(Err(differs)) => Some(differs),
        // They have changed their mind on the way.
        Err(_) => return line,
    };
    let _ = tell.send(News::Lost(line, why)).await;
    line
}

#[cfg(not(target_arch = "wasm32"))]
async fn display(board: &mut tailcat_rust::Listener, status: Arc<AtomicU8>) -> Result<()> {
    let build: u64 = BUILD.parse()?;
    loop {
        let mut stream = board.accept().await?;
        let reply = async {
            stream.write_u64(build).await?;
            stream.write_u8(status.load(Ordering::Relaxed)).await?;
            stream.shutdown().await
        };
        let _ = time::timeout(Duration::from_secs(1), reply).await;
    }
}

#[cfg(not(target_arch = "wasm32"))]
async fn visit_board(book: &Book, index: usize) -> Result<String> {
    let mut config = ClientConfig::new(book.friend(index)?);
    config.identity = book.key()?;
    config.derp_map_url = relays();
    let client = Client::connect(config).await?;
    let result = async {
        let mut stream = client.dial(STATUS).await?;
        let build = stream.read_u64().await?;
        let status = stream.read_u8().await?;
        listing(build, status)
    }
    .await;
    let _ = client.close().await;
    result
}

pub(super) fn listing(build: u64, status: u8) -> Result<String> {
    let count = usize::from(status & 0x7f);
    ensure!((1..=SEATS).contains(&count), "invalid seat count");
    Ok(if build != BUILD.parse::<u64>()? {
        "Other version".into()
    } else if count == SEATS {
        "Full".into()
    } else if status & 0x80 != 0 {
        format!("{count}/{SEATS} Next round")
    } else {
        format!("{count}/{SEATS} Join")
    })
}

#[cfg(not(target_arch = "wasm32"))]
async fn join(
    address: Address,
    key: Option<Identity>,
    progress: Progress,
    mut end: End,
) -> Result<()> {
    let meets = async {
        let since = Instant::now();
        loop {
            let why = match knock(address.clone(), key.clone(), progress).await {
                Ok(met) => return Ok(met),
                Err(why) => why,
            };
            bevy::log::warn!("Nobody has answered yet: {why:#}");
            if since.elapsed() > TRIES_FOR {
                let line = match why.downcast_ref() {
                    Some(Error::MapUnavailable) => "No connection to the internet",
                    _ => "Nobody answers at this code. Your friend has to be waiting",
                };
                return Err(why.context(line));
            }
            time::sleep(Duration::from_secs(1)).await;
        }
    };
    let meets = async {
        if key.is_some() {
            time::timeout(Duration::from_secs(15), meets)
                .await
                .context("No reply. Ask your friend to open to crew")?
        } else {
            meets.await
        }
    };
    let Some((client, stream, met)) = end.unless_hung_up(meets).await? else {
        return Ok(());
    };
    let ended = match met {
        Ok(()) => talk(stream, TO_THE_HOST, end.notes, end.tell).await,
        Err(differs) => Err(anyhow!(differs)),
    };
    let _ = client.drain_tcp(GOODBYE / 2).await;
    let _ = client.close().await;
    ended
}

/// Goes to the door of the host once.
#[cfg(not(target_arch = "wasm32"))]
async fn knock(
    address: Address,
    key: Option<Identity>,
    progress: Progress,
) -> Result<(Client, Stream, Met<()>)> {
    let mut config = ClientConfig::new(address);
    if let Some(key) = key {
        config.identity = key;
    }
    config.derp_map_url = relays();
    let client = Client::connect(config).await?;
    let mut stream = client.dial(PORT).await?;
    let met = introduce(&mut stream, progress).await?;
    Ok((client, stream, met))
}

impl End {
    /// Nothing is sent before somebody has come, so the end of the notes means that the player here
    /// has changed their mind.
    pub(super) async fn unless_hung_up<T>(
        &mut self,
        work: impl Future<Output = Result<T>>,
    ) -> Result<Option<T>> {
        tokio::select! {
            done = work => done.map(Some),
            _ = self.notes.recv() => Ok(None),
        }
    }
}

/// Carries notes in both directions until one side has enough. It is a mistake if the other side goes
/// without a word.
pub(super) async fn talk(
    stream: impl AsyncRead + AsyncWrite,
    line: usize,
    mut notes: Notes,
    tell: Sender<News>,
) -> Result<()> {
    const BROKEN: &str = "The line to the host is broken. Join again";
    let (mut from_there, mut to_there) = tokio::io::split(stream);
    let reads = async {
        loop {
            match read(&mut from_there).await {
                Ok(Note::Bye) => return Ok(()),
                Err(why) => return Err(why.context(BROKEN)),
                // While the game is slow to listen, nothing more is read from the line.
                Ok(note) => {
                    let _ = tell.send(News::Note(line, note)).await;
                }
            }
        }
    };
    let writes = async {
        while let Some((_, note)) = notes.recv().await {
            // The host has the keys of several players at once, and they go in one piece.
            let mut bytes = encode(note);
            while let Ok((_, note)) = notes.try_recv() {
                bytes.extend(encode(note));
            }
            to_there.write_all(&bytes).await.context(BROKEN)?;
        }
        let _ = write(&mut to_there, Note::Bye).await;
        let _ = to_there.shutdown().await;
        Ok(())
    };
    tokio::select! {
        ended = reads => ended,
        ended = writes => ended,
    }
}

/// Or what to say if they cannot play together, because their versions differ.
pub(super) type Met<T> = Result<T, String>;

pub(super) trait Visitor: AsyncRead + AsyncWrite + Unpin {
    async fn greet(&mut self) -> Result<Met<(Duration, Progress)>>;
}

#[cfg(not(target_arch = "wasm32"))]
impl<S: AsyncRead + AsyncWrite + Unpin> Visitor for S {
    async fn greet(&mut self) -> Result<Met<(Duration, Progress)>> {
        let stream = self;
        let work = async {
            if let Err(differs) = compare_builds(stream).await? {
                return Ok(Err(differs));
            }
            // tailcat begins with a detour and needs a moment to find the straight way.
            let mut longest = Duration::ZERO;
            for ping in 0..PINGS {
                let since = Instant::now();
                write(stream, Note::Ping).await?;
                ensure!(read(stream).await? == Note::Pong, "not a pong");
                if ping >= PINGS / 2 {
                    longest = longest.max(since.elapsed());
                }
                time::sleep(Duration::from_millis(100)).await;
            }
            let mut bytes = [0; Progress::LENGTH];
            stream.read_exact(&mut bytes).await?;
            let progress = Progress::unpack(&bytes).context("invalid starting skills")?;
            Ok(Ok((longest, progress)))
        };
        time::timeout(PATIENCE, work).await?
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// What a guest does meanwhile.
pub(super) async fn introduce(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    progress: Progress,
) -> Result<Met<()>> {
    let work = async {
        if let Err(differs) = compare_builds(stream).await? {
            return Ok(Err(differs));
        }
        for _ in 0..PINGS {
            ensure!(read(stream).await? == Note::Ping, "not a ping");
            write(stream, Note::Pong).await?;
        }
        stream.write_all(&progress.pack()).await?;
        Ok(Ok(()))
    };
    time::timeout(PATIENCE, work).await?
}

pub(super) fn hello() -> Result<Note> {
    Ok(Note::Build(BUILD.parse()?, Version::here()))
}

#[cfg(not(target_arch = "wasm32"))]
async fn compare_builds(stream: &mut (impl AsyncRead + AsyncWrite + Unpin)) -> Result<Met<()>> {
    write(stream, hello()?).await?;
    compare(read(stream).await?)
}

pub(super) fn compare(note: Note) -> Result<Met<()>> {
    let (build, version) = (BUILD.parse::<u64>()?, Version::here());
    Ok(match note {
        Note::Build(theirs, _) if theirs == build => Ok(()),
        Note::Build(_, theirs) => {
            if version < theirs && version.is_some() {
                update::has_met_a_newer_one();
            }
            Err(differ(version, theirs))
        }
        _ => Err(OTHER_VERSION.into()),
    })
}

/// Who of the two has to do something about it. Nobody knows that of a game that is no release.
fn differ(mine: Option<Version>, theirs: Option<Version>) -> String {
    match (mine, theirs) {
        (Some(mine), Some(theirs)) if mine < theirs => {
            format!("Your version {mine} is older than theirs, {theirs}. Update yours")
        }
        (Some(mine), Some(theirs)) if mine > theirs => {
            format!("Your version {mine} is newer than theirs, {theirs}. They have to update")
        }
        _ => OTHER_VERSION.into(),
    }
}

async fn write(to: &mut (impl AsyncWriteExt + Unpin), note: Note) -> Result<()> {
    Ok(to.write_all(&encode(note)).await?)
}

pub(super) async fn read(from: &mut (impl AsyncReadExt + Unpin)) -> Result<Note> {
    let kind = from.read_u8().await?;
    let mut bytes = [0; LONGEST_NOTE];
    let rest = &mut bytes[..length(kind)?];
    from.read_exact(rest).await?;
    decode(kind, rest)
}

const START_BYTES: usize = 12 + SEATS + Legacy::LENGTH + (SEATS - 1) * Progress::LENGTH;
const LONGEST_NOTE: usize = if START_BYTES > super::CARD_BYTES {
    START_BYTES
} else {
    super::CARD_BYTES
};

/// How many bytes come after the one that says what kind of note it is.
fn length(kind: u8) -> Result<usize> {
    Ok(match kind {
        // As long as in every version before and after this one, or two versions could not tell each
        // other that they differ.
        0 => 15,
        1..=3 | 9 | 13 => 0,
        4 => 1,
        5 => START_BYTES,
        6 => 3 + Deeds::LENGTH,
        7 => 4,
        8 => 13,
        10 => 3,
        11 => 2,
        12 => super::CARD_BYTES,
        _ => bail!("not a note"),
    })
}

pub(super) fn encode(note: Note) -> Vec<u8> {
    let small = |number: usize| u8::try_from(number).unwrap_or(u8::MAX);
    match note {
        Note::Build(build, version) => {
            let mut bytes = vec![0; 16];
            bytes[5..13].copy_from_slice(&build.to_le_bytes());
            // Versions that know nothing of this read over it.
            bytes[13..].copy_from_slice(&Version::pack(version));
            bytes
        }
        Note::Ping => vec![1],
        Note::Pong => vec![2],
        Note::Wait => vec![3],
        Note::Out(why) => vec![4, why as u8],
        Note::Start(start) => {
            let seats = start.seats.iter().rev();
            let seats = seats.fold(0, |all, it| all << 1 | u8::from(*it));
            let mut bytes = vec![5, start.session];
            bytes.extend(start.seed.to_le_bytes());
            bytes.extend([small(start.delay as usize), seats, small(start.you)]);
            bytes.extend(
                start
                    .skins
                    .map(|skin| skin.map_or(u8::MAX, |skin| skin as u8)),
            );
            bytes.extend(start.legacy.pack());
            for guest in start.guests {
                bytes.extend(guest.pack());
            }
            bytes
        }
        Note::Keys {
            session,
            seat,
            deeds,
            in_store,
        } => {
            let mut bytes = vec![6, session, small(seat), small(in_store as usize)];
            bytes.extend(deeds.write());
            bytes
        }
        Note::Left {
            session,
            seat,
            why,
            sooner,
        } => vec![7, session, small(seat), why as u8, small(sooner as usize)],
        Note::Sum { session, step, sum } => {
            let mut bytes = vec![8, session];
            bytes.extend(step.to_le_bytes());
            bytes.extend(sum.to_le_bytes());
            bytes
        }
        Note::Bye => vec![9],
        Note::Remember => vec![13],
        Note::Card(Card(card)) => {
            let mut bytes = vec![12];
            bytes.extend(card);
            bytes
        }
        Note::Wears {
            session,
            seat,
            wear,
        } => vec![10, session, small(seat), wear],
        Note::Shift { session, steps } => vec![11, session, steps.to_le_bytes()[0]],
    }
}

fn decode(kind: u8, mut bytes: &[u8]) -> Result<Note> {
    fn take<const COUNT: usize>(bytes: &mut &[u8]) -> Result<[u8; COUNT]> {
        let (first, rest) = bytes.split_first_chunk().context("too short")?;
        *bytes = rest;
        Ok(*first)
    }
    let seat = |number: u8| {
        let seat = usize::from(number);
        ensure!(seat < SEATS, "not a seat");
        Ok(seat)
    };
    let why = |number: u8| {
        let why = Why::ALL.get(usize::from(number));
        why.copied().context("not a reason")
    };
    let bytes = &mut bytes;
    Ok(match kind {
        0 => {
            let [_, _, _, _] = take(bytes)?;
            let build = u64::from_le_bytes(take(bytes)?);
            Note::Build(build, Version::unpack(take(bytes)?))
        }
        1 => Note::Ping,
        2 => Note::Pong,
        3 => Note::Wait,
        4 => {
            let [reason] = take(bytes)?;
            Note::Out(why(reason)?)
        }
        5 => {
            let [session] = take(bytes)?;
            let seed = u64::from_le_bytes(take(bytes)?);
            let [delay, seats, you] = take(bytes)?;
            let skins = take::<SEATS>(bytes)?.map(|id| Skin::ALL.get(usize::from(id)).copied());
            let legacy = Legacy::unpack(take(bytes)?).context("invalid legacy")?;
            let mut guests = [Progress::default(); SEATS - 1];
            for guest in &mut guests {
                *guest = Progress::unpack(&take::<{ Progress::LENGTH }>(bytes)?)
                    .context("invalid starting skills")?;
            }
            Note::Start(Start {
                session,
                seed,
                delay: u32::from(delay),
                seats: std::array::from_fn(|who| seats >> who & 1 == 1),
                skins,
                you: seat(you)?,
                legacy,
                guests,
            })
        }
        6 => {
            let [session, who, in_store] = take(bytes)?;
            Note::Keys {
                session,
                seat: seat(who)?,
                deeds: Deeds::read(take(bytes)?),
                in_store: u32::from(in_store),
            }
        }
        7 => {
            let [session, who, reason, sooner] = take(bytes)?;
            Note::Left {
                session,
                seat: seat(who)?,
                why: why(reason)?,
                sooner: u32::from(sooner),
            }
        }
        8 => {
            let [session] = take(bytes)?;
            Note::Sum {
                session,
                step: u32::from_le_bytes(take(bytes)?),
                sum: u64::from_le_bytes(take(bytes)?),
            }
        }
        9 => Note::Bye,
        13 => Note::Remember,
        12 => Note::Card(Card(take(bytes)?)),
        10 => {
            let [session, who, wear] = take(bytes)?;
            Note::Wears {
                session,
                seat: seat(who)?,
                wear,
            }
        }
        11 => {
            let [session, steps] = take(bytes)?;
            let steps = i8::from_le_bytes([steps]);
            ensure!(
                (1..=LONGEST_DELAY).contains(&u32::from(steps.unsigned_abs())),
                "no such shift"
            );
            Note::Shift { session, steps }
        }
        _ => bail!("not a note"),
    })
}

#[cfg(test)]
mod tests {
    use tokio::io::DuplexStream;

    use super::*;
    use crate::arms::Gun;

    fn start(you: usize) -> Note {
        Note::Start(Start {
            session: 255,
            seed: u64::MAX - 7,
            delay: 5,
            seats: [true, false, true, true],
            guests: std::array::from_fn(|i| {
                let mut bytes = [0; Progress::LENGTH];
                bytes[0] = i as u8;
                Progress::unpack(&bytes).unwrap()
            }),
            skins: [Some(Skin::Lineman), None, Some(Skin::Drifter), None],
            you,
            legacy: Legacy {
                rounds: 4,
                line: 1,
                skin: Some(Skin::Hunter),
                gun: Some(Gun::Scattergun),
                best_level: 9,
                given_up: 2,
                ..Legacy::default()
            },
        })
    }

    #[test]
    fn a_board_reports_capacity_round_and_build() {
        let build = BUILD.parse().unwrap();
        assert_eq!(listing(build, 2).unwrap(), "2/4 Join");
        assert_eq!(listing(build, 0x83).unwrap(), "3/4 Next round");
        assert_eq!(listing(build, 4).unwrap(), "Full");
        assert_eq!(listing(build ^ 1, 4).unwrap(), "Other version");
        assert!(listing(build, 0).is_err());
        assert!(listing(build, 5).is_err());
    }

    #[test]
    fn every_note_arrives_as_it_was() {
        let deeds = Deeds::any(&mut fastrand::Rng::with_seed(3));
        let notes = [
            Note::Build(u64::MAX - 3, None),
            Note::Build(7, Version::read("0.4.1")),
            Note::Ping,
            Note::Pong,
            Note::Wait,
            Note::Out(Why::Full),
            start(3),
            Note::Keys {
                session: 200,
                seat: 2,
                deeds,
                in_store: 3,
            },
            Note::Left {
                session: 1,
                seat: 3,
                why: Why::Silent,
                sooner: 7,
            },
            Note::Sum {
                session: 3,
                step: 900_000,
                sum: 1,
            },
            Note::Wears {
                session: 9,
                seat: 2,
                wear: 8,
            },
            Note::Shift {
                session: 9,
                steps: 2,
            },
            Note::Shift {
                session: 9,
                steps: -1,
            },
            Note::Bye,
            Note::Remember,
            Note::Card(Card([42; super::super::CARD_BYTES])),
        ];
        for note in notes {
            let bytes = encode(note);
            assert_eq!(length(bytes[0]).unwrap(), bytes.len() - 1, "{note:?}");
            assert_eq!(decode(bytes[0], &bytes[1..]).unwrap(), note);
        }
    }

    #[test]
    fn nonsense_is_no_note_and_no_panic() {
        let mut rng = fastrand::Rng::with_seed(5);
        for _ in 0..20_000 {
            let kind = rng.u8(..14);
            let Ok(length) = length(kind) else { continue };
            let bytes: Vec<u8> = (0..length).map(|_| rng.u8(..)).collect();
            if let Ok(Note::Keys { seat, .. } | Note::Left { seat, .. }) = decode(kind, &bytes) {
                assert!(seat < SEATS);
            }
        }
        assert!(length(14).is_err() && decode(4, &[99]).is_err());
        assert!(decode(11, &[0, 0]).is_err() && decode(11, &[0, 128]).is_err());
        assert!(decode(6, &[0, 4, 0]).is_err() && decode(5, &[1]).is_err());
    }

    /// Versions that know nothing of each other still have to find out that they differ, so these
    /// bytes never change.
    #[test]
    fn every_version_understands_the_number_of_the_build() {
        let bytes = [0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 0, 0, 0];
        let build = u64::from_le_bytes([1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(encode(Note::Build(build, None)), bytes);
        // The version before this one filled it up with zeros as well.
        assert_eq!(decode(0, &bytes[1..]).unwrap(), Note::Build(build, None));
    }

    fn wait_for<T>(link: &mut Link, pick: impl Fn(News) -> Option<T>) -> T {
        let since = Instant::now();
        while since.elapsed() < Duration::from_secs(40) {
            match link.hear() {
                Some(news) => {
                    if let Some(found) = pick(news) {
                        return found;
                    }
                }
                None => std::thread::sleep(Duration::from_millis(2)),
            }
        }
        panic!("nothing came");
    }

    fn note(news: News) -> Option<(usize, Note)> {
        match news {
            News::Note(line, note) => Some((line, note)),
            News::Gone(why) => panic!("it is over: {why:?}"),
            _ => None,
        }
    }

    fn here(news: News) -> Option<(usize, Duration)> {
        match news {
            News::Here(line, way, _) => Some((line, way)),
            News::Gone(why) => panic!("it is over: {why:?}"),
            _ => None,
        }
    }

    fn lost(news: News) -> Option<(usize, Option<String>)> {
        match news {
            News::Lost(line, why) => Some((line, why)),
            _ => None,
        }
    }

    fn gone(news: News) -> Option<Option<String>> {
        match news {
            News::Gone(why) => Some(why),
            _ => None,
        }
    }

    fn talk_for_a_while(host: &mut Link, line: usize, guest: &mut Link) {
        let mut rng = fastrand::Rng::with_seed(1);
        for in_store in 0..100 {
            let keys = Note::Keys {
                session: 1,
                seat: line % SEATS,
                deeds: Deeds::any(&mut rng),
                in_store,
            };
            host.send(line, keys);
            guest.send(TO_THE_HOST, keys);
            assert_eq!(wait_for(guest, note), (TO_THE_HOST, keys));
            assert_eq!(wait_for(host, note), (line, keys));
        }
    }

    /// A host without the internet, and a door through which streams come in.
    fn host_beside_us() -> (Link, mpsc::UnboundedSender<DuplexStream>) {
        let (door, mut visitors) = mpsc::unbounded_channel::<DuplexStream>();
        let host = Link::open(move |end| {
            welcome(end, async move || match visitors.recv().await {
                Some(stream) => Ok(stream),
                None => std::future::pending().await,
            })
        });
        (host, door)
    }

    fn visit(door: &mpsc::UnboundedSender<DuplexStream>) -> Link {
        let (here, there) = tokio::io::duplex(1024);
        door.send(there).unwrap();
        Link::open(move |end| async move {
            let mut stream = here;
            introduce(&mut stream, Progress::default())
                .await?
                .map_err(|differs| anyhow!(differs))?;
            talk(stream, TO_THE_HOST, end.notes, end.tell).await
        })
    }

    /// Everything but the way between them.
    #[test]
    fn three_guests_have_a_line_each_and_come_and_go() {
        let (mut host, door) = host_beside_us();
        let mut guests: Vec<_> = (0..3).map(|_| visit(&door)).collect();
        let mut lines: Vec<_> = (0..3).map(|_| wait_for(&mut host, here).0).collect();
        lines.sort();
        assert_eq!(lines, [1, 2, 3]);
        // Which of them is which shows with the first note.
        for guest in &mut guests {
            guest.send(TO_THE_HOST, Note::Wait);
            let (line, _) = wait_for(&mut host, note);
            host.send(line, start(line));
            assert_eq!(wait_for(guest, note), (TO_THE_HOST, start(line)));
            talk_for_a_while(&mut host, line, guest);
        }
        // One leaves, and one is put out.
        drop(guests.remove(0));
        let (first, why) = wait_for(&mut host, lost);
        assert_eq!(why, None);
        lines.retain(|line| *line != first);
        host.send(lines[0], Note::Out(Why::Differs));
        host.send(lines[0], Note::Bye);
        assert_eq!(wait_for(&mut host, lost), (lines[0], None));
        // Whoever has been there comes again, as often as they like.
        for _ in 0..3 {
            let mut again = visit(&door);
            let (line, _) = wait_for(&mut host, here);
            talk_for_a_while(&mut host, line, &mut again);
            drop(again);
            assert_eq!(wait_for(&mut host, lost), (line, None));
        }
        drop(host);
        let words: Vec<_> = guests.iter_mut().map(|it| wait_for(it, gone)).collect();
        assert_eq!(words, [None, None], "it ends for everybody");
        // Without a goodbye it was not the host who left.
        let (here, there) = tokio::io::duplex(1024);
        let mut guest = Link::open(move |end| talk(here, TO_THE_HOST, end.notes, end.tell));
        drop(there);
        let why = wait_for(&mut guest, gone);
        assert!(why.is_some_and(|why| why.contains("line to the host is broken")));
    }

    #[test]
    fn another_version_is_turned_away_and_the_door_stays_open() {
        let (mut host, door) = host_beside_us();
        let (here_, there) = tokio::io::duplex(1024);
        door.send(there).unwrap();
        // The version before this one says these bytes and hears as many.
        let mut old = Link::open(move |_| async move {
            let mut stream = here_;
            stream.write_all(&encode(Note::Build(12, None))).await?;
            let mut bytes = [0; 16];
            stream.read_exact(&mut bytes).await?;
            ensure!(bytes == *encode(Note::Build(12, None)), OTHER_VERSION);
            Ok(())
        });
        assert_eq!(wait_for(&mut old, gone), Some(OTHER_VERSION.into()));
        assert_eq!(wait_for(&mut host, lost), (1, Some(OTHER_VERSION.into())));
        let mut guest = visit(&door);
        let (line, _) = wait_for(&mut host, here);
        talk_for_a_while(&mut host, line, &mut guest);
    }

    #[test]
    fn the_older_one_reads_that_they_are_the_older_one() {
        let [old, new] = ["0.4.0", "0.10.0"].map(Version::read);
        assert!(differ(old, new).ends_with("Update yours"));
        assert!(differ(new, old).ends_with("They have to update"));
        // One of them was made at home, or both were.
        for (mine, theirs) in [(old, None), (None, new), (None, None), (old, old)] {
            assert_eq!(differ(mine, theirs), OTHER_VERSION);
        }
    }

    fn code(host: &mut Link) -> String {
        let code = wait_for(host, |news| match news {
            News::Code(code) => Some(code),
            News::Gone(why) => panic!("it is over: {why:?}"),
            _ => None,
        });
        assert!(code.starts_with("tc") && code.len() > 40, "{}", code.len());
        code
    }

    /// The real thing over the relays in the internet: `cargo test the_internet -- --ignored`.
    #[test]
    #[ignore = "needs the internet"]
    fn three_ends_meet_through_the_internet() {
        let mut host = Link::host();
        let first_code = code(&mut host);
        // Somebody who changes their mind on the way does not take the place.
        for wait in [0, 30, 300] {
            let hasty = Link::join(first_code.clone(), Progress::default());
            std::thread::sleep(Duration::from_millis(wait));
            let since = Instant::now();
            drop(hasty);
            assert!(since.elapsed() <= GOODBYE * 2, "it took a while to hang up");
        }
        let join = |host: &mut Link, code: &String| {
            let guest = Link::join(code.clone(), Progress::default());
            let (line, way) = wait_for(host, here);
            println!("line {line} takes {way:?}");
            (guest, line)
        };
        let (mut one, line_one) = join(&mut host, &first_code);
        let (mut two, line_two) = join(&mut host, &first_code);
        talk_for_a_while(&mut host, line_one, &mut one);
        talk_for_a_while(&mut host, line_two, &mut two);
        // One of them hangs up and joins again with the same code, and the other one notices nothing.
        for _ in 0..3 {
            drop(one);
            assert_eq!(wait_for(&mut host, lost).1, None);
            let line;
            (one, line) = join(&mut host, &first_code);
            talk_for_a_while(&mut host, line, &mut one);
            talk_for_a_while(&mut host, line_two, &mut two);
        }
        drop(host);
        assert_eq!(wait_for(&mut one, gone), None);
        assert_eq!(wait_for(&mut two, gone), None);
        // The host opens the door again, and the code is still good. Whoever is faster only has to wait.
        for is_early in [false, true] {
            let early = is_early.then(|| Link::join(first_code.clone(), Progress::default()));
            let mut host = Link::host();
            assert_eq!(code(&mut host), first_code);
            let mut guest =
                early.unwrap_or_else(|| Link::join(first_code.clone(), Progress::default()));
            let (line, _) = wait_for(&mut host, here);
            talk_for_a_while(&mut host, line, &mut guest);
        }
    }
}
