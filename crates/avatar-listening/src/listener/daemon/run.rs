use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread;

use super::configuration::ListenerConfiguration;
use super::kit::ListenerKit;
use super::recording::SegmentRecorder;
use super::segments::{PendingWork, SharedNotes, SharedPending};
use super::segments::{
    QueueDesk, QueuedSegment, STOP_DRAIN_SECONDS, StopPlan, segment_queue, write_transcript,
};
use super::timing::wall_seconds_now;
use crate::listener::capture::{
    CAPTURE_RETRY_SECONDS, CallStream, SourceSpeech, StopFlag, Stopping, capture_source, follow_call,
};
use crate::listener::diagnostics::Diagnostics;
use crate::user_units::SystemClock;

pub struct DaemonRequest<Kit, Work, Notes> {
    pub kit: Kit,
    pub configuration: ListenerConfiguration,
    pub pending: Arc<Work>,
    pub stopping: StopFlag,
    pub notes: Notes,
}

struct Capturing<'a, Kit> {
    kit: &'a Kit,
    stopping: &'a StopFlag,
}

impl<'a, Kit> Capturing<'a, Kit> {
    fn new(kit: &'a Kit, stopping: &'a StopFlag) -> Self {
        Self { kit, stopping }
    }
}

type Speech<Kit, Work, Notes> = SourceSpeech<
    <Kit as ListenerKit>::Judge,
    <Kit as ListenerKit>::Hearing,
    <Kit as ListenerKit>::Listening,
    QueueDesk<Work, Notes>,
>;

fn new_speech<Kit: ListenerKit, Work: PendingWork, Notes: Diagnostics + Clone>(
    kit: &Kit,
    desk: &QueueDesk<Work, Notes>,
    source: &str,
) -> Speech<Kit, Work, Notes> {
    let ears = (kit.judge(), kit.hearing(), kit.attention());
    SourceSpeech::new(source, ears, desk.clone(), wall_seconds_now)
}

fn capture_call<Kit: ListenerKit, Work: PendingWork, Notes: Diagnostics + Clone>(
    capturing: &Capturing<Kit>,
    desk: &QueueDesk<Work, Notes>,
    source: &str,
    call: &mut impl CallStream,
) {
    let kit = capturing.kit;
    follow_call(call, capturing.stopping, |voice| {
        let ears = (kit.judge(), kit.hearing_of(&voice.user), kit.attention());
        let desk = desk.clone().spoken_by(&voice.name);
        SourceSpeech::new(source, ears, desk, wall_seconds_now)
    });
}

fn capture_one<Kit: ListenerKit, Work: PendingWork, Notes: Diagnostics + Clone>(
    capturing: &Capturing<Kit>,
    desk: &QueueDesk<Work, Notes>,
    source: &str,
    device: &str,
) {
    while let Some(opened) = capturing.kit.call(device) {
        if let Ok(mut call) = opened {
            capture_call(capturing, desk, source, &mut call);
        }
        capturing.stopping.wait(CAPTURE_RETRY_SECONDS);
        if capturing.stopping.is_set() {
            return;
        }
    }
    let mut launcher = capturing.kit.launcher();
    capture_source(device, &mut launcher, capturing.stopping, || {
        new_speech(capturing.kit, desk, source)
    });
}

fn spawn_captures<'scope, 'env: 'scope, Kit, Work, Notes>(
    scope: &'scope thread::Scope<'scope, 'env>,
    capturing: &'scope Capturing<'env, Kit>,
    sources: &'env BTreeMap<String, String>,
    desk: &QueueDesk<Work, Notes>,
) where
    Kit: ListenerKit,
    Work: PendingWork + Send + Sync + 'scope,
    Notes: Diagnostics + Clone + Send + Sync + 'scope,
{
    for (source, device) in sources {
        let desk = desk.clone();
        scope.spawn(move || capture_one(capturing, &desk, source, device));
    }
}

fn write_until_drained(
    recorder: &mut impl SegmentRecorder,
    receiver: &mut Receiver<QueuedSegment>,
    stopping: &StopFlag,
    pending: &impl PendingWork,
    notes: &mut dyn Diagnostics,
) {
    let clock = SystemClock::new();
    let mut plan = StopPlan {
        stopping,
        clock,
        drain_seconds: STOP_DRAIN_SECONDS,
    };
    write_transcript(recorder, receiver, &mut plan, pending, notes);
}

pub fn run_daemon<Kit: ListenerKit, Work: SharedPending, Notes: SharedNotes>(
    daemon: &mut DaemonRequest<Kit, Work, Notes>,
    recorder: &mut impl SegmentRecorder,
) {
    let (desk, mut receiver) = segment_queue(Arc::clone(&daemon.pending), daemon.notes.clone());
    let capturing = Capturing::new(&daemon.kit, &daemon.stopping);
    thread::scope(|scope| {
        spawn_captures(scope, &capturing, &daemon.configuration.sources, &desk);
        drop(desk);
        let (stopping, pending) = (&daemon.stopping, daemon.pending.as_ref());
        let notes = &mut daemon.notes;
        write_until_drained(recorder, &mut receiver, stopping, pending, notes);
    });
}
