use std::collections::{HashMap, HashSet};
use std::time::Duration;

use unicode_segmentation::UnicodeSegmentation;

use crate::session::ClientId;
use crate::speaking::runtime::channel::ChannelRelease;
use crate::speaking::runtime::players::{PlaybackTarget, RunningPlayback, StopAction};
use crate::speaking::{SpeakRequest, SpeechTiming};
use crate::speech::chunk_sequence::SpeechChunkSequence;
use crate::synthesis::contract::{GeneratedSpeech, SpeechRequest, SpeechSource};

#[derive(Clone, Copy)]
pub(super) struct PlayingChunk {
    pub(super) index: usize,
    pub(super) started_ms: u64,
    pub(super) seconds: f64,
}

impl PlayingChunk {
    fn share_played(&self, now_ms: u64) -> f64 {
        let elapsed = Duration::from_millis(now_ms.saturating_sub(self.started_ms));
        (elapsed.as_secs_f64() / self.seconds).clamp(0.0, 1.0)
    }
}

fn words_within(text: &str, share: f64) -> &str {
    let audible = text.chars().count() as f64 * share;
    let mut spoken = 0;
    let end = text
        .split_word_bound_indices()
        .map(|(start, word)| {
            spoken += word.chars().count();
            (start + word.len(), spoken)
        })
        .take_while(|(_, spoken)| *spoken as f64 <= audible)
        .last()
        .map_or(0, |(end, _)| end);
    text[..end].trim_end()
}

#[derive(Default)]
pub(super) struct Progress {
    pub(super) timing: SpeechTiming,
    pub(super) sources: Vec<SpeechSource>,
    pub(super) failure: Option<String>,
    pub(super) chunk_error: Option<String>,
    pub(super) requested: HashSet<usize>,
    pub(super) wanted: HashSet<usize>,
    pub(super) failed: HashMap<usize, String>,
    pub(super) sequence: Option<SpeechChunkSequence>,
    pub(super) ready: HashMap<usize, GeneratedSpeech>,
    pub(super) stops: Vec<StopAction>,
    pub(super) release: Option<ChannelRelease>,
    playing_chunk: Option<PlayingChunk>,
}

impl Progress {
    fn received_at(received_ms: u64) -> Self {
        Self {
            timing: SpeechTiming::received_at(received_ms),
            ..Self::default()
        }
    }
}

pub(super) struct Turn {
    pub(super) client: ClientId,
    pub(super) request: SpeakRequest,
    pub(super) chunks: Vec<String>,
    pub(super) targets: Vec<PlaybackTarget>,
    pub(super) progress: Progress,
}

impl Turn {
    pub(super) fn new(
        client: ClientId,
        request: SpeakRequest,
        chunks: Vec<String>,
        targets: Vec<PlaybackTarget>,
        received_ms: u64,
    ) -> Self {
        Self {
            client,
            request,
            chunks,
            targets,
            progress: Progress::received_at(received_ms),
        }
    }

    pub(super) fn begin_synthesis(&mut self, index: usize, now_ms: u64) -> Option<SpeechRequest> {
        let text = self.chunks.get(index)?.clone();
        self.progress.requested.insert(index).then_some(())?;
        self.progress.timing.synthesis_started.get_or_insert(now_ms);
        Some(SpeechRequest {
            text,
            output_id: self.request.output_id(index),
            voice: self.request.voice.clone(),
            emotion: self.request.emotion.clone(),
            model: self.request.model.clone(),
            ..SpeechRequest::default()
        })
    }

    pub(super) fn record_synthesis(&mut self, index: usize, speech: GeneratedSpeech, now_ms: u64) {
        self.progress.sources.push(speech.source);
        self.progress.timing.synthesized.get_or_insert(now_ms);
        self.progress.ready.insert(index, speech);
    }

    pub(super) fn begin_playing(&mut self, chunk: PlayingChunk, playbacks: &[RunningPlayback]) {
        self.progress.timing.playing.get_or_insert(chunk.started_ms);
        self.progress.playing_chunk = Some(chunk);
        self.progress.stops = playbacks
            .iter()
            .map(|playback| std::sync::Arc::clone(&playback.stop))
            .collect();
    }

    pub(super) fn heard_by(&self, now_ms: u64) -> String {
        let Some(playing) = &self.progress.playing_chunk else {
            return String::new();
        };
        let partly = words_within(&self.chunks[playing.index], playing.share_played(now_ms));
        let heard = self.chunks[..playing.index].iter().map(String::as_str);
        heard
            .chain([partly])
            .collect::<Vec<_>>()
            .join(" ")
            .trim()
            .to_owned()
    }

    pub(super) fn stop_all(&self) {
        self.progress.stops.iter().for_each(|stop| stop());
    }

    pub(super) fn override_failure(&mut self, message: Option<String>) {
        self.progress.failure = message.or(self.progress.failure.take());
    }
}
