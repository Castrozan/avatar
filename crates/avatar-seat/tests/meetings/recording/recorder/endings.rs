use super::script::{Script, call_for};
use super::world::run;
use avatar_seat::meetings::recording::ports::Listening;
use avatar_seat::meetings::recording::recorder::Ending;
use serde_json::json;

#[test]
fn an_adopted_listener_is_left_running() {
    let outcome = run(Script {
        listening: Listening::Adopted,
        ..call_for(3)
    });
    assert_eq!(outcome.room.ended, 0);
}

#[test]
fn a_started_listener_is_stopped_once() {
    let outcome = run(Script {
        listening: Listening::Started,
        ..call_for(3)
    });
    assert_eq!(outcome.room.ended, 1);
}

#[test]
fn a_stop_request_ends_with_the_reason_stopped() {
    let outcome = run(Script {
        waits: 1,
        ..call_for(5)
    });
    assert_eq!(outcome.ending, Ok(Ending::Stopped));
    assert_eq!(outcome.last_event()["reason"], json!("stopped"));
}

#[test]
fn a_listening_stop_ends_with_the_reason_listening_stopped() {
    let outcome = run(Script {
        hears_for: 2,
        ..call_for(5)
    });
    assert_eq!(outcome.ending, Ok(Ending::ListeningStopped));
    assert_eq!(outcome.last_event()["reason"], json!("listening_stopped"));
}

#[test]
fn an_unavailable_page_is_announced_and_leaves_the_application_empty() {
    let outcome = run(Script {
        application: None,
        waits: 1,
        ..call_for(0)
    });
    assert_eq!(
        outcome.event_names(),
        ["started", "page_unavailable", "ended"]
    );
    assert_eq!(outcome.archive.opened.borrow()[0].application, None);
}
