use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::addressing::request::{NOBODY, QUESTION};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConfidenceFloors {
    pub wake: f64,
    pub greeted_call: f64,
    pub conversation: f64,
    pub doubts_unrecognized_voice_after: Option<f64>,
}

pub const CLOUD_FLOORS: ConfidenceFloors = ConfidenceFloors {
    wake: 0.8,
    greeted_call: 0.6,
    conversation: 0.6,
    doubts_unrecognized_voice_after: None,
};

pub const LOCAL_FLOORS: ConfidenceFloors = ConfidenceFloors {
    wake: 0.99,
    greeted_call: 0.6,
    conversation: 0.99,
    doubts_unrecognized_voice_after: Some(300.0),
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Route {
    Candidate,
    Keep,
    Nobody,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Verdict {
    pub route: Route,
    pub choice: Option<String>,
    pub confidence: Option<f64>,
}

#[must_use]
pub fn verdict(answers: &Value, candidates: &[String], confidence_floor: f64) -> Verdict {
    let answer = addressee_answer(answers);
    let choice = answer.and_then(chosen_value);
    let confidence = answer.and_then(confidence_of);
    let is_sure = confidence.is_some_and(|value| value >= confidence_floor);
    let route = route_of(choice.as_deref(), is_sure, candidates);
    Verdict {
        route,
        choice,
        confidence,
    }
}

fn addressee_answer(answers: &Value) -> Option<&Value> {
    answers
        .as_array()?
        .iter()
        .find(|answer| answer.get("name") == Some(&json!(QUESTION)))
}

fn chosen_value(answer: &Value) -> Option<String> {
    let is_choice = answer.get("type") == Some(&json!("choice"));
    is_choice
        .then(|| answer.get("choice")?.as_str().map(str::to_owned))
        .flatten()
}

fn confidence_of(answer: &Value) -> Option<f64> {
    answer
        .get("confidence")?
        .as_f64()
        .filter(|confidence| (0.0..=1.0).contains(confidence))
}

fn route_of(choice: Option<&str>, is_sure: bool, candidates: &[String]) -> Route {
    match choice {
        Some(NOBODY) => Route::Nobody,
        Some(name) if is_sure && candidates.iter().any(|candidate| candidate == name) => {
            Route::Candidate
        }
        _ => Route::Keep,
    }
}
