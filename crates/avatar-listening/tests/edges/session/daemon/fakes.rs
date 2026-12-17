use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Mutex;
use std::sync::mpsc::RecvTimeoutError;

use avatar_listening::listener::capture::Stopping;
use avatar_listening::listener::daemon::{PendingWork, QueuedSegment, SegmentSource};
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_transcript::archive::error::{ArchiveError, ArchiveResult};
use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::archive::utterance::HeardUtterance;

#[derive(Default)]
pub(super) struct Notes(pub(super) Vec<String>);

impl Diagnostics for Notes {
    fn note(&mut self, line: &str) {
        self.0.push(line.to_owned());
    }
}

pub(super) struct Queue(pub(super) VecDeque<QueuedSegment>);

impl SegmentSource for Queue {
    fn next(&mut self, _timeout_seconds: f64) -> Result<QueuedSegment, RecvTimeoutError> {
        self.0.pop_front().ok_or(RecvTimeoutError::Disconnected)
    }
}

pub(super) struct StopAfter(pub(super) Cell<i64>);

impl Stopping for StopAfter {
    fn is_set(&self) -> bool {
        self.0.set(self.0.get() - 1);
        self.0.get() < 0
    }

    fn wait(&self, _seconds: f64) {}
}

#[derive(Default)]
pub(super) struct Events(Mutex<Vec<String>>);

impl Events {
    pub(super) fn recorded(&self) -> Vec<String> {
        self.0
            .lock()
            .map(|events| events.clone())
            .unwrap_or_default()
    }

    fn push(&self, event: &str) {
        self.0
            .lock()
            .map(|mut events| events.push(event.to_owned()))
            .ok();
    }
}

impl PendingWork for Events {
    fn begin(&self) {
        self.push("begin");
    }

    fn finish(&self) {
        self.push("finish");
    }

    fn clear(&self) {
        self.push("clear");
    }
}

#[derive(Clone, Default)]
pub(super) struct Archive {
    pub(super) kept: Rc<RefCell<Vec<HeardUtterance>>>,
    pub(super) failing: bool,
}

impl UtteranceKeeper for Archive {
    fn keep(&self, utterance: &HeardUtterance) -> ArchiveResult<i64> {
        self.kept.borrow_mut().push(utterance.clone());
        let count = i64::try_from(self.kept.borrow().len()).map_err(ArchiveError::new)?;
        (!self.failing)
            .then_some(count)
            .ok_or_else(|| ArchiveError::new("disk full"))
    }
}
