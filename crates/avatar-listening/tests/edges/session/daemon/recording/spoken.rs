use avatar_listening::listener::capture::HeardMoments;
use avatar_listening::listener::daemon::QueuedSegment;
use avatar_listening::listener::speaker_identity::Heard;
use avatar_transcript::archive::utterance::{Voice, VoiceKind};
use proptest::prelude::*;

pub(super) const SOURCES: [&str; 3] = ["human", "meeting", "remote"];

type Parts = (usize, usize, Heard, usize, f64);

#[derive(Clone, Debug)]
pub(super) struct Spoken {
    pub(super) repeats: usize,
    pub(super) source: usize,
    pub(super) heard: Heard,
    pub(super) audio_bytes: usize,
    closing_silence: f64,
}

impl Spoken {
    pub(super) fn of((repeats, source, heard, frames, closing_silence): Parts) -> Self {
        let audio_bytes = frames * 2;
        Self {
            repeats,
            source,
            heard,
            audio_bytes,
            closing_silence,
        }
    }

    pub(super) fn in_source(source: usize) -> Self {
        Self::of((1, source, Heard::default(), 32_000, 0.5))
    }

    pub(super) fn text(&self, index: usize) -> String {
        let letter = char::from(b'a' + u8::try_from(index).unwrap_or(0));
        letter.to_string().repeat(self.repeats)
    }

    fn moments(&self, index: usize) -> HeardMoments {
        let speech_ended = 1_700_000_000.0 + f64::from(u32::try_from(index).unwrap_or(0)) * 60.0;
        HeardMoments {
            speech_ended,
            segment_closed: speech_ended + self.closing_silence,
        }
    }

    pub(super) fn segment(&self, index: usize) -> QueuedSegment {
        QueuedSegment {
            source: SOURCES[self.source].to_owned(),
            audio: vec![0; self.audio_bytes],
            turn_finished: true,
            heard: self.moments(index),
        }
    }

    pub(super) fn voice(&self) -> Option<Voice> {
        let named = |label: &Option<String>, kind| label.clone().map(|label| Voice { label, kind });
        named(&self.heard.speaker, VoiceKind::Enrolled)
            .or_else(|| named(&self.heard.label, VoiceKind::Cluster))
    }
}

fn heard_of((speaker, label): (Option<String>, Option<String>)) -> Heard {
    Heard {
        speaker,
        label,
        embedding: Vec::new(),
    }
}

pub(super) fn spoken() -> impl Strategy<Value = Spoken> {
    let speaker = prop::option::of("[A-Z][a-z]{2,6}");
    let label = prop::option::of("Speaker [1-9]");
    (
        0usize..4,
        0usize..SOURCES.len(),
        (speaker, label).prop_map(heard_of),
        1usize..200_000,
        0.1f64..2.0,
    )
        .prop_map(Spoken::of)
}
