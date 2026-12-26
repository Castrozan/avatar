use avatar_transcript::archive::utterance::HeardUtterance;

use super::super::attribution::HUMAN_SOURCE;
use super::Recorder;

pub(super) fn turns_of(recorder: &Recorder, heard: HeardUtterance) -> Vec<HeardUtterance> {
    if heard.source == HUMAN_SOURCE {
        return vec![heard];
    }
    let (started_at, ended_at) = (heard.started_at, heard.ended_at);
    let texts = recorder.matcher.turns_in(&heard.text, started_at, ended_at);
    timed(&heard, texts)
}

fn length_of(text: &str) -> f64 {
    f64::from(u32::try_from(text.len()).unwrap_or(u32::MAX))
}

fn moments(heard: &HeardUtterance, texts: &[String]) -> Vec<(f64, f64)> {
    let length: f64 = texts.iter().map(|text| length_of(text)).sum();
    let pace = (heard.ended_at - heard.started_at) / length.max(1.0);
    let ends = texts.iter().scan(heard.started_at, |end, text| {
        *end += length_of(text) * pace;
        Some(*end)
    });
    let starts = std::iter::once(heard.started_at).chain(ends.clone());
    starts.zip(ends).collect()
}

fn timed(heard: &HeardUtterance, texts: Vec<String>) -> Vec<HeardUtterance> {
    let moments = moments(heard, &texts);
    let turn = |(text, (started_at, ended_at))| HeardUtterance {
        started_at,
        ended_at,
        text,
        ..heard.clone()
    };
    texts.into_iter().zip(moments).map(turn).collect()
}
