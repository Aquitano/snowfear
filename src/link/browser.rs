//! Browser TCP streams. The worker runs Tailcat. Each direction has at most
//! one request in flight, so a slow player backpressures the same way as on desktop.
use std::{
    io,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU32, Ordering},
    },
    task::{Context, Poll, ready},
    time::Duration,
};

use anyhow::{Context as _, Result, anyhow, ensure};
use js_sys::{Array, Promise, Uint8Array};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf},
    sync::mpsc,
};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::{
    Link, News, Note, TO_THE_HOST,
    crew::Book,
    tunnel::{self, BROWSING, End, PORT, STATUS},
};
use crate::legacy::Progress;

#[wasm_bindgen]
extern "C" {
    fn snowfearRequest(op: &str, id: u32, data: JsValue) -> Promise;
    fn snowfearSleep(ms: u32) -> Promise;
}

pub(super) mod time {
    use super::*;

    pub async fn sleep(duration: Duration) {
        let _ = JsFuture::from(snowfearSleep(duration.as_millis() as u32)).await;
    }

    pub async fn timeout<T>(duration: Duration, job: impl Future<Output = T>) -> Result<T> {
        tokio::select! {
            result = job => Ok(result),
            _ = sleep(duration) => Err(anyhow!("Connection timed out")),
        }
    }
}

fn connection_error(error: JsValue) -> anyhow::Error {
    match error.as_string().as_deref() {
        Some("changed") => anyhow!("Crew changed. Reopen Saved crew"),
        Some("busy") => anyhow!("Saved crew is in use in another tab"),
        _ => anyhow!("Could not connect to Tailcat"),
    }
}

pub(super) async fn text(op: &str, id: u32, data: &str) -> Result<String> {
    JsFuture::from(snowfearRequest(op, id, data.into()))
        .await
        .map_err(connection_error)?
        .as_string()
        .context("Could not connect to Tailcat")
}

struct Socket(u32);

impl Socket {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(1);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }

    async fn accept(&self, port: u16) -> Result<Stream> {
        let stream = Self::new();
        let args = Array::of2(&self.0.into(), &port.into());
        JsFuture::from(snowfearRequest("accept", stream.0, args.into()))
            .await
            .map_err(|_| anyhow!("The connection closed"))?;
        Ok(Stream::new(stream))
    }

    async fn dial(code: &str, book: &str, port: u16) -> Result<Stream> {
        let stream = Self::new();
        let args = Array::of3(&code.into(), &book.into(), &port.into());
        JsFuture::from(snowfearRequest("dial", stream.0, args.into()))
            .await
            .map_err(connection_error)?;
        Ok(Stream::new(stream))
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        let _ = snowfearRequest("close", self.0, JsValue::NULL);
    }
}

struct Stream {
    socket: Socket,
    reading: Option<JsFuture>,
    writing: Option<JsFuture>,
    buffer: io::Cursor<Vec<u8>>,
}

impl Stream {
    fn new(socket: Socket) -> Self {
        Self {
            socket,
            reading: None,
            writing: None,
            buffer: io::Cursor::default(),
        }
    }

    // Run all probes beside the TCP socket. A slow WebGL frame between each
    // byte would count as network latency and could time out the whole call.
    async fn handshake(
        &self,
        progress: Option<Progress>,
    ) -> Result<tunnel::Met<(Duration, Vec<u8>)>> {
        let args = Array::new();
        args.push(&Uint8Array::from(
            tunnel::encode(tunnel::hello()?).as_slice(),
        ));
        args.push(&(tunnel::PINGS as u32).into());
        args.push(&(tunnel::PATIENCE.as_millis() as u32).into());
        args.push(&tunnel::encode(Note::Ping)[0].into());
        args.push(&tunnel::encode(Note::Pong)[0].into());
        args.push(&(Progress::LENGTH as u32).into());
        if let Some(progress) = progress {
            args.push(&Uint8Array::from(progress.pack().as_slice()));
        }
        let result = JsFuture::from(snowfearRequest("handshake", self.socket.0, args.into()))
            .await
            .map_err(connection_error)?;
        let fields = Array::from(&result);
        let hello = Uint8Array::new(&fields.get(0)).to_vec();
        let note = tunnel::read(&mut hello.as_slice()).await?;
        Ok(tunnel::compare(note)?.map(|()| {
            let micros = fields.get(1).as_f64().unwrap_or_default() as u64;
            (
                Duration::from_micros(micros),
                Uint8Array::new(&fields.get(2)).to_vec(),
            )
        }))
    }
}

impl tunnel::Visitor for Stream {
    async fn greet(&mut self) -> Result<tunnel::Met<(Duration, Progress)>> {
        match self.handshake(None).await? {
            Err(why) => Ok(Err(why)),
            Ok((way, bytes)) => {
                let guest = Progress::unpack(&bytes).context("invalid starting skills")?;
                Ok(Ok((way, guest)))
            }
        }
    }
}

