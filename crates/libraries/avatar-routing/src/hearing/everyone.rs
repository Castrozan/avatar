use crate::hearing::wake_windows::{folded_texts, leading_greetings};
use crate::text::folding::word_matches;

const GROUP_WORDS: [&str; 6] = [
    "guys",
    "everyone",
    "everybody",
    "pessoal",
    "galera",
    "gente",
];

fn is_group_word(word: Option<&String>) -> bool {
    word.is_some_and(|spoken| GROUP_WORDS.contains(&spoken.as_str()))
}

#[must_use]
pub fn addresses_everyone(text: &str) -> bool {
    let words = folded_texts(&word_matches(text));
    is_group_word(words.get(leading_greetings(&words))) || is_group_word(words.last())
}
