mod browser;
mod control;
mod process;
mod recorded;

use std::fs;

use std::error::Error;
use std::sync::atomic::Ordering;

use browser::{FakeCall, SCREEN_IMAGE, serve_call};
use process::{Ended, ended, events_until, machine_in_a_call, meeting_command, start_meeting};
use recorded::{RecordedCall, meeting_lines, names_of, recorded_call};
use serde_json::Value;

use crate::{Machine, TestResult, text};

#[test]
fn the_meeting_warns_about_cloud_transcription() -> TestResult {
    let recorded = recorded_call()?;
    let notice = recorded.opening[0]["notice"].as_str().unwrap_or_default();
    assert!(notice.contains("tell the people in it"));
    assert_eq!(names_of(&recorded.opening), ["started", "page_attached"]);
    Ok(())
}

#[test]
fn the_meeting_ends_with_the_call_and_names_its_id_and_lines() -> TestResult {
    let recorded = recorded_call()?;
    assert_eq!(recorded.ending.event["reason"], "call_ended");
    assert_eq!(recorded.ending.event["id"], recorded.opening[0]["id"]);
    assert_eq!(recorded.ending.event["lines"], 3);
    assert_eq!(recorded.ending.code, Some(0));
    Ok(())
}

#[test]
fn the_archive_names_the_speakers_from_the_captions_and_the_audience_of_the_human() -> TestResult {
    let recorded = recorded_call()?;
    let lines = meeting_lines(&recorded.machine)?;
    let speakers: Vec<_> = lines.iter().map(|line| line.speaker.as_deref()).collect();
    let audiences: Vec<_> = lines.iter().map(|line| line.audience.as_deref()).collect();
    assert_eq!(speakers, [Some("Ada"), Some("Grace"), None]);
    assert_eq!(audiences, [None, None, Some("call")]);
    Ok(())
}

#[test]
fn the_shared_screen_is_saved_once_under_the_meeting() -> TestResult {
    let recorded = recorded_call()?;
    let id = recorded.opening[0]["id"].as_i64().unwrap_or_default();
    let directory = recorded
        .machine
        .path(&format!("state/avatar/captures/{id}"));
    let files: Vec<_> = fs::read_dir(directory)?.collect::<Result<_, _>>()?;
    assert_eq!(files.len(), 1);
    assert_eq!(fs::read(files[0].path())?, SCREEN_IMAGE);
    Ok(())
}

#[test]
fn listening_starts_in_the_chosen_language_and_stops_when_the_call_ends() -> TestResult {
    let recorded = recorded_call()?;
    let log = fs::read_to_string(recorded.machine.path("listen.log"))?;
    let calls: Vec<&str> = log.lines().collect();
    assert_eq!(calls[..2], ["status", "start --language pt"]);
    assert_eq!(calls.last(), Some(&"stop"));
    Ok(())
}

#[test]
fn a_listener_that_already_runs_is_adopted_and_left_running() -> TestResult {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    fs::write(machine.path("listening"), "true\n")?;
    let ending = end_the_call_after_attaching(&call, &machine)?;
    let log = fs::read_to_string(machine.path("listen.log"))?;
    assert_eq!(ending.event["reason"], "call_ended");
    assert!(log.lines().all(|line| line == "status"));
    Ok(())
}

fn end_the_call_after_attaching(
    call: &FakeCall,
    machine: &Machine,
) -> Result<Ended, Box<dyn Error>> {
    let recording = start_meeting(machine)?;
    events_until(&recording, "page_attached");
    call.left.store(true, Ordering::SeqCst);
    ended(recording)
}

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
