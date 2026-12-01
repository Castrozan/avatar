use super::attribution::{Attribution, DICTATION_SOURCE, speech_time};
use super::audience::{Audience, Listener};
use serde_json::{Value, json};

#[derive(Clone, Debug, PartialEq)]
pub struct Capture {
    pub time: f64,
    pub file: String,
    pub presenter: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Digest {
    pub segments: Vec<Value>,
    pub captures: Vec<Capture>,
}

impl Digest {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty() && self.captures.is_empty()
    }

    #[must_use]
    pub fn lines(&self, attribution: &Attribution, audience: &Audience) -> Vec<Value> {
        let segments = self
            .segments
            .iter()
            .map(|entry| segment_line(entry, attribution, audience));
        let mut lines: Vec<Value> = segments
            .chain(self.captures.iter().map(capture_line))
            .collect();
        lines.sort_by(|left, right| line_time(left).total_cmp(&line_time(right)));
        lines
    }
}

#[must_use]
pub fn segment_line(entry: &Value, attribution: &Attribution, audience: &Audience) -> Value {
    let mut line = entry.clone();
    let attributed = attribution.attribute(entry);
    line["kind"] = json!("segment");
    line["speaker"] = json!(attributed.as_ref().map(|(speaker, _)| speaker));
    line["speaker_source"] = json!(attributed.map(|(_, source)| source.name()));
    if entry.get("source").and_then(Value::as_str) == Some(DICTATION_SOURCE) {
        let listener = speech_time(entry).and_then(|time| audience.listener_at(time));
        line["audience"] = json!(listener.map(Listener::name));
    }
    line
}

#[must_use]
pub fn capture_line(capture: &Capture) -> Value {
    json!({
        "kind": "screen",
        "time": capture.time,
        "file": capture.file,
        "presenter": capture.presenter,
    })
}

fn line_time(line: &Value) -> f64 {
    speech_time(line).unwrap_or(f64::INFINITY)
}
