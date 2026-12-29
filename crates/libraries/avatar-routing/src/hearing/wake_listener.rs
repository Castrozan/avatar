use crate::hearing::name_hearing::heard_name;
use crate::hearing::sounded_name::{is_clear_call, sounded_name};
use crate::hearing::spoken_name_index::sessions_by_spoken_name;
use crate::hearing::wake_phrase::WakeMatch;
use crate::hearing::wake_windows::{
    folded_texts, greeting_lead, is_calling_greeting, leading_greetings, leading_lead,
    leading_windows, push_distinct,
    trailing_windows,
};
use crate::names::session::Session;
use crate::names::vocabulary::Vocabulary;
use crate::text::folding::{WordMatch, word_matches};

const MESSAGE_EDGE: &[char] = &[' ', ',', '.', ';', ':', '!', '?', '-'];

const CLOSING_NAME_WORDS: [usize; 3] = [1, 2, 3];
const SENTENCE_ENDINGS: [char; 3] = ['.', '!', '?'];
const CALL_PUNCTUATION: &[char] = &[',', '.', '!', '?', ';', ':'];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallPosition {
    Greeted,
    Opening,
    Closing,
    LaterSentence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    pub session: Session,
    pub position: CallPosition,
}

pub struct WakeListener<'a> {
    candidates: Vec<(String, Session)>,
    vocabulary: Option<&'a Vocabulary>,
}

impl<'a> WakeListener<'a> {
    #[must_use]
    pub fn new(sessions: &[Session], vocabulary: Option<&'a Vocabulary>) -> Self {
        Self {
            candidates: sessions_by_spoken_name(sessions),
            vocabulary,
        }
    }

    #[must_use]
    pub fn sessions_heard_anywhere(&self, text: &str) -> Vec<Session> {
        let texts = folded_texts(&word_matches(text));
        let called = self.addressed(text).map(|wake| wake.session);
        (0..texts.len())
            .filter_map(|start| self.hear_from(&texts, start))
            .map(|(session, _)| session)
            .chain(called)
            .fold(Vec::new(), push_distinct)
    }

    #[must_use]
    pub fn vocative(&self, text: &str) -> Option<WakeMatch> {
        let texts = folded_texts(&word_matches(text));
        let windows = vocative_windows(&texts)?;
        let (session, _) = self.hear(&windows)?;
        Some(wake_match(session, text))
    }

    #[must_use]
    pub fn addressed(&self, text: &str) -> Option<WakeMatch> {
        let words = word_matches(text);
        let texts = folded_texts(&words);
        let greetings = greeting_lead(&texts)?;
        let windows = leading_windows(&texts, greetings);
        let by_sound = || self.hear_by_sound(&texts[0], &windows);
        let (session, size) = self.hear(&windows).or_else(by_sound)?;
        let last_heard = words.get(greetings + size - 1)?;
        Some(wake_match(session, &text[last_heard.end..]))
    }

    #[must_use]
    pub fn called(&self, text: &str) -> Option<Call> {
        let words = word_matches(text);
        let texts = folded_texts(&words);
        let lead = leading_lead(&texts);
        let opening = || {
            self.opening_call(text, &words, &texts, lead)
                .map(|(session, greeted)| Call {
                    session,
                    position: if greeted {
                        CallPosition::Greeted
                    } else {
                        CallPosition::Opening
                    },
                })
        };
        let closing = || {
            self.closing_call(text, &words, &texts, lead)
                .map(|session| Call {
                    session,
                    position: CallPosition::Closing,
                })
        };
        opening()
            .or_else(closing)
            .or_else(|| self.later_sentence_call(text))
    }

    fn later_sentence_call(&self, text: &str) -> Option<Call> {
        text.match_indices(SENTENCE_ENDINGS)
            .map(|(end, mark)| text[end + mark.len()..].trim_start())
            .filter(|rest| !rest.is_empty())
            .find_map(|rest| {
                let words = word_matches(rest);
                let texts = folded_texts(&words);
                let lead = leading_lead(&texts);
                let (session, greeted) = self.opening_call(rest, &words, &texts, lead)?;
                greeted.then_some(Call {
                    session,
                    position: CallPosition::LaterSentence,
                })
            })
    }

    fn opening_call(
        &self,
        text: &str,
        words: &[WordMatch],
        texts: &[String],
        lead: usize,
    ) -> Option<(Session, bool)> {
        if lead >= texts.len() {
            return None;
        }
        let windows = leading_windows(texts, lead);
        let by_sound = || self.hear_by_sound(texts.first()?, &windows);
        let (session, size) = self.hear(&windows).or_else(by_sound)?;
        let greeted = texts[..lead].iter().any(|word| is_calling_greeting(word));
        let last = &words[lead + size - 1];
        let set_apart = words
            .get(lead + size)
            .is_none_or(|next| set_apart_by(text, last, next, CALL_PUNCTUATION));
        (greeted || set_apart).then_some((session, greeted))
    }

    fn closing_call(
        &self,
        text: &str,
        words: &[WordMatch],
        texts: &[String],
        lead: usize,
    ) -> Option<Session> {
        CLOSING_NAME_WORDS
            .iter()
            .filter(|&&size| lead + size < texts.len())
            .find_map(|&size| {
                let start = texts.len() - size;
                let before = words.get(start - 1)?;
                let called = set_apart_by(text, before, words.get(start)?, &[','])
                    || is_calling_greeting(&texts[start - 1]);
                called
                    .then(|| self.hear(&[texts[start..].to_vec()]))
                    .flatten()
                    .map(|(session, _)| session)
            })
    }

    #[must_use]
    pub fn named_in_turn(&self, text: &str) -> Option<WakeMatch> {
        self.addressed(text).or_else(|| self.vocative(text))
    }

    fn hear_from(&self, texts: &[String], start: usize) -> Option<(Session, usize)> {
        let windows = leading_windows(texts, start);
        let after_a_call = || self.hear_by_sound(texts.get(start.checked_sub(1)?)?, &windows);
        self.hear(&windows).or_else(after_a_call)
    }

    fn hear(&self, windows: &[Vec<String>]) -> Option<(Session, usize)> {
        let (heard, size) = heard_name(windows, &self.names(), self.vocabulary)?;
        Some((self.session_named(&heard)?, size))
    }

    fn hear_by_sound(&self, call: &str, windows: &[Vec<String>]) -> Option<(Session, usize)> {
        let sounded = || sounded_name(windows, &self.names(), self.vocabulary);
        let (heard, size) = is_clear_call(call).then(sounded).flatten()?;
        Some((self.session_named(&heard)?, size))
    }

    fn names(&self) -> Vec<String> {
        self.candidates
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn session_named(&self, name: &str) -> Option<Session> {
        self.candidates
            .iter()
            .find(|(candidate, _)| candidate.as_str() == name)
            .map(|(_, session)| session.clone())
    }
}

fn vocative_windows(texts: &[String]) -> Option<Vec<Vec<String>>> {
    let greetings = leading_greetings(texts);
    if greetings == texts.len() {
        return None;
    }
    let mut windows = leading_windows(texts, greetings);
    windows.extend(trailing_windows(texts, greetings));
    Some(windows)
}

fn set_apart_by(text: &str, before: &WordMatch, after: &WordMatch, marks: &[char]) -> bool {
    let after_start = after.end - after.text.len();
    text.get(before.end..after_start)
        .is_some_and(|gap| gap.contains(marks))
}

fn wake_match(session: Session, raw_message: &str) -> WakeMatch {
    WakeMatch {
        session,
        message: raw_message.trim_matches(MESSAGE_EDGE).to_owned(),
    }
}
