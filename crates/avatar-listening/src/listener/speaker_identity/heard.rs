use super::voice_labels::VoiceLabels;
use crate::pcm::SAMPLE_RATE;

const BYTES_PER_SAMPLE: usize = 2;
const MINIMUM_LABELLED_SAMPLES: usize = SAMPLE_RATE * 3 / 2;
const MINIMUM_LABELLED_SEGMENT_BYTES: usize = MINIMUM_LABELLED_SAMPLES * BYTES_PER_SAMPLE;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Heard {
    pub speaker: Option<String>,
    pub label: Option<String>,
    pub embedding: Vec<f64>,
}

fn label_of(
    speaker: Option<&str>,
    labels: &mut VoiceLabels,
    segment: &[u8],
    embedding: &[f64],
) -> Option<String> {
    let reliable = segment.len() >= MINIMUM_LABELLED_SEGMENT_BYTES;
    (speaker.is_none() && reliable)
        .then(|| labels.label(embedding))
        .flatten()
}

pub(super) fn heard_of(
    speaker: Option<String>,
    labels: &mut VoiceLabels,
    segment: &[u8],
    embedding: Vec<f64>,
) -> Heard {
    let label = label_of(speaker.as_deref(), labels, segment, &embedding);
    Heard {
        speaker,
        label,
        embedding,
    }
}
