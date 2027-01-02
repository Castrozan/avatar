use avatar_wake::addressing::{ConversationEntry, HeardLine, HeldKeys, Signals};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Past {
    pub machine: String,
    pub ordinary_words: String,
    pub present: Vec<String>,
    #[serde(default)]
    pub dictations: Vec<PastDictation>,
    #[serde(default)]
    pub replies: Vec<PastReply>,
    #[serde(default)]
    pub lines: Vec<PastLine>,
    #[serde(default)]
    pub heard: Vec<PastCall>,
}

#[derive(Deserialize)]
pub struct PastReply {
    pub at: f64,
    pub servant: String,
    pub text: String,
}

#[derive(Deserialize)]
pub struct PastDictation {
    pub started: f64,
    pub ended: f64,
    pub app: String,
    pub text: String,
}

#[derive(Deserialize)]
pub struct PastLine {
    pub sequence: i64,
    pub source: String,
    pub speaker: Option<String>,
    pub text: String,
    pub started: f64,
    pub ended: f64,
    pub holder: String,
    pub answer: Option<RecordedAnswer>,
    stranger: bool,
    keys: Vec<String>,
    held_for: f64,
    spoke_for: f64,
}

#[derive(Deserialize)]
pub struct RecordedAnswer {
    pub choice: String,
}

impl PastLine {
    pub fn entry(&self) -> ConversationEntry {
        let held = HeldKeys {
            keys: self.keys.clone(),
            seconds: self.held_for,
        };
        ConversationEntry {
            started_at: Some(self.started),
            ended_at: Some(self.ended),
            source: Some(self.source.clone()),
            speaker: self.speaker.clone(),
            text: self.text.clone(),
            sequence: Some(self.sequence),
            signals: Signals::of(&held, self.spoke_for, self.stranger),
        }
    }
}

#[derive(Deserialize)]
pub struct PastCall {
    pub text: String,
    pub started: f64,
    pub ended: f64,
    pub keys: Vec<String>,
    pub held_for: f64,
}

impl PastCall {
    pub fn line(&self) -> HeardLine {
        HeardLine {
            text: self.text.clone(),
            started_at: self.started,
            ended_at: self.ended,
            held_keys: HeldKeys {
                keys: self.keys.clone(),
                seconds: self.held_for,
            },
        }
    }
}
