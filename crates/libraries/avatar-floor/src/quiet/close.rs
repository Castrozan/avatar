use super::boundaries::QuietBoundaries;
use super::constants::{
    CALL_ENDED, CLOSING, HOLDER_GONE_CLOSE_SECONDS, HOLDER_LEFT, QUIET_CLOSE_SECONDS,
};
use super::purpose::ListenerPurpose;
use super::seat::Seat;

#[must_use]
pub fn close_when_quiet(boundaries: &dyn QuietBoundaries, dry_run: bool) -> bool {
    if dry_run || boundaries.quiet_seconds() < QUIET_CLOSE_SECONDS {
        return false;
    }
    if !closes_when_quiet(boundaries) {
        return false;
    }
    boundaries.report(CLOSING);
    boundaries.close_conversation();
    true
}

fn closes_when_quiet(boundaries: &dyn QuietBoundaries) -> bool {
    boundaries.listening_purpose() == ListenerPurpose::Conversation
        && boundaries.open_seat() != Seat::Discord
}

#[must_use]
pub fn close_when_the_call_ended(boundaries: &dyn QuietBoundaries, dry_run: bool) -> bool {
    if dry_run || boundaries.open_seat() != Seat::Discord {
        return false;
    }
    if !boundaries.discord_call_ended() {
        return false;
    }
    boundaries.report(CALL_ENDED);
    boundaries.close_conversation();
    true
}

#[must_use]
pub fn close_when_the_holder_left(boundaries: &dyn QuietBoundaries, dry_run: bool) -> bool {
    if dry_run || !left_for_good(boundaries.holder_gone_seconds()) {
        return false;
    }
    if boundaries.listening_purpose() == ListenerPurpose::Meeting {
        return false;
    }
    boundaries.report(HOLDER_LEFT);
    boundaries.close_conversation();
    true
}

fn left_for_good(holder_gone_seconds: Option<f64>) -> bool {
    holder_gone_seconds.is_some_and(|seconds| seconds >= HOLDER_GONE_CLOSE_SECONDS)
}
