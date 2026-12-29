use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
use tokio::io::AsyncWriteExt;
use tokio::net::unix::OwnedWriteHalf;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::RecvError;

use super::room::Bridge;
use crate::mixing::{Audience, HeardVoice, Hearing, Tick, frame_bytes, heard, mix};

pub(super) async fn next_tick(ticks: &mut Receiver<Arc<Tick>>) -> Option<Arc<Tick>> {
    let mut received = ticks.recv().await;
    while matches!(received, Err(RecvError::Lagged(_))) {
        received = ticks.recv().await;
    }
    received.ok()
}

pub(super) fn audible<'tick>(
    bridge: &Bridge,
    hearing: Hearing,
    tick: &'tick Tick,
) -> Vec<&'tick HeardVoice> {
    let audience = if hearing.separate {
        Audience::Everyone
    } else {
        bridge.audience()
    };
    let voices = tick.voices.iter();
    voices
        .filter(|voice| heard(voice.speaker, audience, hearing.bots))
        .collect()
}

fn mixed(voices: &[&HeardVoice]) -> Vec<u8> {
    let pcm = voices.iter().map(|voice| voice.pcm.as_slice());
    frame_bytes(&mix(pcm))
}

pub(super) fn speech_of(bridge: &Bridge, voice: &HeardVoice) -> Option<Value> {
    let user = voice.user?;
    let room = bridge.room();
    Some(json!({
        "user": user.to_string(),
        "name": room.presence.name_of(user),
        "bot": room.presence.is_bot(user),
        "pcm": STANDARD.encode(frame_bytes(&voice.pcm)),
    }))
}

fn line_of(bridge: &Bridge, voice: &HeardVoice) -> Option<Vec<u8>> {
    let speech = speech_of(bridge, voice)?;
    let mut line = serde_json::to_vec(&speech).ok()?;
    line.push(b'\n');
    Some(line)
}

fn separated(bridge: &Bridge, voices: &[&HeardVoice]) -> Vec<u8> {
    let lines = voices.iter().filter_map(|voice| line_of(bridge, voice));
    lines.flatten().collect()
}

fn encoded(bridge: &Bridge, hearing: Hearing, tick: &Tick) -> Vec<u8> {
    let voices = audible(bridge, hearing, tick);
    if hearing.separate {
        separated(bridge, &voices)
    } else {
        mixed(&voices)
    }
}

async fn relayed(
    bridge: &Bridge,
    hearing: Hearing,
    ticks: &mut Receiver<Arc<Tick>>,
    output: &mut OwnedWriteHalf,
) -> Option<()> {
    let tick = next_tick(ticks).await?;
    let bytes = encoded(bridge, hearing, &tick);
    if bytes.is_empty() {
        return Some(());
    }
    output.write_all(&bytes).await.ok()
}

pub(super) async fn relay(bridge: &Bridge, hearing: Hearing, mut output: OwnedWriteHalf) {
    let mut ticks = bridge.ticks.subscribe();
    while relayed(bridge, hearing, &mut ticks, &mut output)
        .await
        .is_some()
    {}
}
