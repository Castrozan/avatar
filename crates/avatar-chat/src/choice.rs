use std::cmp::Reverse;
use std::collections::HashMap;

use serde::Serialize;

use crate::message::ChatMessage;

const PAID: i32 = 8;
const NAMED: i32 = 6;
const QUESTION: i32 = 3;
const FIRST_MESSAGE: i32 = 2;
const MODERATOR: i32 = 1;
const ECHOED: i32 = 1;
const LINKED: i32 = -2;
const TOO_SHORT: i32 = -3;
const ONE_WORD: i32 = -2;
const ONLY_SYMBOLS: i32 = -6;
const COMMAND: i32 = -8;
const SHORT_LETTERS: usize = 6;
const LONGEST_MESSAGE: usize = 400;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Batch {
    pub place: String,
    pub heard: usize,
    pub messages: Vec<ChatMessage>,
}

fn is_link(word: &str) -> bool {
    word.contains("://") || (word.contains('.') && word.contains('/'))
}

fn is_emote(word: &str) -> bool {
    word.starts_with("[emote:") || (word.starts_with(':') && word.ends_with(':'))
}

fn spoken_words(text: &str) -> String {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !is_link(word) && !is_emote(word))
        .collect();
    words.join(" ")
}

fn letters(text: &str) -> usize {
    text.chars().filter(|it| it.is_alphanumeric()).count()
}

fn names(text: &str, called: &[String]) -> bool {
    let lower = text.to_lowercase();
    let mut words = lower.split(|it: char| !it.is_alphanumeric());
    words.any(|word| called.iter().any(|name| name.eq_ignore_ascii_case(word)))
}

fn worth(message: &ChatMessage, echoes: usize, called: &[String]) -> i32 {
    let text = spoken_words(&message.text);
    let marks = [
        (message.paid.is_some(), PAID),
        (names(&text, called), NAMED),
        (text.contains('?'), QUESTION),
        (message.first, FIRST_MESSAGE),
        (message.moderator, MODERATOR),
        (echoes > 1, ECHOED),
        (message.text.split_whitespace().any(is_link), LINKED),
        (letters(&text) < SHORT_LETTERS, TOO_SHORT),
        (!text.contains(' '), ONE_WORD),
        (letters(&text) == 0, ONLY_SYMBOLS),
        (text.starts_with('!'), COMMAND),
    ];
    marks.iter().filter(|(held, _)| *held).map(|(_, worth)| worth).sum()
}

fn shortened(mut message: ChatMessage) -> ChatMessage {
    if let Some((end, _)) = message.text.char_indices().nth(LONGEST_MESSAGE) {
        message.text.truncate(end);
    }
    message
}

#[must_use]
pub fn choose(place: &str, heard: Vec<ChatMessage>, called: &[String], most: usize) -> Batch {
    let count = heard.len();
    let mut echoes: HashMap<String, usize> = HashMap::new();
    for message in &heard {
        *echoes.entry(message.text.to_lowercase()).or_default() += 1;
    }
    let mut ranked: Vec<(i32, usize, ChatMessage)> = Vec::new();
    for (order, message) in heard.into_iter().enumerate() {
        let key = message.text.to_lowercase();
        if let Some(said) = echoes.remove(&key) {
            ranked.push((worth(&message, said, called), order, message));
        }
    }
    ranked.retain(|(worth, _, _)| *worth >= 0);
    ranked.sort_by_key(|(worth, order, _)| (Reverse(*worth), Reverse(*order)));
    ranked.truncate(most);
    ranked.sort_by_key(|(_, order, _)| *order);
    Batch {
        place: place.to_owned(),
        heard: count,
        messages: ranked.into_iter().map(|(_, _, it)| shortened(it)).collect(),
    }
}
