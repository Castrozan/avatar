use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::Serialize;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::net::{UnixListener, UnixStream};

use super::hub::Hub;
use super::slot::Slot;
use super::{calls, connecting, keeping, playback, relaying, watching};
use crate::control::{BotStatus, Command, Outcome, Refusal, Request, Status};
use crate::mixing::Hearing;
use crate::presence::Snowflake;

type RequestLines = Lines<BufReader<OwnedReadHalf>>;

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

pub(super) async fn serve(listener: UnixListener, hub: Arc<Hub>) {
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(answer(Arc::clone(&hub), stream));
    }
}

async fn answer(hub: Arc<Hub>, stream: UnixStream) {
    let (reading, writing) = stream.into_split();
    let mut lines = BufReader::new(reading).lines();
    let line = lines.next_line().await.ok().flatten().unwrap_or_default();
    match serde_json::from_str(&line) {
        Ok(request) => answering(&hub, request, lines, writing).await,
        Err(_) => reply(writing, &Outcome::refused(Refusal::UnknownRequest)).await,
    }
}

async fn answering(hub: &Arc<Hub>, request: Request, lines: RequestLines, writing: OwnedWriteHalf) {
    if let Command::Status = request.command {
        return status(hub, request.bot.as_deref(), writing).await;
    }
    let Some(slot) = hub.slot(request.bot.as_deref()) else {
        return reply(writing, &Outcome::refused(Refusal::UnknownBot)).await;
    };
    dispatch(hub, slot, request.command, lines, writing).await;
}

async fn dispatch(
    hub: &Arc<Hub>,
    slot: &Arc<Slot>,
    command: Command,
    lines: RequestLines,
    writing: OwnedWriteHalf,
) {
    match command {
        Command::Status => {}
        Command::Join { channel } => join(hub, slot, channel, writing).await,
        Command::Leave => leave(slot, writing).await,
        Command::Play { path } => play(slot, path, lines, writing).await,
        Command::Capture { bots, separate } => {
            capture(slot, Hearing { bots, separate }, lines, writing).await;
        }
        Command::Stream { rate } => stream(slot, rate, lines, writing).await,
        Command::Hear { bots } => hear(slot, bots, lines, writing).await,
    }
}

async fn status(hub: &Hub, bot: Option<&str>, writing: OwnedWriteHalf) {
    let Some(slots) = listed(hub, bot) else {
        return reply(writing, &Outcome::refused(Refusal::UnknownBot)).await;
    };
    let mut bots = Vec::new();
    for slot in slots {
        let call = slot.connected().await.map(|bridge| bridge.status());
        bots.push(BotStatus {
            name: slot.name.clone(),
            default: slot.name == hub.default_bot,
            call: call.unwrap_or_default(),
        });
    }
    reply(writing, &Status { bots }).await;
}

fn listed<'hub>(hub: &'hub Hub, bot: Option<&str>) -> Option<Vec<&'hub Arc<Slot>>> {
    match bot {
        None => Some(hub.slots().iter().collect()),
        Some(_) => hub.slot(bot).map(|slot| vec![slot]),
    }
}

async fn join(
    hub: &Arc<Hub>,
    slot: &Arc<Slot>,
    channel: Option<Snowflake>,
    writing: OwnedWriteHalf,
) {
    let mut held = slot.bridge.lock().await;
    let bridge = match held.clone() {
        Some(bridge) => bridge,
        None => match connecting::connect(hub, slot).await {
            Ok(bridge) => held.insert(bridge).clone(),
            Err(refusal) => return reply(writing, &Outcome::refused(refusal)).await,
        },
    };
    let outcome = calls::join(&bridge, channel).await;
    if !outcome.succeeded() && !bridge.status().joined {
        held.take();
        keeping::close(&bridge).await;
    }
    reply(writing, &outcome).await;
}

async fn leave(slot: &Slot, writing: OwnedWriteHalf) {
    let left = slot.bridge.lock().await.take();
    if let Some(bridge) = left {
        keeping::close(&bridge).await;
    }
    reply(writing, &Outcome::DONE).await;
}

async fn play(slot: &Slot, clip: PathBuf, lines: RequestLines, writing: OwnedWriteHalf) {
    let outcome = match slot.connected().await {
        Some(bridge) => playback::play(&bridge, clip, abandoned(lines)).await,
        None => Outcome::refused(Refusal::NotInACall),
    };
    reply(writing, &outcome).await;
}

async fn stream(slot: &Slot, rate: u32, lines: RequestLines, writing: OwnedWriteHalf) {
    let outcome = match slot.connected().await {
        Some(bridge) => {
            playback::stream(&bridge, rate, lines.into_inner(), writing.as_ref()).await
        }
        None => Outcome::refused(Refusal::NotInACall),
    };
    reply(writing, &outcome).await;
}

async fn hear(slot: &Slot, bots: bool, lines: RequestLines, mut writing: OwnedWriteHalf) {
    let Some(bridge) = slot.connected().await else {
        return reply(writing, &Outcome::refused(Refusal::NotInACall)).await;
    };
    tokio::select! {
        _ = watching::watch(&bridge, bots, &mut writing) => {}
        () = abandoned(lines) => {}
    }
}

async fn capture(slot: &Slot, hearing: Hearing, lines: RequestLines, writing: OwnedWriteHalf) {
    let Some(bridge) = slot.connected().await else {
        return;
    };
    tokio::select! {
        () = carried(&bridge, hearing, writing) => {}
        () = abandoned(lines) => {}
    }
}

async fn carried(bridge: &super::room::Bridge, hearing: Hearing, writing: OwnedWriteHalf) {
    tokio::select! {
        () = relaying::relay(bridge, hearing, writing) => {}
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
