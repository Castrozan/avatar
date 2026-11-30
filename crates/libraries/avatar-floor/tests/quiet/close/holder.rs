use avatar_floor::quiet::{ListenerPurpose, Seat, close_when_the_holder_left};

use crate::fakes::FakeBoundaries;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const HOLDER_LEFT: &str = "report:closing the conversation because the session holding it is gone";
const HOLDER_CLOSE_CALLS: [&str; 4] = [
    "holder_gone_seconds",
    "listening_purpose",
    HOLDER_LEFT,
    "close_conversation",
];

fn closes(seconds: Option<f64>, purpose: ListenerPurpose, dry_run: bool) -> bool {
    let boundaries = FakeBoundaries {
        holder_gone_seconds: seconds,
        ..FakeBoundaries::new(0.0, purpose, Seat::Room, false)
    };
    close_when_the_holder_left(&boundaries, dry_run)
}

#[test]
fn a_holder_gone_for_half_a_minute_reports_and_closes() -> Outcome {
    let boundaries = FakeBoundaries {
        holder_gone_seconds: Some(30.0),
        ..FakeBoundaries::new(0.0, ListenerPurpose::Live, Seat::Room, false)
    };
    assert!(close_when_the_holder_left(&boundaries, false));
    assert_eq!(boundaries.recorded()?, HOLDER_CLOSE_CALLS);
    Ok(())
}

#[test]
fn a_holder_present_or_briefly_gone_keeps_the_conversation() {
    assert!(!closes(None, ListenerPurpose::Conversation, false));
    assert!(!closes(Some(29.9), ListenerPurpose::Conversation, false));
}

#[test]
fn a_meeting_or_a_dry_run_is_never_closed_for_a_gone_holder() {
    assert!(!closes(Some(60.0), ListenerPurpose::Meeting, false));
    assert!(!closes(Some(60.0), ListenerPurpose::Conversation, true));
    assert!(closes(Some(60.0), ListenerPurpose::Conversation, false));
}
