use avatar_seat::meetings::recording::ports::{Announcer, CaptureShelf, Pace};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;

#[derive(Default)]
pub(in crate::recording) struct MemoryShelf {
    pub(in crate::recording) saved: Vec<(i64, f64, Vec<u8>)>,
}

impl CaptureShelf for MemoryShelf {
    fn save_capture(&mut self, meeting: i64, time: f64, image: &[u8]) -> io::Result<String> {
        self.saved.push((meeting, time, image.to_vec()));
        Ok(format!("captures/{meeting}/{time}.jpg"))
    }
}

pub(in crate::recording) type Trace = Rc<RefCell<Vec<String>>>;

#[derive(Default)]
pub(in crate::recording) struct MemoryAnnouncer {
    pub(in crate::recording) events: Vec<Value>,
    pub(in crate::recording) trace: Trace,
}

impl MemoryAnnouncer {
    pub(in crate::recording) fn tracing(trace: &Trace) -> Self {
        Self {
            events: Vec::new(),
            trace: Rc::clone(trace),
        }
    }
}

impl Announcer for MemoryAnnouncer {
    fn announce(&mut self, event: &Value) {
        let name = event["meeting"].as_str().unwrap_or_default();
        self.trace.borrow_mut().push(format!("announce {name}"));
        self.events.push(event.clone());
    }
}

pub(in crate::recording) struct SteppingPace {
    pub(in crate::recording) clock: Rc<Cell<f64>>,
    pub(in crate::recording) waits_left: usize,
}

impl SteppingPace {
    pub(in crate::recording) fn new(clock: &Rc<Cell<f64>>, waits_left: usize) -> Self {
        let clock = Rc::clone(clock);
        Self { clock, waits_left }
    }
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
