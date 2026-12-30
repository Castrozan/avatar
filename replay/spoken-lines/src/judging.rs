use std::io::{self, Write};
use std::process::{Command, Stdio};

use avatar_routing::addressing::request::{HOLDER, NOBODY};
use avatar_routing::names::vocabulary::Vocabulary;
use avatar_wake::addressing::{AddressingState, Heard, MODEL, VoiceAddressing};
use serde_json::{Map, Value, json};

use crate::past::{Past, PastLine};
use crate::question::{described, part};
use crate::room::{Asked, Reply, Room};
use crate::settings::Settings;

const CONFIDENCE_STEPS: u32 = 100;
const LIKELY_STEPS: [u32; 3] = [99, 60, 0];

pub struct Judging<'a> {
    past: &'a Past,
    room: Room<'a>,
    vocabulary: Option<Vocabulary>,
}

impl<'a> Judging<'a> {
    pub fn new(past: &'a Past, settings: Settings, vocabulary: Option<Vocabulary>) -> Self {
        Self {
            past,
            room: Room::new(past, settings),
            vocabulary,
        }
    }

    pub fn into_vocabulary(self) -> Option<Vocabulary> {
        self.vocabulary
    }

    pub fn answer(&mut self, model: Option<&str>) -> io::Result<Value> {
        let Some((line, earlier)) = self.past.lines.split_last() else {
            return Err(io::Error::other("a past input holds no line"));
        };
        let mut state = AddressingState::default();
        for before in earlier {
            let choice = before.answer.as_ref().map_or(HOLDER, |answer| &answer.choice);
            state = self.heard(before, state, Reply::certain(choice)).1;
        }
        let heard = self.heard(line, state.clone(), Reply::certain(HOLDER)).0;
        let Some(asked) = self.room.take_asked() else {
            return Ok(json!({"line": part(&outcome(&heard), "")}));
        };
        if let Some(url) = model {
            let reply = answered_by(url, &asked)?;
            let heard = self.heard(line, state, reply).0;
            return Ok(json!({"line": part(&outcome(&heard), "")}));
        }
        Ok(Value::Object(self.asked_parts(line, &state, &asked)))
    }

    fn asked_parts(
        &mut self,
        line: &PastLine,
        state: &AddressingState,
        asked: &Asked,
    ) -> Map<String, Value> {
        let dropped = self.lowest_confidence(line, state, NOBODY, |heard| *heard == Heard::Nobody);
        let question = described(self.past, asked);
        let verdict = format!("asked,dropped-from-{dropped},wording-{}", question.wording);
        let mut parts = Map::new();
        parts.insert("line".to_owned(), part(&verdict, &question.everything));
        for shown in question.shown {
            parts.insert(shown.to_owned(), part("shown", ""));
        }
        let other = asked
            .choices()
            .into_iter()
            .find(|choice| ![HOLDER, NOBODY].contains(choice));
        if let Some(name) = other {
            let handed = self.lowest_confidence(line, state, name, |heard| {
                matches!(heard, Heard::Turned(_))
            });
            parts.insert(
                "hand-over".to_owned(),
                part(&format!("handed-from-{handed}"), ""),
            );
        }
        parts
    }

    fn lowest_confidence(
        &mut self,
        line: &PastLine,
        state: &AddressingState,
        choice: &str,
        reached: impl Fn(&Heard) -> bool,
    ) -> String {
        lowest_confidence(choice, |reply| {
            reached(&self.heard(line, state.clone(), reply).0)
        })
    }

    fn heard(
        &mut self,
        line: &PastLine,
        state: AddressingState,
        reply: Reply,
    ) -> (Heard, AddressingState) {
        self.room.prepare(line.ended, &line.holder, reply);
        let state = AddressingState {
            vocabulary: self.vocabulary.take(),
            ..state
        };
        let mut addressing = VoiceAddressing::resume(&self.room, &self.room, state);
        let heard = addressing.conversation_match(&line.entry());
        let mut state = addressing.into_state();
        self.vocabulary = state.vocabulary.take();
        (heard, state)
    }
}

pub fn lowest_confidence(choice: &str, mut reached: impl FnMut(Reply) -> bool) -> String {
    let (mut low, mut high) = (0, CONFIDENCE_STEPS + 1);
    let mut likely = LIKELY_STEPS
        .into_iter()
        .flat_map(|step| [Some(step), step.checked_sub(1)])
        .flatten();
    while low < high {
        let middle = likely
            .find(|step| (low..high).contains(step))
            .unwrap_or_else(|| u32::midpoint(low, high));
        let reply = Reply {
            choice: choice.to_owned(),
            confidence: f64::from(middle) / f64::from(CONFIDENCE_STEPS),
        };
        if reached(reply) {
            high = middle;
        } else {
            low = middle + 1;
        }
    }
    if low > CONFIDENCE_STEPS {
        return "never".to_owned();
    }
    format!("{:.2}", f64::from(low) / f64::from(CONFIDENCE_STEPS))
}

fn outcome(heard: &Heard) -> String {
    match heard {
        Heard::Kept => "delivered".to_owned(),
        Heard::Nobody => "dropped".to_owned(),
        Heard::Turned(found) => {
            format!("handed-to-{}", found.session.servant.replace(' ', "-"))
        }
    }
}

fn answered_by(url: &str, asked: &Asked) -> io::Result<Reply> {
    let body = json!({"model": MODEL, "input": asked.input, "questions": asked.questions});
    let mut request = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--max-time", "60"])
        .args(["--header", "Content-Type: application/json"])
        .args(["--data-binary", "@-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    if let Some(mut sending) = request.stdin.take() {
        sending.write_all(body.to_string().as_bytes())?;
    }
    let output = request.wait_with_output()?;
    let reply: Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| io::Error::other("the decision model gave no readable answer"))?;
    let answer = &reply["answers"][0];
    match (answer["choice"].as_str(), answer["confidence"].as_f64()) {
        (Some(choice), Some(confidence)) => Ok(Reply {
            choice: choice.to_owned(),
            confidence,
        }),
        _ => Err(io::Error::other("the decision model made no choice")),
    }
}
