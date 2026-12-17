use std::sync::mpsc::RecvTimeoutError;

use super::drain::{StopPlan, drain_queue, record_segment};
use super::pending::PendingWork;
use super::queue::{QueuedSegment, SegmentSource};
use crate::listener::capture::Stopping;
use crate::listener::daemon::recording::SegmentRecorder;
use crate::listener::diagnostics::Diagnostics;
use crate::user_units::Clock;

pub const SEGMENT_POLL_SECONDS: f64 = 0.5;

fn await_segment(
    segments: &mut impl SegmentSource,
    stopping: &impl Stopping,
) -> Option<QueuedSegment> {
    match segments.next(SEGMENT_POLL_SECONDS) {
        Ok(segment) => Some(segment),
        Err(RecvTimeoutError::Timeout) => None,
        Err(RecvTimeoutError::Disconnected) => {
            stopping.wait(SEGMENT_POLL_SECONDS);
            None
        }
    }
}

fn write_next(
    recorder: &mut impl SegmentRecorder,
    segments: &mut impl SegmentSource,
    stopping: &impl Stopping,
    pending: &impl PendingWork,
    notes: &mut dyn Diagnostics,
) {
    if let Some(segment) = await_segment(segments, stopping) {
        record_segment(recorder, &segment, pending, notes);
    }
}

pub fn write_transcript<Stop: Stopping>(
    recorder: &mut impl SegmentRecorder,
    segments: &mut impl SegmentSource,
    plan: &mut StopPlan<Stop, impl Clock>,
    pending: &impl PendingWork,
    notes: &mut dyn Diagnostics,
) {
    while !plan.stopping.is_set() {
        write_next(recorder, segments, plan.stopping, pending, notes);
    }
    drain_queue(recorder, segments, plan, pending, notes);
    pending.clear();
}
