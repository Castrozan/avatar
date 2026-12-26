use super::script::{Script, call_for, utterance};
use super::world::run;
use avatar_seat::meetings::recording::recorder::Ending;
use serde_json::json;

const WAIT_SECONDS: f64 = 30.0;

fn waiting_for_chrome() -> Script {
    Script {
        connecting: Some(WAIT_SECONDS),
        waits: 2,
        ..call_for(0)
    }
}

#[test]
fn the_meeting_is_open_and_announced_before_the_page_is_connected() {
    let outcome = run(waiting_for_chrome());
    let trace = outcome.trace();
    assert_eq!(trace[..3], ["open", "announce started", "connect"]);
    assert_eq!(outcome.event_names()[0], "started");
}

#[test]
fn the_application_is_recorded_after_a_successful_connection() {
    let outcome = run(waiting_for_chrome());
    assert_eq!(outcome.trace()[3], "application google_meet");
    assert_eq!(outcome.announced("page_unavailable"), 0);
}

#[test]
fn a_failed_connection_is_announced_once_and_records_no_application() {
    let outcome = run(Script {
        application: None,
        ..waiting_for_chrome()
    });
    assert_eq!(outcome.announced("page_unavailable"), 1);
    assert_eq!(outcome.applications_recorded(), 0);
}

#[test]
fn a_line_heard_while_waiting_for_the_page_is_counted_in_the_meeting() {
    let outcome = run(Script {
        utterances: vec![utterance(1, (110.0, 111.0), "meeting", "plonk farrow")],
        ..waiting_for_chrome()
    });
    let ended = json!({"meeting": "ended", "id": 7, "reason": "stopped", "lines": 1});
    assert_eq!(outcome.ended_event(), ended);
}

#[test]
fn a_stop_during_the_wait_ends_the_meeting_normally() {
    let outcome = run(Script {
        waits: 1,
        ..waiting_for_chrome()
    });
    assert_eq!(outcome.ending, Ok(Ending::Stopped));
    assert_eq!(outcome.ended_event()["reason"], json!("stopped"));
    assert_eq!(outcome.room.ended, 1);
}

#[test]
fn a_stop_during_the_wait_moves_heard_until_past_the_wait() {
    let outcome = run(Script {
        waits: 1,
        ..waiting_for_chrome()
    });
    let moved = outcome.archive.heard_until.borrow();
    assert!(moved.last().is_some_and(|until| *until >= 130.0));
}
