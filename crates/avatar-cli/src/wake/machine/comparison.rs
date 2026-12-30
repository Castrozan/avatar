use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Instant;

use avatar_adapters::decisions::DecisionsApi;
use avatar_wake::addressing::{DecisionUnavailable, answers};
use serde_json::{Map, Value, json};

use crate::support::wake_log::{report_to_log, stamped};

type Answers = Result<Value, DecisionUnavailable>;

struct Timed {
    answers: Answers,
    latency_ms: u128,
}

fn timed(ask: impl FnOnce() -> Answers) -> Timed {
    let started = Instant::now();
    let answers = ask();
    Timed {
        answers,
        latency_ms: started.elapsed().as_millis(),
    }
}

impl Timed {
    fn described(&self) -> Value {
        match &self.answers {
            Ok(answers) => json!({
                "choice": answers.pointer("/0/choice"),
                "confidence": answers.pointer("/0/confidence"),
                "latency_ms": self.latency_ms,
            }),
            Err(unavailable) => json!({
                "fallback": unavailable.reason,
                "latency_ms": self.latency_ms,
            }),
        }
    }
}

pub(super) fn answered_beside(
    decisions: &DecisionsApi,
    compared: Option<&DecisionsApi>,
    room: Option<String>,
    input: &Value,
    questions: &Value,
) -> Answers {
    let Some(compared) = compared else {
        return answers(decisions, input, questions);
    };
    let (decided, awaiting) = channel();
    compare_in_background(
        compared.clone(),
        room,
        input.clone(),
        questions.clone(),
        awaiting,
    );
    let answered = timed(|| answers(decisions, input, questions));
    hand_over(&decided, &answered);
    answered.answers
}

fn hand_over(decided: &Sender<Value>, answered: &Timed) {
    let _ = decided.send(answered.described());
}

fn compare_in_background(
    compared: DecisionsApi,
    room: Option<String>,
    input: Value,
    questions: Value,
    awaiting: Receiver<Value>,
) {
    let _ = thread::Builder::new()
        .name("decisions-compare".to_owned())
        .spawn(move || {
            let local = timed(|| answers(&compared, &input, &questions));
            let Ok(cloud) = awaiting.recv() else {
                return;
            };
            let details = Map::from_iter([
                ("decision".to_owned(), json!("comparison")),
                ("utterance".to_owned(), json!(latest_utterance(&input))),
                ("cloud".to_owned(), cloud),
                ("local".to_owned(), local.described()),
            ]);
            report_to_log(&stamped(room.as_deref(), "comparison", details));
        });
}

fn latest_utterance(input: &Value) -> Option<&str> {
    input.as_array()?.last()?.get("content")?.as_str()
}
