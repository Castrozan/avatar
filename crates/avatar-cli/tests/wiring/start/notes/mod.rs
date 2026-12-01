mod browser;
mod control;
mod meeting;
mod noted;

use std::fs;

use browser::SCREEN_IMAGE;
use noted::{digest_lines, fields, noted_call};
use serde_json::{Value, json};

use crate::TestResult;

#[test]
fn the_note_taker_warns_about_cloud_transcription_and_ends_with_the_call() -> TestResult {
    let noted = noted_call()?;
    let notice = noted.opening[0]["notice"].as_str().unwrap_or_default();
    assert!(notice.contains("tell the people in it"));
    assert_eq!(
        fields(&noted.opening, "notes"),
        ["started", "page_attached"]
    );
    assert_eq!(noted.ending.event["reason"], "call_ended");
    assert_eq!(noted.ending.code, Some(0));
    Ok(())
}

#[test]
fn digests_name_the_speakers_from_the_captions_and_the_audience_of_dictation() -> TestResult {
    let noted = noted_call()?;
    let lines = digest_lines(&noted.machine)?;
    let speakers = [&json!("Ada"), &json!("Grace"), &Value::Null];
    assert_eq!(fields(&lines, "speaker"), speakers);
    assert_eq!(fields(&lines, "audience"), ["call"]);
    Ok(())
}

#[test]
fn the_shared_screen_is_saved_once_with_its_presenter() -> TestResult {
    let noted = noted_call()?;
    let lines = digest_lines(&noted.machine)?;
    let files = fields(&lines, "file");
    let saved = files.first().and_then(|file| file.as_str()).map(fs::read);
    assert_eq!(fields(&lines, "presenter"), ["Grace"]);
    assert_eq!(files.len(), 1);
    assert_eq!(saved.transpose()?.as_deref(), Some(SCREEN_IMAGE));
    Ok(())
}

#[test]
fn listening_starts_in_the_chosen_language_and_stops_when_the_call_ends() -> TestResult {
    let noted = noted_call()?;
    let log = fs::read_to_string(noted.machine.path("listen.log"))?;
    let calls: Vec<&str> = log.lines().collect();
    assert_eq!(calls[..2], ["status", "start --language pt"]);
    assert_eq!(calls.last(), Some(&"stop"));
    Ok(())
}
