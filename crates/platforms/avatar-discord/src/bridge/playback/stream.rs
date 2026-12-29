use std::ops::RangeInclusive;
use std::sync::Arc;

use songbird::Call;
use songbird::input::RawAdapter;
use tokio::io::{AsyncRead, AsyncReadExt, Interest};
use tokio::net::UnixStream;
use tokio::sync::Mutex;
use tokio::sync::mpsc::{Sender, channel};

use crate::bridge::room::Bridge;
use crate::control::{Outcome, Refusal};
use crate::mixing::{FLOAT_SAMPLE_BYTES, PCM_SAMPLE_BYTES, Sounding, StreamedVoice, float_bytes};

const PLAYABLE_RATES: RangeInclusive<u32> = 8000..=48000;
const FRAMES_PER_SECOND: u32 = 50;
const BUFFERED_FRAMES: usize = 5;

pub(in crate::bridge) async fn stream(
    bridge: &Bridge,
    rate: u32,
    pcm: impl AsyncRead + Unpin,
    peer: &UnixStream,
) -> Outcome {
    match bridge.call() {
        Some(call) if PLAYABLE_RATES.contains(&rate) => {
            streamed(bridge, &call, rate, pcm, peer).await
        }
        Some(_) => Outcome::refused(Refusal::UnknownRequest),
        None => Outcome::refused(Refusal::NotInACall),
    }
}

fn frame_samples(rate: u32) -> usize {
    usize::try_from(rate / FRAMES_PER_SECOND).unwrap_or_default()
}

fn voice_of(bridge: &Bridge, rate: u32) -> (Sender<Vec<u8>>, RawAdapter<StreamedVoice>) {
    let (chunks, arriving) = channel(BUFFERED_FRAMES);
    let sounding = Sounding::silent(Arc::clone(&bridge.sounding));
    let silence_bytes = frame_samples(rate) * FLOAT_SAMPLE_BYTES;
    let voice = StreamedVoice::new(arriving, silence_bytes, sounding);
    (chunks, RawAdapter::new(voice, rate, 1))
}

async fn streamed(
    bridge: &Bridge,
    call: &Mutex<Call>,
    rate: u32,
    pcm: impl AsyncRead + Unpin,
    peer: &UnixStream,
) -> Outcome {
    let (chunks, voice) = voice_of(bridge, rate);
    let track = call.lock().await.play_input(voice.into());
    let outcome = until_it_ends(bridge, carried(pcm, chunks, frame_samples(rate), peer)).await;
    drop(track.stop());
    outcome
}

async fn until_it_ends(bridge: &Bridge, carried: impl Future<Output = ()>) -> Outcome {
    tokio::select! {
        () = carried => Outcome::DONE,
        () = bridge.left() => Outcome::refused(Refusal::NotInACall),
    }
}

async fn sent(
    pcm: &mut (impl AsyncRead + Unpin),
    frame: &mut [u8],
    chunks: &Sender<Vec<u8>>,
) -> Option<()> {
    pcm.read_exact(frame).await.ok()?;
    chunks.send(float_bytes(frame)).await.ok()
}

async fn closed(peer: &UnixStream) -> bool {
    peer.ready(Interest::WRITABLE)
        .await
        .is_ok_and(|ready| ready.is_write_closed())
}

async fn carried(
    mut pcm: impl AsyncRead + Unpin,
    chunks: Sender<Vec<u8>>,
    samples: usize,
    peer: &UnixStream,
) {
    let mut frame = vec![0; samples * PCM_SAMPLE_BYTES];
    while sent(&mut pcm, &mut frame, &chunks).await.is_some() {}
    if !closed(peer).await {
        drop(chunks.reserve_many(BUFFERED_FRAMES).await);
    }
}
