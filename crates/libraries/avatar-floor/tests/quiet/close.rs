use avatar_floor::quiet::{
    ListenerPurpose, Seat, close_when_quiet, close_when_the_call_ended, close_when_the_holder_left,
};

use super::fakes::FakeBoundaries;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const CLOSING: &str = "report:closing a conversation the avatar has not spoken in for ten minutes";
const QUIET_CLOSE_CALLS: [&str; 4] = [
    "quiet_seconds",
    "listening_purpose",
    CLOSING,
    "close_conversation",
];
const CALL_ENDED: &str =
    "report:closing the conversation because the listener left the Discord call";
const CALL_CLOSE_CALLS: [&str; 4] = [
    "open_seat",
    "discord_call_ended",
    CALL_ENDED,
    "close_conversation",
];

#[test]
fn quiet_for_ten_minutes_reports_and_closes() -> Outcome {
    let boundaries = FakeBoundaries::new(600.0, ListenerPurpose::Conversation, Seat::Room, false);
    assert!(close_when_quiet(&boundaries, false));
    assert_eq!(boundaries.recorded()?, QUIET_CLOSE_CALLS);
    Ok(())
}

#[test]
fn quiet_for_less_than_ten_minutes_waits() -> Outcome {
    let boundaries = FakeBoundaries::new(599.9, ListenerPurpose::Conversation, Seat::Room, false);
    assert!(!close_when_quiet(&boundaries, false));
    assert_eq!(boundaries.recorded()?, ["quiet_seconds"]);
    Ok(())
}

#[test]
fn meeting_and_live_listeners_are_never_closed_when_quiet() -> Outcome {
    let meeting = FakeBoundaries::new(700.0, ListenerPurpose::Meeting, Seat::Room, false);
    assert!(!close_when_quiet(&meeting, false));
    assert_eq!(meeting.recorded()?, ["quiet_seconds", "listening_purpose"]);
    let live = FakeBoundaries::new(700.0, ListenerPurpose::Live, Seat::Room, false);
    assert!(!close_when_quiet(&live, false));
    assert_eq!(live.recorded()?, ["quiet_seconds", "listening_purpose"]);
    Ok(())
}

#[test]
fn a_dry_run_neither_reads_nor_closes() -> Outcome {
    let boundaries = FakeBoundaries::new(700.0, ListenerPurpose::Conversation, Seat::Room, false);
    assert!(!close_when_quiet(&boundaries, true));
    assert!(boundaries.recorded()?.is_empty());
    Ok(())
}

#[test]
fn a_discord_listener_who_left_the_call_closes_the_conversation() -> Outcome {
    let boundaries = FakeBoundaries::new(0.0, ListenerPurpose::Conversation, Seat::Discord, true);
    assert!(close_when_the_call_ended(&boundaries, false));
    assert_eq!(boundaries.recorded()?, CALL_CLOSE_CALLS);
    Ok(())
}

#[test]
fn a_discord_call_still_open_keeps_the_conversation() -> Outcome {
    let boundaries = FakeBoundaries::new(0.0, ListenerPurpose::Conversation, Seat::Discord, false);
    assert!(!close_when_the_call_ended(&boundaries, false));
    assert_eq!(boundaries.recorded()?, ["open_seat", "discord_call_ended"]);
    Ok(())
}

#[test]
fn a_room_seat_never_closes_on_a_call_ending() -> Outcome {
    let boundaries = FakeBoundaries::new(0.0, ListenerPurpose::Conversation, Seat::Room, true);
    assert!(!close_when_the_call_ended(&boundaries, false));
    assert_eq!(boundaries.recorded()?, ["open_seat"]);
    Ok(())
}

#[test]
fn a_dry_run_never_closes_on_a_call_ending() -> Outcome {
    let boundaries = FakeBoundaries::new(0.0, ListenerPurpose::Conversation, Seat::Discord, true);
    assert!(!close_when_the_call_ended(&boundaries, true));
    assert!(boundaries.recorded()?.is_empty());
    Ok(())
}

fn held_by_a_gone_session(seconds: Option<f64>, purpose: ListenerPurpose) -> FakeBoundaries {
    FakeBoundaries {
        holder_gone_seconds: seconds,
        ..FakeBoundaries::new(0.0, purpose, Seat::Room, false)
    }
}

#[test]
fn a_holder_gone_for_half_a_minute_closes_the_conversation() -> Outcome {
    let boundaries = held_by_a_gone_session(Some(30.0), ListenerPurpose::Live);
    assert!(close_when_the_holder_left(&boundaries, false));
    let report = "report:closing the conversation because the session holding it is gone";
    let calls = [
        "holder_gone_seconds",
        "listening_purpose",
        report,
        "close_conversation",
    ];
    assert_eq!(boundaries.recorded()?, calls);
    Ok(())
}

#[test]
fn a_holder_present_or_briefly_gone_or_in_a_meeting_keeps_the_conversation() {
    let conversation = ListenerPurpose::Conversation;
    let kept = [
        (None, conversation),
        (Some(29.9), conversation),
        (Some(60.0), ListenerPurpose::Meeting),
    ];
    for (seconds, purpose) in kept {
        assert!(!close_when_the_holder_left(
            &held_by_a_gone_session(seconds, purpose),
            false
        ));
    }
    assert!(!close_when_the_holder_left(
        &held_by_a_gone_session(Some(60.0), conversation),
        true
    ));
}
