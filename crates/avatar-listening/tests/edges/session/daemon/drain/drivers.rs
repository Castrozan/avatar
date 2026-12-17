use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::super::fakes::{Events, Notes, Queue, StopAfter};
use super::doubles::{HEARD, Recording, queue_of, recording_with};
use avatar_listening::listener::capture::{SegmentDesk, StopFlag, Stopping};
use avatar_listening::listener::daemon::{
    QueuedSegment, StopPlan, segment_queue, write_transcript,
};
use avatar_listening::user_units::{Clock, SystemClock};

pub(super) struct Scenario {
    pub(super) length: usize,
    pub(super) seconds_each: f64,
    pub(super) drain_seconds: f64,
    pub(super) runs_before_stop: i64,
}

pub(super) struct Drained {
    pub(super) sources: Vec<String>,
    pub(super) events: Vec<String>,
    pub(super) notes: Vec<String>,
}

impl Drained {
    fn of(sources: &RefCell<Vec<String>>, events: &Events, notes: Notes) -> Self {
        Self {
            sources: sources.take(),
            events: events.recorded(),
            notes: notes.0,
        }
    }
}

fn plan_of<Stop: Stopping>(
    stopping: &Stop,
    clock: impl Clock,
    drain_seconds: f64,
) -> StopPlan<'_, Stop, impl Clock> {
    StopPlan {
        stopping,
        clock,
        drain_seconds,
    }
}

pub(super) fn drain_with(scenario: &Scenario) -> Drained {
    let (mut recording, sources, moment) = recording_with(scenario.seconds_each);
    let (events, mut notes) = (Events::default(), Notes::default());
    let stopping = StopAfter(Cell::new(scenario.runs_before_stop));
    let mut plan = plan_of(&stopping, moment, scenario.drain_seconds);
    let mut queue = Queue(queue_of(scenario.length));
    write_transcript(&mut recording, &mut queue, &mut plan, &events, &mut notes);
    Drained::of(&sources, &events, notes)
}

fn hand_over_late(mut desk: impl SegmentDesk + Send + 'static) -> JoinHandle<bool> {
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        desk.enqueue("source-late", vec![0, 0], true, HEARD)
    })
}

fn write_stopped(
    recording: &mut Recording,
    receiver: &mut Receiver<QueuedSegment>,
    stopping: &StopFlag,
    events: &Arc<Events>,
) -> Notes {
    let mut notes = Notes::default();
    let mut plan = plan_of(stopping, SystemClock::new(), 7.0);
    write_transcript(recording, receiver, &mut plan, events.as_ref(), &mut notes);
    notes
}

pub(super) fn drain_with_late_capture() -> Drained {
    let (mut recording, sources, _moment) = recording_with(0.0);
    let events = Arc::new(Events::default());
    let (desk, mut receiver) = segment_queue(Arc::clone(&events), Notes::default());
    let (stopping, late) = (StopFlag::new(), hand_over_late(desk));
    stopping.set();
    let notes = write_stopped(&mut recording, &mut receiver, &stopping, &events);
    assert_eq!(late.join().ok(), Some(true));
    Drained::of(&sources, &events, notes)
}
