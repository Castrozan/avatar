use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};

use super::room::Bridge;
use super::{audio, calls, playback};
use crate::control::{Outcome, Refusal, Request};

type RequestLines = Lines<BufReader<OwnedReadHalf>>;
type Answering<'bridge> = Pin<Box<dyn Future<Output = ()> + Send + 'bridge>>;

pub(super) fn only_instance(socket: &Path) -> io::Result<File> {
    socket.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    let instance = File::create(socket.with_extension("lock"))?;
    let held = instance.try_lock();
    held.map_err(|_| io::Error::from(io::ErrorKind::AddrInUse))?;
    Ok(instance)
}

pub(super) fn bind(socket: &Path) -> io::Result<UnixListener> {
    drop(std::fs::remove_file(socket));
    UnixListener::bind(socket)
}

pub(super) async fn serve(listener: UnixListener, bridge: Arc<Bridge>) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(answer(Arc::clone(&bridge), stream));
    }
}

async fn answer(bridge: Arc<Bridge>, stream: UnixStream) {
    let (reading, writing) = stream.into_split();
    let mut lines = BufReader::new(reading).lines();
    let line = lines.next_line().await.ok().flatten().unwrap_or_default();
    match serde_json::from_str(&line) {
        Ok(request) => answering(&bridge, request, lines, writing).await,
        Err(_) => reply(writing, &Outcome::refused(Refusal::UnknownRequest)).await,
    }
}

fn answering(
    bridge: &Arc<Bridge>,
    request: Request,
    lines: RequestLines,
    writing: OwnedWriteHalf,
) -> Answering<'_> {
    match request {
        Request::Status => Box::pin(status(bridge, writing)),
        Request::Join => Box::pin(join(bridge, writing)),
        Request::Leave => Box::pin(leave(bridge, writing)),
        Request::Play { path } => Box::pin(play(bridge, path, lines, writing)),
        Request::Capture => Box::pin(capture(bridge, lines, writing)),
        Request::Stream { rate } => Box::pin(stream(bridge, rate, lines, writing)),
    }
}

async fn status(bridge: &Bridge, writing: OwnedWriteHalf) {
    reply(writing, &bridge.status()).await;
}

async fn join(bridge: &Arc<Bridge>, writing: OwnedWriteHalf) {
    reply(writing, &calls::join(bridge).await).await;
}

async fn leave(bridge: &Bridge, writing: OwnedWriteHalf) {
    calls::hang_up(bridge).await;
    reply(writing, &Outcome::DONE).await;
    bridge.hung_up.notify_one();
}

async fn play(bridge: &Bridge, clip: PathBuf, lines: RequestLines, writing: OwnedWriteHalf) {
    let outcome = playback::play(bridge, clip, abandoned(lines)).await;
    reply(writing, &outcome).await;
}

async fn stream(bridge: &Bridge, rate: u32, lines: RequestLines, writing: OwnedWriteHalf) {
    let outcome = playback::stream(bridge, rate, lines.into_inner()).await;
    reply(writing, &outcome).await;
}

async fn capture(bridge: &Bridge, lines: RequestLines, writing: OwnedWriteHalf) {
    tokio::select! {
        () = carried(bridge, writing) => {}
        () = abandoned(lines) => {}
    }
}

async fn carried(bridge: &Bridge, writing: OwnedWriteHalf) {
    tokio::select! {
        () = audio::relay(bridge, writing) => {}
        () = bridge.left() => {}
    }
}

async fn abandoned(mut lines: RequestLines) {
    drop(lines.next_line().await);
}

async fn reply(mut writing: OwnedWriteHalf, answer: &impl Serialize) {
    let Ok(mut line) = serde_json::to_vec(answer) else {
        return;
    };
    line.push(b'\n');
    drop(writing.write_all(&line).await);
}
