use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use avatar_listening::listener::capture::HeardMoments;
use avatar_listening::listener::daemon::{QueuedSegment, RecordError, SegmentRecorder};
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_listening::user_units::Clock;

pub(super) const HEARD: HeardMoments = HeardMoments {
    speech_ended: 1.0,
    segment_closed: 2.0,
};

pub(super) fn segment_named(index: usize) -> QueuedSegment {
    QueuedSegment {
        source: format!("source-{index}"),
        audio: vec![0, 0],
        turn_finished: true,
        heard: HEARD,
    }
}

pub(super) fn queue_of(length: usize) -> VecDeque<QueuedSegment> {
    (0..length).map(segment_named).collect()
}

pub(super) fn names_of(length: usize) -> Vec<String> {
    (0..length).map(|index| format!("source-{index}")).collect()
}

#[derive(Clone, Default)]
pub(super) struct Moment(Rc<Cell<f64>>);

impl Clock for Moment {
    fn monotonic_seconds(&mut self) -> f64 {
        self.0.get()
    }

    fn sleep_seconds(&mut self, seconds: f64) {
        self.0.set(self.0.get() + seconds);
    }
}

pub(super) struct Recording {
    sources: Rc<RefCell<Vec<String>>>,
    moment: Moment,
    seconds_each: f64,
}

impl SegmentRecorder for Recording {
    fn record(
        &mut self,
        segment: &QueuedSegment,
        _notes: &mut dyn Diagnostics,
    ) -> Result<(), RecordError> {
        self.sources.borrow_mut().push(segment.source.clone());
        self.moment.sleep_seconds(self.seconds_each);
        Ok(())
    }
}

pub(super) fn recording_with(seconds_each: f64) -> (Recording, Rc<RefCell<Vec<String>>>, Moment) {
    let (sources, moment) = (Rc::default(), Moment::default());
    let recording = Recording {
        sources: Rc::clone(&sources),
        moment: moment.clone(),
        seconds_each,
    };
    (recording, sources, moment)
}

pub(super) fn expected_events(recorded: usize) -> Vec<String> {
    let finishes = std::iter::repeat_n("finish", recorded);
    finishes.chain(["clear"]).map(str::to_owned).collect()
}
