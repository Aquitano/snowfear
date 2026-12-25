//! The way to the other computer. tailcat finds it and encrypts what goes over it, without an account
//! and without a server of ours. It works in the background, on threads of its own.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use tailcat_rust::{
    Address, Admission, Client, ClientConfig, Listener, Server, ServerConfig, Stream,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt},
    sync::mpsc::{self, UnboundedReceiver, UnboundedSender},
};

use super::{GOODBYE, LONGEST_DELAY, Link, News, Note};
use crate::controls::Deeds;

/// The only port the host opens, and only inside the tunnel.
const PORT: u16 = 7;
/// Two computers with different rules would soon be in different worlds.
const BUILD: &str = env!("SNOWFEAR_BUILD");
const OTHER_VERSION: &str = "One of you has a different version of the game";
const PINGS: usize = 12;
/// Two who have reached each other need no longer than this to agree on a start.
const PATIENCE: Duration = Duration::from_secs(10);

/// Whoever runs relays of their own names the list of them here, on both computers.
fn relays() -> Option<String> {
    std::env::var("SNOWFEAR_RELAYS").ok()
}

impl Link {
    pub fn host(seed: u64) -> Self {
        Self::open(move |line| host(seed, line))
    }

    pub fn join(code: String) -> Self {
        Self::open(move |line| join(code, line))
    }

    fn open<F: Future<Output = Result<()>>>(talk: impl FnOnce(Line) -> F + Send + 'static) -> Self {
        let (out, notes) = mpsc::unbounded_channel();
        let (tell, news) = mpsc::unbounded_channel();
        let line = Line {
            notes,
            tell: tell.clone(),
        };
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let ended = match runtime {
                Ok(runtime) => runtime.block_on(talk(line)),
                Err(error) => Err(error.into()),
            };
            // Nobody listens any more if this side has hung up.
            let _ = tell.send(News::Gone(ended.err().map(|error| error.to_string())));
        });
        Self {
            out: Some(out),
            news,
            thread: Some(thread),
        }
    }
}

/// The end of a `Link` that belongs to the background.
struct Line {
    notes: UnboundedReceiver<Note>,
    tell: UnboundedSender<News>,
}

