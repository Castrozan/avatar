use std::error::Error;

use serde_json::Value;

use avatar_transcript::archive::ports::MeetingRecorder;

use super::process::{machine_without_a_browser, meeting_command};
use super::recorded::{RecordedCall, archive_of, recorded_call};
use crate::{TestResult, text};

fn listed_meeting(recorded: &RecordedCall) -> Result<Value, Box<dyn Error>> {
    let listed = meeting_command(&recorded.machine, &["meeting", "list"]).output()?;
    Ok(serde_json::from_str(text(&listed.stdout).trim())?)
}

#[test]
fn the_list_shows_the_recorded_meeting_with_its_application() -> TestResult {
    let recorded = recorded_call()?;
    let line = listed_meeting(&recorded)?;
    assert_eq!(line["id"], recorded.opening[0]["id"]);
    assert_eq!(line["application"], "google_meet");
    Ok(())
}

#[test]
fn the_list_gives_the_window_in_rfc_3339() -> TestResult {
    let recorded = recorded_call()?;
    let line = listed_meeting(&recorded)?;
    let ends_in_z = |field: &str| line[field].as_str().is_some_and(|time| time.ends_with('Z'));
    assert!(ends_in_z("started_at") && ends_in_z("heard_until"));
    Ok(())
}

fn captures_of(line: &Value) -> Result<&Vec<Value>, Box<dyn Error>> {
    Ok(line["captures"]
        .as_array()
        .ok_or("captures is not an array")?)
}

fn is_text_with(value: &Value, wanted: impl Fn(&str) -> bool) -> bool {
    value.as_str().is_some_and(wanted)
}

#[test]
fn the_list_gives_each_meeting_its_captures_with_the_presenter() -> TestResult {
    let recorded = recorded_call()?;
    let line = listed_meeting(&recorded)?;
    let captures = captures_of(&line)?;
    assert_eq!(captures.len(), 1);
    assert_eq!(captures[0]["presenter"], "Grace");
    assert!(is_text_with(&captures[0]["taken_at"], |time| time.ends_with('Z')));
    assert!(is_text_with(&captures[0]["file"], |file| file.contains("captures")));
    Ok(())
}

#[test]
fn a_meeting_without_pictures_lists_an_empty_captures_array() -> TestResult {
    let machine = machine_without_a_browser()?;
    archive_of(&machine)?.open_meeting(1_700_000_000.0, None, None)?;
    let listed = meeting_command(&machine, &["meeting", "list"]).output()?;
    let line: Value = serde_json::from_str(text(&listed.stdout).trim())?;
    assert_eq!(line["captures"], serde_json::json!([]));
    Ok(())
}
