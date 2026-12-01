use super::SpeakerSource;
use serde_json::Value;
use std::collections::BTreeSet;

pub const DICTATION_SOURCE: &str = "human";
const SECONDS_BEFORE_SPEECH: f64 = 30.0;
const SECONDS_AFTER_SPEECH: f64 = 10.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub time: f64,
    pub speaker: String,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Attribution {
    sightings: Vec<Sighting>,
}

impl Attribution {
    pub fn record(&mut self, sighting: Sighting) {
        let earlier = self.sightings.iter().rev();
        let latest = earlier
            .into_iter()
            .find(|seen| seen.speaker == sighting.speaker);
        let unchanged = latest.is_some_and(|seen| seen.text == sighting.text);
        self.sightings.extend((!unchanged).then_some(sighting));
    }

    #[must_use]
    pub fn attribute(&self, segment: &Value) -> Option<(String, SpeakerSource)> {
        let heard = segment.get("speaker").and_then(Value::as_str);
        let by_voice = heard.map(|speaker| (speaker.to_owned(), SpeakerSource::Voice));
        let dictated = segment.get("source").and_then(Value::as_str) == Some(DICTATION_SOURCE);
        let by_captions = || self.attribute_from_captions(segment);
        by_voice.or_else(|| (!dictated).then(by_captions).flatten())
    }

    fn attribute_from_captions(&self, segment: &Value) -> Option<(String, SpeakerSource)> {
        let speech_time = speech_time(segment)?;
        let window = self.window(speech_time);
        let words = normalized_words(segment.get("text").and_then(Value::as_str).unwrap_or(""));
        let by_words = best_by_words(&window, &words);
        let speaker = by_words.or_else(|| latest_before(&window, speech_time))?;
        Some((speaker, SpeakerSource::Captions))
    }

    fn window(&self, speech_time: f64) -> Vec<&Sighting> {
        let range = (speech_time - SECONDS_BEFORE_SPEECH)..=(speech_time + SECONDS_AFTER_SPEECH);
        let sightings = self.sightings.iter();
        sightings
            .filter(|sighting| range.contains(&sighting.time))
            .collect()
    }
}

#[must_use]
pub fn speech_time(segment: &Value) -> Option<f64> {
    segment
        .get("speech_ended")
        .and_then(Value::as_f64)
        .or_else(|| segment.get("time").and_then(Value::as_f64))
}

#[must_use]
pub fn normalized_words(text: &str) -> BTreeSet<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn best_by_words(window: &[&Sighting], words: &BTreeSet<String>) -> Option<String> {
    let mut scores = scores_by_speaker(window, words);
    scores.sort_by_key(|(_, matched)| std::cmp::Reverse(*matched));
    let (speaker, best) = *scores.first()?;
    let runner_up = scores.get(1).map_or(0, |(_, matched)| *matched);
    let wins = best > runner_up && best * 2 >= words.len();
    wins.then(|| speaker.to_owned())
}

fn scores_by_speaker<'window>(
    window: &[&'window Sighting],
    words: &BTreeSet<String>,
) -> Vec<(&'window str, usize)> {
    let names = window.iter().map(|sighting| sighting.speaker.as_str());
    let speakers: BTreeSet<&str> = names.collect();
    let scored = speakers.into_iter();
    scored
        .map(|speaker| (speaker, matched_words(window, speaker, words)))
        .collect()
}

fn matched_words(window: &[&Sighting], speaker: &str, words: &BTreeSet<String>) -> usize {
    let caption_words: BTreeSet<String> = window
        .iter()
        .filter(|sighting| sighting.speaker == speaker)
        .flat_map(|sighting| normalized_words(&sighting.text))
        .collect();
    words.intersection(&caption_words).count()
}

fn latest_before(window: &[&Sighting], speech_time: f64) -> Option<String> {
    window
        .iter()
        .filter(|sighting| sighting.time <= speech_time)
        .max_by(|left, right| left.time.total_cmp(&right.time))
        .map(|sighting| sighting.speaker.clone())
}
