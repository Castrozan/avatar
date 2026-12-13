use avatar_discord::client::{capture, leave, play, status};
use avatar_discord::control::{Outcome, Refusal};
use avatar_discord::presence::CallStatus;
use serde_json::{Value, json};

use super::support::{Checked, Scratch, bridge, request_received};

const IN_A_CALL: &[u8] = b"{\"joined\":true,\"listener_present\":true}\n";

#[test]
fn a_bridge_that_is_not_running_reports_no_call_and_nothing_to_leave() -> Checked {
    let scratch = Scratch::new()?;
    assert_eq!(status(&scratch.socket()), CallStatus::default());
    assert_eq!(leave(&scratch.socket()), Outcome::DONE);
    let refused = Outcome::refused(Refusal::BridgeNotRunning);
    assert_eq!(play(&scratch.socket(), "clip.wav".as_ref()), refused);
    assert!(capture(&scratch.socket(), &mut Vec::new()).is_err());
    Ok(())
}

#[test]
fn status_is_read_from_the_running_bridge() -> Checked {
    let scratch = Scratch::new()?;
    let running = bridge(&scratch.socket(), IN_A_CALL)?;
    let read = serde_json::to_value(status(&scratch.socket()))?;
    assert_eq!(read, json!({"joined": true, "listener_present": true}));
    assert_eq!(request_received(running)?, "{\"command\":\"status\"}\n");
    Ok(())
}

#[test]
fn a_clip_is_named_by_its_absolute_path_and_the_refusal_comes_back() -> Checked {
    let scratch = Scratch::new()?;
    let running = bridge(&scratch.socket(), b"{\"error\":\"not_in_a_call\"}\n")?;
    let refused = Outcome::refused(Refusal::NotInACall);
    assert_eq!(play(&scratch.socket(), "clip.wav".as_ref()), refused);
    let request: Value = serde_json::from_str(&request_received(running)?)?;
    let clip = std::path::absolute("clip.wav")?;
    assert_eq!(request, json!({"command": "play", "path": clip}));
    Ok(())
}

#[test]
fn a_bridge_that_stops_mid_clip_is_reported() -> Checked {
    let scratch = Scratch::new()?;
    let running = bridge(&scratch.socket(), b"")?;
    let refused = Outcome::refused(Refusal::BridgeClosedTheConnection);
    assert_eq!(play(&scratch.socket(), "clip.wav".as_ref()), refused);
    request_received(running)?;
    Ok(())
}

#[test]
fn capture_carries_the_call_audio_until_the_bridge_closes() -> Checked {
    let scratch = Scratch::new()?;
    let running = bridge(&scratch.socket(), &[1, 0, 255, 127, 10, 0])?;
    let mut heard = Vec::new();
    capture(&scratch.socket(), &mut heard)?;
    assert_eq!(heard, [1, 0, 255, 127, 10, 0]);
    assert_eq!(request_received(running)?, "{\"command\":\"capture\"}\n");
    Ok(())
}
