mod endings;
mod final_transcript;
mod outcome;
mod properties;
mod script;
mod waiting;
mod world;

use avatar_seat::meetings::recording::recorder::Ending;
use script::call_for;
use serde_json::json;
use world::run;

#[test]
fn a_meeting_is_opened_once_with_its_title() {
    let outcome = run(call_for(3));
    let opened = outcome.archive.opened.borrow();
    let starts: Vec<f64> = opened.iter().map(|meeting| meeting.started_at).collect();
    assert_eq!(starts, [100.0]);
    assert_eq!(opened[0].title.as_deref(), Some("Planning"));
}

#[test]
fn the_meeting_id_is_in_the_started_and_ended_events() {
    let outcome = run(call_for(3));
    let ended = json!({"meeting": "ended", "id": 7, "reason": "call_ended", "lines": 3});
    assert_eq!(outcome.ending, Ok(Ending::CallEnded));
    assert_eq!(
        outcome.event_names(),
        ["started", "page_attached", "ended", "final_transcript"]
    );
    assert_eq!(outcome.announcer.events[0]["id"], 7);
    assert_eq!(outcome.ended_event(), ended);
}

#[test]
fn the_start_carries_the_cloud_transcription_notice() {
    let outcome = run(call_for(3));
    let notice = outcome.announcer.events[0]["notice"].as_str();
    assert!(notice.is_some_and(|text| text.contains("tell the people in it")));
}

#[test]
fn meeting_lines_take_the_caption_speaker_and_human_lines_the_audience() {
    let outcome = run(call_for(3));
    let expected = [
        (1, Some("Ada"), None),
        (2, Some("Grace"), None),
        (3, None, Some("call")),
    ];
    let owned = expected.map(|(id, speaker, audience)| {
        (id, speaker.map(str::to_owned), audience.map(str::to_owned))
    });
    assert_eq!(outcome.written(), owned);
}

#[test]
fn an_utterance_waits_for_its_caption_window_to_close() {
    let outcome = run(call_for(20));
    assert_eq!(outcome.written_at(), [(1, 111.0), (2, 113.0), (3, 114.0)]);
}

#[test]
fn a_stable_shared_screen_is_captured_once_for_the_meeting() {
    let outcome = run(call_for(3));
    let captures = outcome.archive.captures.borrow();
    let file = captures.first().map(|capture| capture.file.as_str());
    assert_eq!(outcome.shelf.saved, vec![(7, 101.0, vec![1, 2, 3])]);
    assert_eq!(captures.len(), 1);
    assert_eq!(captures[0].meeting_id, 7);
    assert_eq!(file, Some("captures/7/101.jpg"));
}