async fn host(seed: u64, mut line: Line) -> Result<()> {
    let config = ServerConfig {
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
    let Some((server, mut listener)) = line.unless_hung_up(starts).await? else {
        return Ok(());
    };
    let _ = line.tell.send(News::Code(server.address().encode()));
    let met = line.unless_hung_up(meet(&mut listener, seed)).await;
    // From now on every other visitor finds a closed door.
    drop(listener);
    let ended = match met {
        Ok(Some((stream, start))) => talk(stream, start, line).await,
        other => other.map(|_| ()),
    };
    let _ = server.drain_tcp(GOODBYE / 2).await;
    let _ = server.close().await;
    ended
}

/// The first visitor who stays long enough to agree on a start.
async fn meet(listener: &mut Listener, seed: u64) -> Result<(Stream, Note)> {
    let mut stream = listener.accept().await?;
    loop {
        tokio::select! {
            met = greet(&mut stream, Some(seed)) => match met {
                Ok(start) => return Ok((stream, start.context(OTHER_VERSION)?)),
                Err(_) => stream = listener.accept().await?,
            },
            // They have hung up on the way and called again.
            newer = listener.accept() => stream = newer?,
        }
    }
}

async fn join(code: String, mut line: Line) -> Result<()> {
    let meets = async {
        let nobody = "Nobody answers at this code";
        let mut config = ClientConfig::new(Address::parse(&code).context("This is not a code")?);
        config.derp_map_url = relays();
        let client = Client::connect(config).await.context(nobody)?;
        let mut stream = client.dial(PORT).await.context(nobody)?;
        let start = greet(&mut stream, None).await.context("They hung up")?;
        Ok((client, stream, start.context(OTHER_VERSION)?))
    };
    let Some((client, stream, start)) = line.unless_hung_up(meets).await? else {
        return Ok(());
    };
    let ended = talk(stream, start, line).await;
    let _ = client.drain_tcp(GOODBYE / 2).await;
    let _ = client.close().await;
    ended
}

impl Line {
    /// Nothing is sent before the two have met, so the end of the notes means that the player here
    /// has changed their mind.
    async fn unless_hung_up<T>(
        &mut self,
        work: impl Future<Output = Result<T>>,
    ) -> Result<Option<T>> {
        tokio::select! {
            done = work => done.map(Some),
            _ = self.notes.recv() => Ok(None),
        }
    }
}

/// Carries notes in both directions until one side has enough.
async fn talk(stream: impl AsyncRead + AsyncWrite, start: Note, line: Line) -> Result<()> {
    let Line { mut notes, tell } = line;
    let _ = tell.send(News::Note(start));

    let (mut from_there, mut to_there) = tokio::io::split(stream);
    let reads = async {
        loop {
            match read(&mut from_there).await {
                Ok(Note::Bye) | Err(_) => return,
                Ok(note) => {
                    let _ = tell.send(News::Note(note));
                }
            }
        }
    };
    let writes = async {
        while let Some(note) = notes.recv().await {
            if write(&mut to_there, note).await.is_err() {
                return;
            }
        }
        let _ = write(&mut to_there, Note::Bye).await;
        let _ = to_there.shutdown().await;
    };
    tokio::select! {
        () = reads => {}
        () = writes => {}
    }
    Ok(())
}

/// Compares the versions and measures the way. `None` if the versions differ. The host has a seed for
/// the world of both.
async fn greet(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    seed: Option<u64>,
) -> Result<Option<Note>> {
    tokio::time::timeout(PATIENCE, exchange(stream, seed)).await?
}

async fn exchange(
    stream: &mut (impl AsyncRead + AsyncWrite + Unpin),
    seed: Option<u64>,
) -> Result<Option<Note>> {
    let build = Note::Build(BUILD.parse()?);
    write(stream, build).await?;
    if read(stream).await? != build {
        return Ok(None);
    }
    let Some(seed) = seed else {
        loop {
            match read(stream).await? {
                Note::Ping => write(stream, Note::Pong).await?,
                start @ Note::Start { .. } => return Ok(Some(start)),
                other => bail!("unexpected {other:?}"),
            }
        }
    };
    // tailcat begins with a detour and needs a moment to find the straight way.
    let mut longest = Duration::ZERO;
    for ping in 0..PINGS {
        let since = Instant::now();
        write(stream, Note::Ping).await?;
        read(stream).await?;
        if ping >= PINGS / 2 {
            longest = longest.max(since.elapsed());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let delay = delay_for(longest);
    let start = Note::Start { seed, delay };
    write(stream, start).await?;
    Ok(Some(start))
}

/// Steps until a key counts, so that it has arrived on the other side by then.
fn delay_for(there_and_back: Duration) -> u32 {
    let steps = there_and_back.as_secs_f32() / 2.0 * crate::steps::PER_SECOND as f32;
    (steps.ceil() as u32 + 2).clamp(3, LONGEST_DELAY)
}

/// What kind of note it is, a small number, and the rest.
const NOTE_LENGTH: usize = 1 + 4 + Deeds::LENGTH;

async fn write(to: &mut (impl AsyncWriteExt + Unpin), note: Note) -> Result<()> {
    Ok(to.write_all(&encode(note)).await?)
}

async fn read(from: &mut (impl AsyncReadExt + Unpin)) -> Result<Note> {
    let mut bytes = [0; NOTE_LENGTH];
    from.read_exact(&mut bytes).await?;
    decode(bytes)
}

fn encode(note: Note) -> [u8; NOTE_LENGTH] {
    let mut rest = [0; Deeds::LENGTH];
    let mut large = |number: u64| rest[..8].copy_from_slice(&number.to_le_bytes());
    let (kind, small) = match note {
        Note::Build(build) => {
            large(build);
            (0, 0)
        }
        Note::Ping => (1, 0),
        Note::Pong => (2, 0),
        Note::Start { seed, delay } => {
            large(seed);
            (3, delay)
        }
        Note::Keys { deeds, in_store } => {
            rest = deeds.write();
            (4, in_store)
        }
        Note::Sum { step, sum } => {
            large(sum);
            (5, step)
        }
        Note::Bye => (6, 0),
    };
    let mut bytes = [kind; NOTE_LENGTH];
    bytes[1..5].copy_from_slice(&small.to_le_bytes());
    bytes[5..].copy_from_slice(&rest);
    bytes
}

fn decode(bytes: [u8; NOTE_LENGTH]) -> Result<Note> {
    let [kind, a, b, c, d, rest @ ..] = bytes;
    let small = u32::from_le_bytes([a, b, c, d]);
    let [a, b, c, d, e, f, g, h, ..] = rest;
    let large = u64::from_le_bytes([a, b, c, d, e, f, g, h]);
    Ok(match kind {
        0 => Note::Build(large),
        1 => Note::Ping,
        2 => Note::Pong,
        3 => Note::Start {
            seed: large,
            delay: small,
        },
        4 => Note::Keys {
            deeds: Deeds::read(rest),
            in_store: small,
        },
        5 => Note::Sum {
            step: small,
            sum: large,
        },
        6 => Note::Bye,
        _ => bail!("not a note"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_note_arrives_as_it_was() {
        for note in [
            Note::Build(u64::MAX - 3),
            Note::Ping,
            Note::Pong,
            Note::Start { seed: 77, delay: 5 },
            Note::Keys {
                deeds: Deeds::any(&mut fastrand::Rng::with_seed(3)),
                in_store: 3,
            },
            Note::Sum { step: 9, sum: 1 },
            Note::Bye,
        ] {
            assert_eq!(decode(encode(note)).unwrap(), note);
        }
        assert!(decode([9; NOTE_LENGTH]).is_err());
    }

    #[test]
    fn a_longer_way_needs_more_steps() {
        let delays = [0, 40, 100, 900].map(|ms| delay_for(Duration::from_millis(ms)));
        assert_eq!(delays, [3, 4, 5, 15]);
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

    fn note(news: News) -> Option<Note> {
        match news {
            News::Note(note) => Some(note),
            News::Gone(why) => panic!("it is over: {why:?}"),
            News::Code(_) => None,
        }
    }

    fn talk_for_a_while(host: &mut Link, guest: &mut Link) {
        let mut rng = fastrand::Rng::with_seed(1);
        for in_store in 0..100 {
            let deeds = Deeds::any(&mut rng);
            let keys = Note::Keys { deeds, in_store };
            host.send(keys);
            guest.send(keys);
            assert_eq!(wait_for(guest, note), keys);
            assert_eq!(wait_for(host, note), keys);
        }
    }

    /// Everything but the way between the two.
    #[test]
    fn two_ends_agree_on_a_start_and_part() {
        let (here, there) = tokio::io::duplex(1024);
        let end = |mut stream: tokio::io::DuplexStream, seed: Option<u64>| {
            Link::open(move |line| async move {
                let start = greet(&mut stream, seed).await?.context(OTHER_VERSION)?;
                talk(stream, start, line).await
            })
        };
        let (mut host, mut guest) = (end(here, Some(42)), end(there, None));
        let starts = [wait_for(&mut host, note), wait_for(&mut guest, note)];
        assert!(matches!(starts[0], Note::Start { seed: 42, .. }));
        assert_eq!(starts[0], starts[1]);
        talk_for_a_while(&mut host, &mut guest);
        drop(guest);
        let why = wait_for(&mut host, |news| match news {
            News::Gone(why) => Some(why),
            _ => None,
        });
        assert_eq!(why, None);
    }

    /// The real thing over the relays in the internet: `cargo test the_internet -- --ignored`.
    #[test]
    #[ignore = "needs the internet"]
    fn two_ends_meet_through_the_internet() {
        let mut host = Link::host(42);
        let code = wait_for(&mut host, |news| match news {
            News::Code(code) => Some(code),
            News::Gone(why) => panic!("it is over: {why:?}"),
            News::Note(_) => None,
        });
        assert!(code.starts_with("tc") && code.len() > 40, "{}", code.len());
        // Somebody who changes their mind on the way does not take the place.
        for wait in [0, 30, 300] {
            let hasty = Link::join(code.clone());
            std::thread::sleep(Duration::from_millis(wait));
            let since = Instant::now();
            drop(hasty);
            assert!(since.elapsed() <= GOODBYE * 2, "it took a while to hang up");
        }
        let mut guest = Link::join(code);
        let starts = [wait_for(&mut host, note), wait_for(&mut guest, note)];
        println!("{:?}", starts[0]);
        assert_eq!(starts[0], starts[1]);
        talk_for_a_while(&mut host, &mut guest);
        drop(guest);
        let why = wait_for(&mut host, |news| match news {
            News::Gone(why) => Some(why),
            _ => None,
        });
        assert_eq!(why, None);
    }
}
