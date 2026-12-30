use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use avatar_routing::addressing::request::{HOLDER, NOBODY};
use avatar_routing::names::spoken_names::called_name;
use serde_json::{Value, json};

use crate::past::Past;
use crate::room::Asked;

const CUT_LENGTHS: [usize; 2] = [usize::MAX, 300];

pub fn part(verdict: &str, text: &str) -> Value {
    json!({"verdict": verdict, "text": text})
}

pub struct Question {
    pub wording: String,
    pub everything: String,
    pub shown: BTreeSet<&'static str>,
}

pub fn described(past: &Past, asked: &Asked) -> Question {
    let hidden = Hidden::of(past);
    let messages = asked.input.as_array().map_or(&[][..], Vec::as_slice);
    let (spoken, told): (Vec<&Value>, Vec<&Value>) =
        messages.iter().partition(|message| message["role"] == "user");
    let earlier = spoken.split_last().map_or(&[][..], |(_, earlier)| earlier);
    let (opening, observed) = told.split_first().map_or((None, &[][..]), |(first, rest)| {
        (Some(content(first)), rest)
    });
    let choices = asked.choices().join("|");
    let wording = hidden.names(&format!(
        "{} {} {}",
        opening.unwrap_or_default(),
        asked.questions,
        choices
    ));
    let observations: Vec<String> = observed
        .iter()
        .map(|message| without_digits(&hidden.speech(content(message))))
        .collect();
    let lines: Vec<String> = earlier
        .iter()
        .map(|message| hidden.speech(content(message)))
        .collect();
    let everything = [wording.as_str(), &lines.join(" ; "), &observations.join(" ")].join(" ; ");
    let mut shown = kinds(&lines, past);
    if !observations.is_empty() {
        shown.insert("observations");
    }
    Question {
        wording: fingerprint(&wording),
        everything,
        shown,
    }
}

fn content(message: &Value) -> &str {
    message["content"].as_str().unwrap_or_default()
}

fn kinds(lines: &[String], past: &Past) -> BTreeSet<&'static str> {
    let agents = names(past);
    lines
        .iter()
        .map(|line| {
            let label = line.split('[').next().unwrap_or_default();
            if line.contains("[dictation") {
                "dictations"
            } else if label.contains(&format!("to {NOBODY}")) {
                "earlier-lines-to-nobody"
            } else if agents.iter().any(|name| label.contains(&format!("to {name}"))) {
                "earlier-lines-to-agents"
            } else {
                "earlier-lines-unaddressed"
            }
        })
        .collect()
}

fn names(past: &Past) -> Vec<String> {
    past.present
        .iter()
        .flat_map(|servant| [Some(servant.clone()), called_name(servant)])
        .flatten()
        .collect()
}

fn fingerprint(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:08x}", hasher.finish() >> 32)
}

fn without_digits(text: &str) -> String {
    text.replace(|character: char| character.is_ascii_digit(), "#")
}

struct Hidden {
    speech: Vec<(String, String)>,
    names: Vec<String>,
}

impl Hidden {
    fn of(past: &Past) -> Self {
        let lines = past.lines.iter().rev().enumerate();
        let spoken = lines.map(|(back, line)| (line.text.as_str(), format!("[line -{back}]")));
        let dictations = past.dictations.iter().rev().enumerate();
        let dictated = dictations
            .map(|(back, dictation)| (dictation.text.as_str(), format!("[dictation -{back}]")));
        let calls = past.heard.iter().rev().enumerate();
        let called = calls.map(|(back, call)| (call.text.as_str(), format!("[line -{back}]")));
        let mut speech: Vec<(String, String)> = spoken
            .chain(dictated)
            .chain(called)
            .flat_map(|(text, mark)| {
                CUT_LENGTHS.map(|length| (text.chars().take(length).collect(), mark.clone()))
            })
            .filter(|(text, _): &(String, String)| !text.trim().is_empty())
            .collect();
        speech.sort_by_key(|(text, _)| std::cmp::Reverse(text.len()));
        let mut names = names(past);
        names.sort_by_key(|name| std::cmp::Reverse(name.len()));
        Self { speech, names }
    }

    fn speech(&self, message: &str) -> String {
        let found = self
            .speech
            .iter()
            .find(|(text, _)| message.ends_with(text.as_str()));
        match found {
            Some((text, mark)) => format!("{}{mark}", &message[..message.len() - text.len()]),
            None => message.to_owned(),
        }
    }

    fn names(&self, wording: &str) -> String {
        self.names
            .iter()
            .fold(wording.to_owned(), |text, name| {
                text.replace(name.as_str(), HOLDER)
            })
    }
}
