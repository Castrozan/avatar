use std::sync::mpsc::RecvTimeoutError;

use super::pending::PendingWork;
use super::queue::{QueuedSegment, SegmentSource};
use crate::listener::daemon::recording::SegmentRecorder;
use crate::listener::diagnostics::Diagnostics;
use crate::user_units::Clock;
use crate::user_units::launchd::effects::STOP_WAIT_SECONDS;

const STOP_MARGIN_SECONDS: f64 = 3.0;
pub const STOP_DRAIN_SECONDS: f64 = STOP_WAIT_SECONDS - STOP_MARGIN_SECONDS;

pub struct StopPlan<'a, Stop, Timer> {
    pub stopping: &'a Stop,
    pub clock: Timer,
    pub drain_seconds: f64,
}

pub(super) fn record_segment(
    recorder: &mut impl SegmentRecorder,
    segment: &QueuedSegment,
    pending: &impl PendingWork,
    notes: &mut dyn Diagnostics,
) {
    if let Err(error) = recorder.record(segment, notes) {
        notes.note(&format!("Dropped a {} segment: {error}", segment.source));
    }
    pending.finish();
}

fn next_before(
    deadline: f64,
    segments: &mut impl SegmentSource,
    clock: &mut impl Clock,
) -> Result<QueuedSegment, RecvTimeoutError> {
    let remaining = deadline - clock.monotonic_seconds();
    if remaining <= 0.0 {
        return Err(RecvTimeoutError::Timeout);
    }
    segments.next(remaining)
}

fn announce_dropped(segments: &mut impl SegmentSource, seconds: f64, notes: &mut dyn Diagnostics) {
    let dropped = std::iter::from_fn(|| segments.next(0.0).ok()).count();
    let line =
        format!("Stopped recording after {seconds} seconds; dropped {dropped} queued segments");
    notes.note(&line);
}

pub(super) fn drain_queue<Stop>(
    recorder: &mut impl SegmentRecorder,
    segments: &mut impl SegmentSource,
    plan: &mut StopPlan<Stop, impl Clock>,
    pending: &impl PendingWork,
    notes: &mut dyn Diagnostics,
) {
    let deadline = plan.clock.monotonic_seconds() + plan.drain_seconds;
    let ended = loop {
        match next_before(deadline, segments, &mut plan.clock) {
            Ok(segment) => record_segment(recorder, &segment, pending, notes),
            Err(ended) => break ended,
        }
    };
    if ended == RecvTimeoutError::Timeout {
        announce_dropped(segments, plan.drain_seconds, notes);
    }
}
