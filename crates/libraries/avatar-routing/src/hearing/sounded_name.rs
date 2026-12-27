use crate::hearing::name_hearing::{Hearing, leading_hearing};
use crate::names::vocabulary::Vocabulary;
use crate::text::spoken_sound::SpokenSound;

const CLEAR_CALLS: &[&str] = &["hey", "hei", "hi", "ok", "okay", "oi", "ola", "ei"];
const CLOSE_SOUND: f64 = 0.6;
const LIGHTEST_NAME: f64 = 2.0;
const COMMONEST_WORDS: usize = 10_000;

#[must_use]
pub fn is_clear_call(folded_word: &str) -> bool {
    CLEAR_CALLS.contains(&folded_word)
}

#[must_use]
pub fn sounded_name(
    windows: &[Vec<String>],
    names: &[String],
    vocabulary: Option<&Vocabulary>,
) -> Option<(String, usize)> {
    let ranks = vocabulary?;
    let sounds: Vec<(&String, SpokenSound)> = names
        .iter()
        .map(|name| (name, SpokenSound::of(name)))
        .filter(|(_, sound)| sound.weight() >= LIGHTEST_NAME)
        .collect();
    let heard: Vec<Hearing> = windows
        .iter()
        .filter(|words| may_be_a_name(words, ranks))
        .flat_map(|words| hearings_of(words, &sounds))
        .collect();
    leading_hearing(&heard)
}

fn may_be_a_name(words: &[String], ranks: &Vocabulary) -> bool {
    let is_joined = words.len() > 1;
    words.iter().all(|word| {
        word.is_ascii()
            && (!is_joined || word.len() > 1)
            && ranks.get(word).is_none_or(|&rank| rank >= COMMONEST_WORDS)
    })
}

fn hearings_of(words: &[String], names: &[(&String, SpokenSound)]) -> Vec<Hearing> {
    let heard = SpokenSound::of(&words.concat());
    names
        .iter()
        .map(|(name, sound)| Hearing {
            similarity: heard.closeness(sound),
            name: (*name).clone(),
            size: words.len(),
        })
        .filter(|hearing| hearing.similarity >= CLOSE_SOUND)
        .collect()
}
