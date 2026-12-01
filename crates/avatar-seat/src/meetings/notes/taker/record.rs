use super::super::digest::Digest;
use super::super::ports::Ports;
use super::Taker;
use serde_json::{Value, json};

pub(super) fn hear(taker: &mut Taker, ports: &mut Ports) {
    let entries = new_entries(ports, taker.cursor);
    let latest = entries.iter().map(sequence).max();
    taker.cursor = latest.unwrap_or(taker.cursor);
    taker.pending.segments.extend(entries);
}

fn new_entries(ports: &mut Ports, cursor: i64) -> Vec<Value> {
    let entries = ports.hearing.heard_since(cursor);
    if !entries.is_empty() || cursor == 0 {
        return entries;
    }
    let all = ports.hearing.heard_since(0);
    let restarted = all.iter().all(|entry| sequence(entry) < cursor);
    if restarted { all } else { entries }
}

pub(super) fn write_digest(taker: &mut Taker, ports: &mut Ports, now: f64) {
    let written = taker.pending.is_empty() || save_digest(taker, ports, now);
    if written {
        taker.digest_started = now;
    }
}

fn save_digest(taker: &mut Taker, ports: &mut Ports, now: f64) -> bool {
    let lines = taker.pending.lines(&taker.attribution, &taker.audience);
    let Ok(file) = ports.notebook.write_digest(taker.digests + 1, &lines) else {
        return false;
    };
    taker.digests += 1;
    let digest = std::mem::take(&mut taker.pending);
    let span = (taker.digest_started, now);
    let event = digest_event(taker.digests, &file, &digest, span);
    ports.notebook.announce(&event);
    true
}

fn digest_event(number: usize, file: &str, digest: &Digest, span: (f64, f64)) -> Value {
    let (segments, captures) = (digest.segments.len(), digest.captures.len());
    json!({"notes": "digest", "number": number, "file": file,
        "segments": segments, "captures": captures, "from": span.0, "to": span.1})
}

fn sequence(entry: &Value) -> i64 {
    entry.get("sequence").and_then(Value::as_i64).unwrap_or(0)
}
