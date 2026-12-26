use avatar_transcript::archive::line::{Line, SpeakerSource};
use avatar_transcript::archive::utterance::HeardUtterance;

use super::super::attribution::HUMAN_SOURCE;
use super::Recorder;
use super::utterances::speaker_of;

type Name = (String, SpeakerSource);

fn overlap(live: &Line, heard: &HeardUtterance) -> f64 {
    live.ended_at.min(heard.ended_at) - live.started_at.max(heard.started_at)
}

fn spoken_with<'live>(live: &'live [Line], heard: &HeardUtterance) -> Option<&'live Line> {
    live.iter()
        .filter(|line| line.source == heard.source && overlap(line, heard) > 0.0)
        .max_by(|left, right| overlap(left, heard).total_cmp(&overlap(right, heard)))
}

fn name_on(line: &Line) -> Option<Name> {
    line.speaker.clone().zip(line.speaker_source)
}

pub(super) fn name_of(recorder: &Recorder, live: &[Line], heard: &HeardUtterance) -> Option<Name> {
    let live_name = spoken_with(live, heard).and_then(name_on);
    let enrolled = live_name
        .clone()
        .filter(|(_, source)| *source == SpeakerSource::Voice);
    let captioned = || speaker_of(recorder, heard).map(|name| (name, SpeakerSource::Captions));
    enrolled.or_else(captioned).or(live_name)
}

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

fn timed(heard: &HeardUtterance, texts: Vec<String>) -> Vec<HeardUtterance> {
    let length: f64 = texts.iter().map(|text| length_of(text)).sum();
    let pace = (heard.ended_at - heard.started_at) / length.max(1.0);
    let mut ended_at = heard.started_at;
    let turn = |text: String| {
        let started_at = ended_at;
        ended_at += length_of(&text) * pace;
        HeardUtterance {
            started_at,
            ended_at,
            text,
            ..heard.clone()
        }
    };
    texts.into_iter().map(turn).collect()
}
