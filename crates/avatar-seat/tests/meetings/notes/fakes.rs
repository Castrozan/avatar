use avatar_seat::meetings::notes::observation::PageObservation;
use avatar_seat::meetings::notes::ports::{Hearing, MeetingPage, Notebook, Pace};
use serde_json::Value;
use std::cell::Cell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

pub(super) struct ScriptedPage {
    pub(super) observations: VecDeque<Option<PageObservation>>,
    pub(super) image: Vec<u8>,
}

impl MeetingPage for ScriptedPage {
    fn observe(&mut self) -> Option<PageObservation> {
        self.observations.pop_front().flatten()
    }

    fn capture_screen(&mut self) -> Option<Vec<u8>> {
        Some(self.image.clone())
    }
}

pub(super) struct TimedHearing {
    pub(super) clock: Rc<Cell<f64>>,
    pub(super) entries: Vec<Value>,
    pub(super) listening: bool,
}

impl Hearing for TimedHearing {
    fn heard_since(&mut self, sequence: i64) -> Vec<Value> {
        let now = self.clock.get();
        self.entries
            .iter()
            .filter(|entry| entry["sequence"].as_i64().unwrap_or(0) > sequence)
            .filter(|entry| entry["time"].as_f64().unwrap_or(0.0) <= now)
            .cloned()
            .collect()
    }

    fn listening(&mut self) -> bool {
        self.listening
    }
}

#[derive(Default)]
pub(super) struct MemoryNotebook {
    pub(super) captures: Vec<(f64, Vec<u8>)>,
    pub(super) digests: Vec<Vec<Value>>,
    pub(super) events: Vec<Value>,
}

impl Notebook for MemoryNotebook {
    fn save_capture(&mut self, time: f64, image: &[u8]) -> io::Result<String> {
        self.captures.push((time, image.to_vec()));
        Ok(format!("captures/{time}.jpg"))
    }

    fn write_digest(&mut self, number: usize, lines: &[Value]) -> io::Result<String> {
        self.digests.push(lines.to_vec());
        Ok(format!("digests/{number:04}.jsonl"))
    }

    fn announce(&mut self, event: &Value) {
        self.events.push(event.clone());
    }
}

pub(super) struct SteppingPace {
    pub(super) clock: Rc<Cell<f64>>,
    pub(super) waits_left: usize,
}

impl Pace for SteppingPace {
    fn now(&mut self) -> f64 {
        self.clock.get()
    }

    fn wait(&mut self, seconds: f64) -> bool {
        self.clock.set(self.clock.get() + seconds);
        self.waits_left = self.waits_left.saturating_sub(1);
        self.waits_left > 0
    }
}
