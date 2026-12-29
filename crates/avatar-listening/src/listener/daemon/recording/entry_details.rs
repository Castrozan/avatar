use std::path::Path;

use avatar_transcript::echo::EchoFilter;
use avatar_transcript::json::{Json, JsonObject};
use avatar_transcript::transcript::Utterance;

use super::archiving::segment_opened;
use super::error::RecordError;
use crate::listener::daemon::segments::QueuedSegment;
use crate::listener::daemon::timing::Timing;
use crate::listener::speaker_identity::append_embedding;

pub(super) fn details_of(
    segment: &QueuedSegment,
    transcription_started: f64,
    is_stranger: bool,
) -> JsonObject {
    let mut details = JsonObject::default();
    details.set("turn_finished", Json::Bool(segment.turn_finished));
    details.set("speech_ended", Json::Float(segment.heard.speech_ended));
    details.set("segment_opened", Json::Float(segment_opened(segment)));
    details.set("segment_closed", Json::Float(segment.heard.segment_closed));
    details.set("transcription_started", Json::Float(transcription_started));
    if is_stranger {
        details.set("stranger", Json::Bool(true));
    }
    details
}

pub(super) fn non_empty(text: String) -> Option<String> {
    (!text.is_empty()).then_some(text)
}

pub(super) fn without_echo(
    echoes: &mut EchoFilter,
    timing: &mut impl Timing,
    source: &str,
    text: String,
) -> Option<String> {
    let repeated = echoes.is_echo(source, &text, timing.wall_seconds());
    (!repeated).then_some(text)
}

pub(super) fn utterance_of(
    segment: &QueuedSegment,
    text: String,
    speaker: Option<String>,
) -> Utterance {
    let source = segment.source.clone();
    Utterance {
        source,
        text,
        speaker,
    }
}

pub(super) fn sequence_of(entry: &Json) -> i64 {
    let Json::Object(object) = entry else {
        return 0;
    };
    match object.get("sequence") {
        Some(Json::Integer(sequence)) => *sequence,
        _ => 0,
    }
}

pub(super) fn keep_embedding(
    path: &Path,
    sequence: i64,
    embedding: &[f64],
) -> Result<(), RecordError> {
    let keep = || append_embedding(path, sequence, embedding);
    (!embedding.is_empty())
        .then(keep)
        .transpose()
        .map_err(RecordError::Embeddings)?;
    Ok(())
}
