use std::collections::BTreeSet;

use super::turns::split_by_speaker;

pub const HUMAN_SOURCE: &str = "human";
pub const SECONDS_AFTER_SPEECH: f64 = 10.0;
const SECONDS_BEFORE_SPEECH: f64 = 30.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub time: f64,
    pub speaker: String,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct CaptionMatcher {
    sightings: Vec<Sighting>,
}

impl CaptionMatcher {
    pub fn record(&mut self, sighting: Sighting) {
        let earlier = self.sightings.iter().rev();
        let latest = earlier
            .into_iter()
            .find(|seen| seen.speaker == sighting.speaker);
        let unchanged = latest.is_some_and(|seen| seen.text == sighting.text);
        self.sightings.extend((!unchanged).then_some(sighting));
    }

    #[must_use]
    pub fn speaker_of(&self, text: &str, speech_time: f64) -> Option<String> {
        let window = self.window(speech_time, speech_time);
        best_by_words(&window, &normalized_words(text))
    }

    #[must_use]
    pub fn turns_in(&self, text: &str, started_at: f64, ended_at: f64) -> Vec<String> {
        let window = self.window(started_at, ended_at);
        let speakers = speakers_in(&window).into_iter();
        let words = speakers.map(|speaker| caption_words(&window, speaker));
        split_by_speaker(text, &words.collect::<Vec<_>>())
    }

    fn window(&self, started_at: f64, ended_at: f64) -> Vec<&Sighting> {
        let range = (started_at - SECONDS_BEFORE_SPEECH)..=(ended_at + SECONDS_AFTER_SPEECH);
        let sightings = self.sightings.iter();
        sightings
            .filter(|sighting| range.contains(&sighting.time))
            .collect()
    }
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
    let matched = |speaker| words.intersection(&caption_words(window, speaker)).count();
    let speakers = speakers_in(window).into_iter();
    speakers
        .map(|speaker| (speaker, matched(speaker)))
        .collect()
}

fn speakers_in<'window>(window: &[&'window Sighting]) -> BTreeSet<&'window str> {
    let names = window.iter().map(|sighting| sighting.speaker.as_str());
    names.collect()
}

fn caption_words(window: &[&Sighting], speaker: &str) -> BTreeSet<String> {
    let captions = window.iter().filter(|sighting| sighting.speaker == speaker);
    captions
        .flat_map(|sighting| normalized_words(&sighting.text))
        .collect()
}
