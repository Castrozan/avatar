use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice, VoiceKind};

use crate::listener::daemon::segments::QueuedSegment;
use crate::listener::diagnostics::Diagnostics;
use crate::listener::speaker_identity::Heard;
use crate::numeric::count_as_f64;
use crate::pcm::SAMPLE_RATE;

const BYTES_PER_SAMPLE: usize = 2;

fn voice_named(label: Option<&String>, kind: VoiceKind) -> Option<Voice> {
    let label = label?.clone();
    Some(Voice { label, kind })
}

pub(super) fn voice_of(heard: &Heard) -> Option<Voice> {
    voice_named(heard.speaker.as_ref(), VoiceKind::Enrolled)
        .or_else(|| voice_named(heard.label.as_ref(), VoiceKind::Cluster))
}

fn audio_seconds(audio: &[u8]) -> f64 {
    count_as_f64(audio.len()) / count_as_f64(SAMPLE_RATE * BYTES_PER_SAMPLE)
}

pub(super) fn segment_opened(segment: &QueuedSegment) -> f64 {
    segment.heard.segment_closed - audio_seconds(&segment.audio)
}

fn utterance_of(segment: &QueuedSegment, text: &str, heard: &Heard) -> HeardUtterance {
    HeardUtterance {
        started_at: segment_opened(segment),
        ended_at: segment.heard.speech_ended,
        source: segment.source.clone(),
        text: text.to_owned(),
        voice: voice_of(heard),
    }
}

pub(super) fn keep_in_archive(
    keeper: &impl UtteranceKeeper,
    (segment, text, heard): (&QueuedSegment, &str, &Heard),
    notes: &mut dyn Diagnostics,
) {
    if let Err(error) = keeper.keep(&utterance_of(segment, text, heard)) {
        let line = format!(
            "Could not keep a {} utterance in the archive: {error}",
            segment.source
        );
        notes.note(&line);
    }
}
