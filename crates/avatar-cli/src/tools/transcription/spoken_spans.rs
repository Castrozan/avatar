use avatar_listening::listener::capture::FRAME_BYTES;
use avatar_listening::speech_segmenter::{FRAME_SECONDS, SpeechSegmenter};

pub(super) struct SpokenSpan {
    pub(super) started_at: f64,
    pub(super) ended_at: f64,
    pub(super) pcm: Vec<u8>,
}

fn span_of(segmenter: &SpeechSegmenter, pcm: Vec<u8>, closed_at: f64) -> SpokenSpan {
    let frames = u32::try_from(pcm.len().div_ceil(FRAME_BYTES)).unwrap_or(u32::MAX);
    SpokenSpan {
        started_at: f64::from(frames).mul_add(-FRAME_SECONDS, closed_at),
        ended_at: closed_at - segmenter.closing_silence_seconds(),
        pcm,
    }
}

pub(super) fn spoken_spans(pcm: &[u8], started_at: f64) -> Vec<SpokenSpan> {
    let (mut segmenter, mut spans) = (SpeechSegmenter::default(), Vec::new());
    let mut now = started_at;
    for frame in pcm.chunks(FRAME_BYTES) {
        now += FRAME_SECONDS;
        let closed = segmenter.feed(frame.to_vec());
        spans.extend(closed.map(|segment| span_of(&segmenter, segment, now)));
    }
    let last = segmenter.flush();
    spans.extend(last.map(|segment| span_of(&segmenter, segment, now)));
    spans
}
