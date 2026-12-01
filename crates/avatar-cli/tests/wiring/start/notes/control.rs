use std::error::Error;
use std::fs;

use super::browser::{FakeCall, serve_call};
use super::meeting::{
    NoteTaking, ended, events_until, machine_in_a_call, machine_without_a_browser, notes_command,
    start_notes,
};
use crate::{Machine, TestResult, text};

type Running = (FakeCall, Machine, NoteTaking);

fn note_taker_in_a_call() -> Result<Running, Box<dyn Error>> {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    let taking = start_notes(&machine, "notes")?;
    events_until(&taking, "page_attached");
    Ok((call, machine, taking))
}

#[test]
fn without_a_browser_the_note_taker_hears_until_listening_stops() -> TestResult {
    let machine = machine_without_a_browser()?;
    let taking = start_notes(&machine, "notes")?;
    let opening = events_until(&taking, "page_unavailable");
    fs::write(machine.path("listening"), "false\n")?;
    let ending = ended(taking)?;
    assert_eq!(opening.len(), 2);
    assert_eq!(ending.event["reason"], "listening_stopped");
    assert_eq!(ending.code, Some(0));
    Ok(())
}

#[test]
fn a_second_note_taker_is_refused_while_the_first_runs() -> TestResult {
    let (_call, machine, taking) = note_taker_in_a_call()?;
    let second = notes_command(&machine, &["notes", "start", "--output", "other"]).output()?;
    notes_command(&machine, &["notes", "stop"]).output()?;
    ended(taking)?;
    assert_eq!(second.status.code(), Some(1));
    assert!(text(&second.stderr).contains("A note taker is already running"));
    Ok(())
}

#[test]
fn stop_ends_the_running_note_taker_and_its_listening() -> TestResult {
    let (_call, machine, taking) = note_taker_in_a_call()?;
    let stop = notes_command(&machine, &["notes", "stop"]).output()?;
    let ending = ended(taking)?;
    let log = fs::read_to_string(machine.path("listen.log"))?;
    assert_eq!(text(&stop.stdout).trim(), r#"{"notes":"stopped"}"#);
    assert_eq!(ending.event["reason"], "stopped");
    assert_eq!(log.lines().last(), Some("stop"));
    Ok(())
}

#[test]
fn stop_without_a_note_taker_reports_that_none_runs() -> TestResult {
    let machine = machine_without_a_browser()?;
    let stop = notes_command(&machine, &["notes", "stop"]).output()?;
    assert_eq!(stop.status.code(), Some(0));
    assert_eq!(text(&stop.stdout).trim(), r#"{"notes":"not_running"}"#);
    Ok(())
}
