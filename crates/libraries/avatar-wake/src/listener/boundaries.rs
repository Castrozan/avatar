use crate::arbitration::pane_moves::AgentPane;
use avatar_floor::addressee::Addressee;
use avatar_floor::channel::{AddressedTo, Joined, Spoken};
use avatar_floor::quiet::{Entry, ListenerPurpose, Seat};
use avatar_routing::addressing::decision::ConfidenceFloors;
use avatar_routing::names::session::Session;
use avatar_transcript::archive::utterance::HeardUtterance;
use serde_json::Value;

use super::failure::Boundary;
use crate::addressing::{DecisionUnavailable, Dictation, HeldKeys, Phase};

#[derive(Clone, Debug)]
pub struct SpokenLine {
    pub pane: String,
    pub host: Option<String>,
    pub servant: String,
    pub text: String,
    pub sequence: Option<i64>,
    pub kind: SpokenKind,
}

#[derive(Clone, Debug)]
pub enum SpokenKind {
    Woken { purpose: Value },
    Told { spoken_until: Option<f64> },
}

pub trait WakeEffects {
    fn sessions(&self) -> Vec<Session>;
    fn discord_call_host(&self) -> Option<String>;
    fn open_seat(&self) -> Option<Seat>;
    fn discord_call_ended(&self) -> bool;
    fn transcribe(&self, segment: &[u8]) -> Boundary<String>;
    fn decide(
        &self,
        phase: Phase,
        input: &Value,
        questions: &Value,
    ) -> Result<Value, DecisionUnavailable>;
    fn dictations(&self, since: f64, until: f64) -> Vec<Dictation>;
    fn confidence_floors(&self) -> ConfidenceFloors;
    fn claim_wake(&self, session: &Session, heard_within: f64) -> bool;
    fn prompt_now(&self, pane: &str, text: &str, host: Option<&str>) -> Boundary<bool>;
    fn notify_at_idle(&self, pane: &str, text: &str, host: Option<&str>) -> Boundary<()>;
    fn hand_over(&self, line: SpokenLine);
    fn agent_panes(&self) -> Option<Vec<AgentPane>>;
    fn begin_opening(&self) -> Boundary<()>;
    fn end_opening(&self);
    fn close_conversation(&self);
    fn speaks_first(&self) -> bool;
    fn keep(&self, utterance: &HeardUtterance) -> Boundary<()>;
    fn held_keys(&self, from: f64, to: f64) -> HeldKeys;
    fn prepare_to_decide(&self, phase: Phase);
    fn report(&self, line: &str);
    fn alert(&self, line: &str);
    fn room_name(&self) -> Option<String>;
    fn timestamp(&self) -> String;
    fn now(&self) -> f64;
    fn wall_seconds(&self) -> f64;
    fn monotonic(&self) -> f64;
    fn sleep(&self, seconds: f64);
    fn pause(&self, seconds: f64);
}

pub trait ConversationSeat {
    fn conversation_listening(&self) -> bool;
    fn open_conversation(&self, woken: &Addressee) -> Boundary<bool>;
    fn transcript_entries(&self) -> Boundary<Vec<Entry>>;
    fn speech_in_progress(&self) -> bool;
    fn listening_purpose(&self) -> Boundary<Option<ListenerPurpose>>;
    fn addressee(&self) -> Boundary<Option<Addressee>>;
    fn hand_to(&self, addressee: &Addressee) -> Boundary<()>;
    fn session_moved(&self, from: &str, to: &str) -> Boundary<()>;
    fn judged_through(&self) -> Boundary<u64>;
    fn note_addressee(&self, sequence: u64, to: &AddressedTo) -> Boundary<()>;
    fn sessions_to_tell(&self, sequence: u64) -> Boundary<Vec<Joined>>;
    fn spoken(&self, since: f64, until: f64) -> Boundary<Vec<Spoken>>;
    fn note_told(&self, pane: &str, sequence: u64) -> Boundary<()>;
}

pub trait Microphone {
    fn start(&mut self);
    fn next_frame(&mut self) -> Option<Vec<u8>>;
    fn stop(&mut self);
}

#[derive(Clone, Copy)]
pub struct Boundaries<'a> {
    pub effects: &'a dyn WakeEffects,
    pub seat: &'a dyn ConversationSeat,
}
