//! The way to the other computer. tailcat finds it and encrypts what goes over it, without an account
//! and without a server of ours. It works in the background, on threads of its own.

use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use tailcat::{Client, Server, ServerConfig, TcpHandler};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt, DuplexStream},
    sync::mpsc::{self, UnboundedReceiver, UnboundedSender},
};

use super::{GOODBYE, LONGEST_DELAY, Link, News, Note};
use crate::controls::Input;

/// The only port the host opens, and only inside the tunnel.
const PORT: u16 = 7;
/// Two computers with different rules would soon be in different worlds.
const BUILD: &str = env!("SNOWFEAR_BUILD");
const OTHER_VERSION: &str = "One of you has a different version of the game";
const PINGS: usize = 12;
/// Two who have reached each other need no longer than this to agree on a start.
const PATIENCE: Duration = Duration::from_secs(10);

impl Link {
    pub fn host(seed: u64) -> Self {
        // Whoever runs relays of their own names the list of them here. The code carries on from there.
        let config = ServerConfig {
            derp_map_url: std::env::var("SNOWFEAR_RELAYS").ok(),
            ..ServerConfig::default()
        };
        Self::open(move |line| host(seed, config, line))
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

async fn host(seed: u64, config: ServerConfig, mut line: Line) -> Result<()> {
    let (arrives, mut arrivals) = mpsc::channel(1);
    let config = ServerConfig {
        on_tcp: Some(Arc::new(move |port| {
            let arrives = arrives.clone();
            let handler: TcpHandler = Arc::new(move |stream| {
                let arrives = arrives.clone();
                Box::pin(async move {
                    let _ = arrives.try_send(stream);
                })
            });
            (port == PORT).then_some(handler)
        })),
        ..config
    };
    let starts = async {
        let server = Server::start(config).await;
        server.context("No connection to the internet")
    };
    let Some(server) = line.unless_hung_up(starts).await? else {
        return Ok(());
    };
    let _ = line.tell.send(News::Code(server.tailcat_addr()));
    let meets = async {
        let mut stream = next_visitor(&mut arrivals).await?;
        loop {
            tokio::select! {
                met = greet(&mut stream, Some(seed)) => match met {
                    Ok(start) => return Ok((stream, start.context(OTHER_VERSION)?)),
                    Err(_) => stream = next_visitor(&mut arrivals).await?,
                },
                // They have hung up on the way and called again.
                newer = next_visitor(&mut arrivals) => stream = newer?,
            }
        }
    };
    let met = line.unless_hung_up(meets).await;
    // From now on every other visitor finds a closed door.
    drop(arrivals);
    let ended = match met {
        Ok(Some((stream, start))) => talk(stream, start, line).await,
        other => other.map(|_| ()),
    };
    let _ = server.drain_tcp(GOODBYE / 2).await;
    server.close().await;
    ended
}

async fn next_visitor(arrivals: &mut mpsc::Receiver<DuplexStream>) -> Result<DuplexStream> {
    arrivals.recv().await.context("tailcat has stopped")
}

async fn join(code: String, mut line: Line) -> Result<()> {
    let meets = async {
        let nobody = "Nobody answers at this code";
        let client = Client::connect(&code, None, None).await.context(nobody)?;
        let mut stream = client.dial_tcp_port(PORT).await.context(nobody)?;
        let start = greet(&mut stream, None).await.context("They hung up")?;
        Ok((client, stream, start.context(OTHER_VERSION)?))
    };
    let Some((client, stream, start)) = line.unless_hung_up(meets).await? else {
        return Ok(());
    };
    let ended = talk(stream, start, line).await;
    let _ = client.drain_tcp(GOODBYE / 2).await;
    client.close().await;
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
async fn talk(stream: DuplexStream, start: Note, line: Line) -> Result<()> {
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
async fn greet(stream: &mut DuplexStream, seed: Option<u64>) -> Result<Option<Note>> {
    tokio::time::timeout(PATIENCE, exchange(stream, seed)).await?
}

async fn exchange(stream: &mut DuplexStream, seed: Option<u64>) -> Result<Option<Note>> {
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

const NOTE_LENGTH: usize = 13;

async fn write(to: &mut (impl AsyncWriteExt + Unpin), note: Note) -> Result<()> {
    Ok(to.write_all(&encode(note)).await?)
}

async fn read(from: &mut (impl AsyncReadExt + Unpin)) -> Result<Note> {
    let mut bytes = [0; NOTE_LENGTH];
    from.read_exact(&mut bytes).await?;
    decode(bytes)
}

fn encode(note: Note) -> [u8; NOTE_LENGTH] {
    let (kind, small, large) = match note {
        Note::Build(build) => (0, 0, build),
        Note::Ping => (1, 0, 0),
        Note::Pong => (2, 0, 0),
        Note::Start { seed, delay } => (3, delay, seed),
        Note::Keys { input, in_store } => (4, input.0, u64::from(in_store)),
        Note::Sum { step, sum } => (5, step, sum),
        Note::Bye => (6, 0, 0),
    };
    let mut bytes = [kind; NOTE_LENGTH];
    bytes[1..5].copy_from_slice(&small.to_le_bytes());
    bytes[5..].copy_from_slice(&large.to_le_bytes());
    bytes
}

fn decode(bytes: [u8; NOTE_LENGTH]) -> Result<Note> {
    let [kind, a, b, c, d, large @ ..] = bytes;
    let (small, large) = (u32::from_le_bytes([a, b, c, d]), u64::from_le_bytes(large));
    Ok(match kind {
        0 => Note::Build(large),
        1 => Note::Ping,
        2 => Note::Pong,
        3 => Note::Start {
            seed: large,
            delay: small,
        },
        4 => Note::Keys {
            input: Input(small),
            in_store: large as u32,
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
                input: Input(0b1011),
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
        while since.elapsed() < Duration::from_secs(20) {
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

    /// The real thing, with a relay on this computer instead of the one in the internet.
    #[test]
    fn two_ends_meet_through_tailcat() {
        let mut host = Link::open(|line| async move {
            let (region, _relay) = tailcat::derp::start_local_relay().await?;
            let config = ServerConfig {
                region: Some(region),
                ..ServerConfig::default()
            };
            super::host(42, config, line).await
        });
        let code = wait_for(&mut host, |news| match news {
            News::Code(code) => Some(code),
            _ => None,
        });
        assert!(code.starts_with("tc"));
        // Somebody who changes their mind on the way does not take the place.
        for wait in [0, 30, 300] {
            let hasty = Link::join(code.clone());
            std::thread::sleep(Duration::from_millis(wait));
            let since = Instant::now();
            drop(hasty);
            assert!(since.elapsed() < GOODBYE, "it took a while to hang up");
        }
        let mut guest = Link::join(code);
        let note = |news| match news {
            News::Note(note) => Some(note),
            _ => None,
        };
        let starts = [wait_for(&mut host, note), wait_for(&mut guest, note)];
        assert!(matches!(starts[0], Note::Start { seed: 42, .. }));
        assert_eq!(starts[0], starts[1]);

        for number in 0..100 {
            let keys = Note::Keys {
                input: Input(number),
                in_store: 0,
            };
            host.send(keys);
            guest.send(keys);
            assert_eq!(wait_for(&mut guest, note), keys);
            assert_eq!(wait_for(&mut host, note), keys);
        }
        drop(guest);
        let why = wait_for(&mut host, |news| match news {
            News::Gone(why) => Some(why),
            _ => None,
        });
        assert_eq!(why, None);
    }
}
