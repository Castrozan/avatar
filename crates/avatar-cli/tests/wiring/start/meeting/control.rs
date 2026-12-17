use std::error::Error;
use std::fs;

use super::browser::{FakeCall, serve_call};
use super::process::{
    Recording, ended, events_until, machine_in_a_call, machine_without_a_browser, meeting_command,
    start_meeting,
};
use crate::{Machine, TestResult, text};

type Running = (FakeCall, Machine, Recording);

fn meeting_in_a_call() -> Result<Running, Box<dyn Error>> {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    let recording = start_meeting(&machine)?;
    events_until(&recording, "page_attached");
    Ok((call, machine, recording))
}

#[test]
fn without_a_browser_the_meeting_is_recorded_until_listening_stops() -> TestResult {
    let machine = machine_without_a_browser()?;
    let recording = start_meeting(&machine)?;
    let opening = events_until(&recording, "page_unavailable");
    fs::write(machine.path("listening"), "false\n")?;
    let ending = ended(recording)?;
    assert_eq!(opening.len(), 2);
    assert_eq!(ending.event["reason"], "listening_stopped");
    assert_eq!(ending.code, Some(0));
    Ok(())
}

#[test]
fn a_second_meeting_is_refused_while_the_first_runs() -> TestResult {
    let (_call, machine, recording) = meeting_in_a_call()?;
    let second = meeting_command(&machine, &["meeting", "start"]).output()?;
    meeting_command(&machine, &["meeting", "stop"]).output()?;
    ended(recording)?;
    assert_eq!(second.status.code(), Some(1));
    assert!(text(&second.stderr).contains("A meeting is already being recorded"));
    Ok(())
}

#[test]
fn stop_ends_the_running_meeting_and_its_listening() -> TestResult {
    let (_call, machine, recording) = meeting_in_a_call()?;
    let stop = meeting_command(&machine, &["meeting", "stop"]).output()?;
    let ending = ended(recording)?;
    let log = fs::read_to_string(machine.path("listen.log"))?;
    assert_eq!(text(&stop.stdout).trim(), r#"{"meeting":"stopped"}"#);
    assert_eq!(ending.event["reason"], "stopped");
    assert_eq!(log.lines().last(), Some("stop"));
    Ok(())
}

#[test]
fn stop_without_a_meeting_reports_that_none_runs() -> TestResult {
    let machine = machine_without_a_browser()?;
    let stop = meeting_command(&machine, &["meeting", "stop"]).output()?;
    assert_eq!(stop.status.code(), Some(0));
    assert_eq!(text(&stop.stdout).trim(), r#"{"meeting":"not_running"}"#);
    Ok(())
}
