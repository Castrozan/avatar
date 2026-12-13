use std::error::Error;
use std::path::PathBuf;

use avatar_discord::control::{Outcome, Refusal, Request};
use avatar_discord::presence::CallStatus;
use serde_json::{Value, json};

type Checked = Result<(), Box<dyn Error>>;

const REFUSAL_NAMES: [(Refusal, &str); 8] = [
    (
        Refusal::ListenerNotInAVoiceChannel,
        "listener_not_in_a_voice_channel",
    ),
    (Refusal::VoiceConnectionFailed, "voice_connection_failed"),
    (Refusal::NotInACall, "not_in_a_call"),
    (Refusal::ClipUnplayable, "clip_unplayable"),
    (Refusal::BridgeDidNotStart, "bridge_did_not_start"),
    (Refusal::BridgeNotRunning, "bridge_not_running"),
    (
        Refusal::BridgeClosedTheConnection,
        "bridge_closed_the_connection",
    ),
    (Refusal::UnknownRequest, "unknown_request"),
];

fn play() -> (Request, Value) {
    let path = PathBuf::from("/tmp/clip.wav");
    let wire = json!({"command": "play", "path": "/tmp/clip.wav"});
    (Request::Play { path }, wire)
}

fn stream() -> (Request, Value) {
    let wire = json!({"command": "stream", "rate": 24000});
    (Request::Stream { rate: 24000 }, wire)
}

fn requests() -> [(Request, Value); 6] {
    [
        (Request::Status, json!({"command": "status"})),
        (Request::Join, json!({"command": "join"})),
        (Request::Leave, json!({"command": "leave"})),
        (Request::Capture, json!({"command": "capture"})),
        play(),
        stream(),
    ]
}

#[test]
fn every_request_travels_as_one_tagged_object() -> Checked {
    for (request, wire) in requests() {
        assert_eq!(serde_json::to_value(&request)?, wire);
        assert_eq!(serde_json::from_value::<Request>(wire)?, request);
    }
    Ok(())
}

#[test]
fn every_refusal_keeps_the_name_the_avatar_reads() -> Checked {
    for (refusal, name) in REFUSAL_NAMES {
        let wire = serde_json::to_value(Outcome::refused(refusal))?;
        assert_eq!(wire, json!({"error": name}));
        assert!(!serde_json::from_value::<Outcome>(wire)?.succeeded());
    }
    Ok(())
}

#[test]
fn success_is_a_null_error_and_status_names_both_facts() -> Checked {
    assert_eq!(serde_json::to_value(Outcome::DONE)?, json!({"error": null}));
    assert!(Outcome::DONE.succeeded());
    let status = CallStatus {
        joined: true,
        listener_present: false,
    };
    let wire = json!({"joined": true, "listener_present": false});
    assert_eq!(serde_json::to_value(status)?, wire);
    Ok(())
}

#[test]
fn an_unknown_command_is_not_a_request() {
    assert!(serde_json::from_str::<Request>(r#"{"command": "hush"}"#).is_err());
    assert!(serde_json::from_str::<Request>("").is_err());
}
