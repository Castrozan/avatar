use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use avatar_discord::mixing::{Sounding, StreamedVoice, float_bytes};
use proptest::prelude::*;
use tokio::sync::mpsc::channel;

const SILENCE_BYTES: usize = 8;

fn chunks() -> impl Strategy<Value = Vec<Vec<u8>>> {
    prop::collection::vec(prop::collection::vec(1_u8..=255, 1..32), 0..8)
}

fn read_sizes() -> impl Strategy<Value = Vec<usize>> {
    prop::collection::vec(1_usize..16, 1..8)
}

fn voice_of(chunks: &[Vec<u8>], voices: &Arc<AtomicUsize>) -> StreamedVoice {
    let (arriving, queued) = channel(chunks.len().max(1));
    for chunk in chunks {
        drop(arriving.try_send(chunk.clone()));
    }
    StreamedVoice::new(queued, SILENCE_BYTES, Sounding::silent(Arc::clone(voices)))
}

fn read_some(voice: &mut StreamedVoice, size: usize) -> Vec<u8> {
    let mut buffer = vec![0; size];
    let count = voice.read(&mut buffer).unwrap_or_default();
    buffer.truncate(count);
    buffer
}

fn read_through(voice: &mut StreamedVoice, sizes: &[usize], total: usize) -> Vec<u8> {
    let mut heard = Vec::new();
    let mut sizes = sizes.iter().cycle();
    while heard.len() < total {
        let size = sizes.next().copied().unwrap_or(1);
        heard.extend(read_some(voice, size));
    }
    heard
}

#[test]
fn a_voice_with_nothing_arrived_is_silence_and_nobody_sounds() {
    let voices = Arc::new(AtomicUsize::new(0));
    let mut voice = voice_of(&[], &voices);
    assert_eq!(read_through(&mut voice, &[4], 20), vec![0; 20]);
    assert_eq!(voices.load(Ordering::Relaxed), 0);
}

#[test]
fn the_avatar_sounds_only_while_an_arrived_chunk_is_read() {
    let voices = Arc::new(AtomicUsize::new(0));
    let mut voice = voice_of(&[vec![7; 4]], &voices);
    let sounding = [2, 2, 2].map(|size| {
        read_some(&mut voice, size);
        voices.load(Ordering::Relaxed)
    });
    assert_eq!(sounding, [1, 1, 0]);
}

#[test]
fn a_voice_dropped_mid_chunk_stops_sounding() {
    let voices = Arc::new(AtomicUsize::new(0));
    let mut voice = voice_of(&[vec![7; 4]], &voices);
    read_some(&mut voice, 2);
    assert_eq!(voices.load(Ordering::Relaxed), 1);
    drop(voice);
    assert_eq!(voices.load(Ordering::Relaxed), 0);
}

proptest! {
    #[test]
    fn arrived_chunks_are_heard_whole_and_in_order_before_any_silence(
        chunks in chunks(),
        sizes in read_sizes(),
    ) {
        let spoken = chunks.concat();
        let mut voice = voice_of(&chunks, &Arc::new(AtomicUsize::new(0)));
        let heard = read_through(&mut voice, &sizes, spoken.len() + SILENCE_BYTES);
        prop_assert_eq!(&heard[..spoken.len()], spoken.as_slice());
        prop_assert!(heard[spoken.len()..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn each_sample_becomes_its_fraction_of_full_scale(samples in prop::collection::vec(any::<i16>(), 0..64)) {
        let pcm: Vec<u8> = samples.iter().flat_map(|sample| sample.to_le_bytes()).collect();
        let floats = float_bytes(&pcm);
        let levels = floats.chunks_exact(4).map(|bytes| f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
        let expected = samples.iter().map(|sample| f32::from(*sample) / 32768.0);
        prop_assert_eq!(levels.collect::<Vec<_>>(), expected.collect::<Vec<_>>());
    }
}
