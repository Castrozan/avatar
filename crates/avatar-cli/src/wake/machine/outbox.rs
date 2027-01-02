use std::collections::HashMap;
use std::sync::mpsc::{Receiver, SendError, Sender, channel};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Instant;

use avatar_adapters::clock::wall_seconds;
use avatar_wake::listener::{Boundary, SpokenKind, SpokenLine};
use serde_json::{Value, json};

use super::effects::{alerted, notified, prompted};
use crate::support::wake_log::{report_to_log, stamped};

type Lane = (String, Option<String>);

struct Waiting {
    line: SpokenLine,
    ready_at: Instant,
}

pub(super) struct Outbox {
    room: Option<String>,
    lanes: Mutex<HashMap<Lane, Sender<Waiting>>>,
}

impl Outbox {
    pub(super) fn new(room: Option<String>) -> Self {
        Self {
            room,
            lanes: Mutex::default(),
        }
    }

    pub(super) fn put(&self, line: SpokenLine) {
        let lane = (line.pane.clone(), line.host.clone());
        let waiting = Waiting {
            line,
            ready_at: Instant::now(),
        };
        let mut lanes = self.lanes.lock().unwrap_or_else(PoisonError::into_inner);
        let sender = lanes
            .entry(lane.clone())
            .or_insert_with(|| open_lane(self.room.clone()));
        if let Err(SendError(waiting)) = sender.send(waiting) {
            let reopened = open_lane(self.room.clone());
            drop(reopened.send(waiting));
            lanes.insert(lane, reopened);
        }
    }
}

fn open_lane(room: Option<String>) -> Sender<Waiting> {
    let (sender, lines) = channel();
    thread::spawn(move || empty(&lines, room.as_deref()));
    sender
}

fn empty(lines: &Receiver<Waiting>, room: Option<&str>) {
    while let Ok(first) = lines.recv() {
        let together: Vec<Waiting> = std::iter::once(first).chain(lines.try_iter()).collect();
        hand_together(&together, room);
    }
}

fn hand_together(together: &[Waiting], room: Option<&str>) {
    let Some(Waiting { line, .. }) = together.first() else {
        return;
    };
    let texts: Vec<&str> = together.iter().map(|one| one.line.text.as_str()).collect();
    match handed(line, &texts.join("\n")) {
        Ok(delivered) => {
            for one in together {
                report_to_log(&handed_over(one, delivered, room));
            }
        }
        Err(failure) => {
            for Waiting { line, .. } in together {
                let number = line.sequence.unwrap_or_default();
                report_to_log(&format!(
                    "Dropped line {number} for {}: {}",
                    line.pane,
                    failure.message()
                ));
            }
            alerted(&format!("{} did not get what you just said", line.servant));
        }
    }
}

fn handed(line: &SpokenLine, text: &str) -> Boundary<&'static str> {
    if prompted(&line.pane, text, line.host.as_deref())? {
        return Ok("prompt");
    }
    notified(&line.pane, text, line.host.as_deref())?;
    Ok("notify")
}

fn handed_over(one: &Waiting, delivered: &str, room: Option<&str>) -> String {
    match &one.line.kind {
        SpokenKind::Woken { purpose } => delivery(one, purpose, delivered, room),
        SpokenKind::Told { spoken_until } => told(&one.line, *spoken_until, delivered),
    }
}

fn told(line: &SpokenLine, spoken_until: Option<f64>, delivered: &str) -> String {
    let since = spoken_until.map_or_else(String::new, |ended| {
        format!(", {:.1} s after the speech ended", wall_seconds() - ended)
    });
    let number = line.sequence.unwrap_or_default();
    format!("Told {} line {number} by {delivered}{since}", line.pane)
}

fn delivery(one: &Waiting, purpose: &Value, delivered: &str, room: Option<&str>) -> String {
    let line = &one.line;
    let milliseconds = u64::try_from(one.ready_at.elapsed().as_millis()).unwrap_or(u64::MAX);
    let details = json!({
        "purpose": purpose,
        "sequence": line.sequence,
        "servant": line.servant,
        "pane": line.pane,
        "host": line.host,
        "delivered": delivered,
        "delivery_ms": milliseconds,
    });
    let Value::Object(details) = details else {
        return String::new();
    };
    stamped(room, "delivery", details)
}
