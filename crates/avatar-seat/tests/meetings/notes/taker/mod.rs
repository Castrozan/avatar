mod script;

use avatar_seat::meetings::notes::taker::Ending;
use script::{Script, entry, in_call, run};
use serde_json::{Value, json};

fn heard_in_the_meeting() -> Vec<Value> {
    vec![
        entry(1, 100.5, "meeting", "Zibble, wobber!"),
        entry(2, 103.0, "meeting", "plonk farrow"),
        entry(3, 103.5, "human", "quix"),
    ]
}

fn scripted_meeting() -> Script {
    let shared = || Some(in_call(Some(vec![40u8; 576])));
    Script {
        started: 100.0,
        observations: vec![shared(), shared(), shared(), None, None, None],
        entries: heard_in_the_meeting(),
        waits: 100,
        digest_seconds: 2.0,
    }
}

fn stopped_early() -> Script {
    Script {
        started: 0.0,
        observations: vec![Some(in_call(None))],
        entries: vec![entry(1, 0.0, "meeting", "zibble")],
        waits: 1,
        digest_seconds: 60.0,
    }
}

#[test]
fn the_note_taker_ends_by_itself_when_the_call_ends() {
    let (ending, notebook) = run(scripted_meeting());
    let expected = json!({"notes": "ended", "reason": "call_ended", "digests": 2});
    assert_eq!(ending, Ending::CallEnded);
    assert_eq!(notebook.events.last(), Some(&expected));
}

#[test]
fn meeting_segments_are_attributed_from_the_captions() {
    let (_, notebook) = run(scripted_meeting());
    let lines = notebook.digests.iter().flatten();
    let heard = lines.filter(|line| line["source"] == "meeting");
    let speakers: Vec<&Value> = heard.map(|line| &line["speaker"]).collect();
    assert_eq!(speakers, ["Ada", "Grace"]);
}

#[test]
fn dictation_carries_the_audience_of_the_mute_state() {
    let (_, notebook) = run(scripted_meeting());
    let lines = notebook.digests.iter().flatten();
    let audiences: Vec<&Value> = lines.filter_map(|line| line.get("audience")).collect();
    assert_eq!(audiences, ["call"]);
}

#[test]
fn a_stable_shared_screen_is_captured_once() {
    let (_, notebook) = run(scripted_meeting());
    assert_eq!(notebook.captures, vec![(101.0, vec![1, 2, 3])]);
}

#[test]
fn each_digest_is_announced_with_its_window() {
    let (_, notebook) = run(scripted_meeting());
    let kinds: Vec<&Value> = notebook
        .events
        .iter()
        .map(|event| &event["notes"])
        .collect();
    let expected = json!({"notes": "digest", "number": 1, "file": "digests/0001.jsonl",
        "segments": 1, "captures": 1, "from": 100.0, "to": 102.0});
    assert_eq!(kinds, ["page_attached", "digest", "digest", "ended"]);
    assert_eq!(notebook.events.get(1), Some(&expected));
}

#[test]
fn a_stop_request_ends_with_the_partial_digest() {
    let (ending, notebook) = run(stopped_early());
    let reason = notebook.events.last().map(|event| &event["reason"]);
    assert_eq!(ending, Ending::Stopped);
    assert_eq!(notebook.digests.len(), 1);
    assert_eq!(reason, Some(&json!("stopped")));
}
