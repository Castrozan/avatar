use avatar_transcript::echo::EchoFilter;
use avatar_transcript::json::{Json, JsonObject};
use avatar_transcript::transcript::Utterance;

use crate::listener::daemon::segments::QueuedSegment;
use crate::listener::daemon::timing::Timing;

const SENTENCE_ENDINGS: &[char] = &['.', '!', '?', '…'];
const DANGLING_WORDS: &[&str] = &[
    "and", "but", "or", "so", "then", "when", "while", "because", "that", "which", "if", "of",
    "to", "the", "a", "an", "i", "i'm", "i'll", "you", "he", "she", "it", "we", "they", "my",
    "your", "with", "for", "in", "on", "at", "like", "uh", "um", "uhm", "er", "hmm", "e", "que",
    "mas", "ou", "então", "eu", "ele", "ela", "tipo", "é", "né", "de", "para", "com", "se",
];

fn reads_finished(text: &str) -> bool {
    let trimmed = text.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '"' | '\'' | ')'));
    if !trimmed.ends_with(SENTENCE_ENDINGS) {
        return false;
    }
    let last_word = trimmed
        .rsplit(char::is_whitespace)
        .next()
        .unwrap_or_default()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '\'')
        .to_lowercase();
    !DANGLING_WORDS.contains(&last_word.as_str())
}

pub(super) fn details_of(
    segment: &QueuedSegment,
    text: &str,
    transcription_started: f64,
) -> JsonObject {
    let mut details = JsonObject::default();
    let finished = segment.turn_finished && reads_finished(text);
    details.set("turn_finished", Json::Bool(finished));
    details.set("speech_ended", Json::Float(segment.heard.speech_ended));
    details.set("segment_closed", Json::Float(segment.heard.segment_closed));
    details.set("transcription_started", Json::Float(transcription_started));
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
