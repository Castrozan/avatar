use std::error::Error;

use avatar_listening::listener::daemon::TranscribeFailure;

use super::fixture::Fixture;
use super::scripted_sender::{HEX_TEXT, SCRIBE_TEXT, ScriptedSender};

type TestResult = Result<(), Box<dyn Error>>;

const SCRIBE_URL: &str = "https://api.elevenlabs.io/v1/speech-to-text";
const HEX_MODELS_URL: &str = "http://127.0.0.1:7/models";
const HEX_CONTROL_URL: &str = "http://127.0.0.1:7/control";
const HEX_TRANSCRIPTION_URL: &str =
    "http://127.0.0.1:7/transcriptions?model=cohere_transcribe_2&language=en";

const CLOUD_THEN_HEX: [&str; 4] = [
    SCRIBE_URL,
    HEX_MODELS_URL,
    HEX_CONTROL_URL,
    HEX_TRANSCRIPTION_URL,
];

fn urls(sender: &ScriptedSender) -> Vec<String> {
    let requests = sender.requests();
    requests.into_iter().map(|request| request.url).collect()
}

#[test]
fn a_segment_goes_to_scribe_and_hex_is_not_asked_while_scribe_answers() -> TestResult {
    let sender = ScriptedSender::answering_scribe_with(200);
    let heard = Fixture::new()?.with_hex_running()?.hear(&sender);
    assert_eq!(heard, Ok(SCRIBE_TEXT.to_owned()));
    assert_eq!(urls(&sender), [SCRIBE_URL]);
    Ok(())
}

#[test]
fn hex_answers_only_after_scribe_fails() -> TestResult {
    let sender = ScriptedSender::answering_scribe_with(503);
    let heard = Fixture::new()?.with_hex_running()?.hear(&sender);
    assert_eq!(heard, Ok(HEX_TEXT.to_owned()));
    assert_eq!(urls(&sender), CLOUD_THEN_HEX);
    Ok(())
}

#[test]
fn a_local_only_listener_sends_nothing_to_the_cloud() -> TestResult {
    let sender = ScriptedSender::answering_scribe_with(200);
    let heard = Fixture::new()?.with_hex_running()?.hear_with(&sender, None);
    assert_eq!(heard, Ok(HEX_TEXT.to_owned()));
    let asked = urls(&sender);
    assert!(asked.iter().all(|url| url.starts_with("http://127.0.0.1")));
    Ok(())
}

#[test]
fn a_failed_scribe_and_an_unreachable_hex_leave_the_segment_to_retry() -> TestResult {
    let sender = ScriptedSender::answering_scribe_with(503);
    let heard = Fixture::new()?.hear(&sender);
    assert!(matches!(heard, Err(TranscribeFailure::Unreachable(_))));
    Ok(())
}

#[test]
fn scribe_receives_the_environment_key_and_the_roster_keyterms() -> TestResult {
    let sender = ScriptedSender::answering_scribe_with(200);
    let heard = Fixture::new()?.with_hex_running()?.hear(&sender);
    assert!(heard.is_ok());
    let request = sender.requests().remove(0);
    let key = ("xi-api-key".to_owned(), "test-key".to_owned());
    assert!(request.headers.contains(&key));
    let body = String::from_utf8_lossy(&request.body.unwrap_or_default()).into_owned();
    assert!(body.contains("name=\"keyterms\"\r\n\r\nOzzie\r\n"));
    Ok(())
}
