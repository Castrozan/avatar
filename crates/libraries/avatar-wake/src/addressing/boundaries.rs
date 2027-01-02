use avatar_floor::addressee::Addressee;
use avatar_floor::quiet::Seat;
use avatar_routing::addressing::decision::ConfidenceFloors;
use avatar_routing::names::session::Session;
use serde_json::Value;

use super::context::{Dictation, Reply};
use super::decisions::DecisionUnavailable;
use super::utterance::Phase;

pub trait SessionSource {
    fn known_sessions(&self) -> Vec<Session>;
    fn refreshed_sessions(&self) -> Vec<Session>;
}

pub trait AddressingBoundaries {
    fn addressee(&self) -> Option<Addressee>;
    fn open_seat(&self) -> Option<Seat>;
    fn now(&self) -> f64;
    fn decide(
        &self,
        phase: Phase,
        input: &Value,
        questions: &Value,
    ) -> Result<Value, DecisionUnavailable>;
    fn dictations(&self, since: f64, until: f64) -> Vec<Dictation>;
    fn replies(&self, since: f64, until: f64) -> Vec<Reply>;
    fn confidence_floors(&self) -> ConfidenceFloors;
    fn report_text(&self, text: &str);
    fn report_record(&self, record: &Value);
}