fn poll_request(
    slot: &mut Option<JsFuture>,
    cx: &mut Context<'_>,
    start: impl FnOnce() -> Promise,
) -> Poll<io::Result<JsValue>> {
    let job = slot.get_or_insert_with(|| start().into());
    let result = ready!(Pin::new(job).poll(cx));
    *slot = None;
    Poll::Ready(result.map_err(|_| io::ErrorKind::BrokenPipe.into()))
}

impl AsyncRead for Stream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.buffer.position() == self.buffer.get_ref().len() as u64 && buf.remaining() > 0 {
            let id = self.socket.0;
            let bytes = ready!(poll_request(&mut self.reading, cx, || snowfearRequest(
                "read",
                id,
                JsValue::NULL
            )))?;
            self.buffer = io::Cursor::new(Uint8Array::new(&bytes).to_vec());
        }
        Pin::new(&mut self.buffer).poll_read(cx, buf)
    }
}

impl AsyncWrite for Stream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let id = self.socket.0;
        let count = ready!(poll_request(&mut self.writing, cx, || snowfearRequest(
            "write",
            id,
            Uint8Array::from(bytes).into()
        )))?;
        Poll::Ready(Ok(count.as_f64().unwrap_or_default() as usize))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.poll_flush(cx)
    }
}

impl Link {
    /// The worker posts this reply behind all its earlier messages. It
    /// needs no network traffic, even when the guest has lost the line.
    pub fn check_worker() -> tokio::sync::oneshot::Receiver<()> {
        let (done, reply) = tokio::sync::oneshot::channel();
        spawn_local(async move {
            let _ = JsFuture::from(snowfearRequest("check", 0, JsValue::NULL)).await;
            let _ = done.send(());
        });
        reply
    }

    pub(super) fn open<F: Future<Output = Result<()>> + 'static>(
        run: impl FnOnce(End) -> F + 'static,
    ) -> Self {
        let (out, notes) = mpsc::unbounded_channel();
        let (tell, news) = mpsc::channel(tunnel::MOST_NEWS);
        let end = End {
            notes,
            tell: tell.clone(),
        };
        spawn_local(async move {
            let why = run(end).await.err().map(|e| e.to_string());
            let _ = tell.send(News::Gone(why)).await;
        });
        Self {
            out: Some(out),
            news,
            thread: None,
        }
    }

    pub fn host() -> Self {
        Self::open(|end| host(end, None))
    }

    pub fn host_crew(book: Book, status: Arc<AtomicU8>) -> Self {
        Self::open(move |end| host(end, Some((book, status))))
    }

    pub fn join(code: String, progress: Progress) -> Self {
        Self::open(move |end| join(end, code, None, progress))
    }

    pub fn join_friend(book: Book, index: usize, progress: Progress) -> Self {
        Self::open(move |end| join(end, book.friend(index).into(), Some(book), progress))
    }
}

async fn host(mut end: End, crew: Option<(Book, Arc<AtomicU8>)>) -> Result<()> {
    let server = Socket::new();
    let start = async {
        let data = if let Some((book, _)) = &crew {
            drop(BROWSING.lock().await);
            book.data()
        } else {
            ""
        };
        text("host", server.0, data).await
    };
    let Some(code) = end.unless_hung_up(start).await? else {
        return Ok(());
    };
    if let Some((book, status)) = crew {
        ensure!(book.invite() == code, "Crew address changed");
        let _ = end.tell.send(News::Open(book.name())).await;
        let display = async {
            let build: u64 = tunnel::BUILD.parse()?;
            loop {
                let mut stream = server.accept(STATUS).await?;
                // Send the whole board in one worker turn. A slow frame
                // between writes could leave a guest with only the build.
                let mut reply = [0; 9];
                reply[..8].copy_from_slice(&build.to_be_bytes());
                reply[8] = status.load(Ordering::Relaxed);
                let _ = time::timeout(Duration::from_secs(1), stream.write_all(&reply)).await;
            }
        };
        tokio::select! {
            result = tunnel::welcome(end, async || server.accept(PORT).await) => result,
            result = display => result,
        }
    } else {
        let _ = end.tell.send(News::Code(code)).await;
        tunnel::welcome(end, async || server.accept(PORT).await).await
    }
}

pub(super) async fn visit_board(book: &Book, index: usize) -> Result<String> {
    let mut stream = Socket::dial(book.friend(index), book.data(), STATUS).await?;
    tunnel::listing(stream.read_u64().await?, stream.read_u8().await?)
}

async fn join(mut end: End, code: String, book: Option<Book>, progress: Progress) -> Result<()> {
    let connect = async {
        let data = if let Some(book) = &book {
            drop(BROWSING.lock().await);
            book.data()
        } else {
            ""
        };
        let stream = Socket::dial(&code, data, PORT).await?;
        stream
            .handshake(Some(progress))
            .await?
            .map_err(anyhow::Error::msg)?;
        Ok(stream)
    };
    let connect = async { time::timeout(tunnel::TRIES_FOR, connect).await? };
    let Some(stream) = end.unless_hung_up(connect).await? else {
        return Ok(());
    };
    tunnel::talk(stream, TO_THE_HOST, end.notes, end.tell).await
}
