use std::collections::BTreeSet;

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
        let window = self.window(speech_time);
        let words = normalized_words(text);
        let by_words = best_by_words(&window, &words);
        by_words.or_else(|| latest_before(&window, speech_time))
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
