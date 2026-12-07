use std::fs;
use std::process::Child;

use serde_json::Value;

use crate::{Machine, TestResult, text};

use super::follower::{PANES, open_conversation};

const BOTH_PANES: &str = r#"echo '{"result": {"panes": [{"pane_id": "w1:p1", "cwd": "/x"}, {"pane_id": "w1:p2", "cwd": "/y"}]}}'"#;
const ONLY_SECOND_PANE: &str =
    r#"echo '{"result": {"panes": [{"pane_id": "w1:p2", "cwd": "/y"}]}}'"#;
const SERVANTS: &str = r#"echo '{"a": {"paneId": "w1:p1", "servant": "Circe"}, "b": {"paneId": "w1:p2", "servant": "Medea"}}'"#;
const CIRCE_HOLDS: &str =
    r#"{"pane": "w1:p1", "servant": "Circe", "heard_through": 0, "host": null}"#;

fn machine_with_panes(panes: &str) -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = open_conversation()?;
    let spoken = machine.path("spoken.log");
    let speak = format!(
        "echo speak >> {}\necho '{{\"type\": \"speakAck\", \"status\": \"finished\"}}'",
        spoken.display()
    );
    machine.install("avatar-command", &speak)?;
    machine.install("herdr", panes)?;
    machine.install("a2a", SERVANTS)?;
    Ok(machine)
}

fn hold_the_floor(machine: &Machine) -> TestResult {
    fs::write(machine.runtime().join("addressee.json"), CIRCE_HOLDS)?;
    Ok(())
}

fn say_as(machine: &Machine, pane: &str) -> std::io::Result<Child> {
    machine
        .command(&["talk", "say", "hello"])
        .env("HERDR_PANE_ID", pane)
        .stdout(std::process::Stdio::piped())
        .spawn()
}

fn answer_of(child: Child) -> Result<Value, Box<dyn std::error::Error>> {
    let output = child.wait_with_output()?;
    assert_eq!(output.status.code(), Some(0));
    Ok(serde_json::from_str(text(&output.stdout).trim())?)
}

fn spoken_times(machine: &Machine) -> usize {
    let spoken = fs::read_to_string(machine.path("spoken.log")).unwrap_or_default();
    spoken.lines().count()
}

fn is_withheld_for_the_floor(answer: &Value) -> bool {
    answer["status"] == "withheld" && answer["reason"] == "floor"
}

#[test]
fn a_session_that_does_not_hold_the_floor_is_withheld_and_stays_silent() -> TestResult {
    let machine = machine_with_panes(BOTH_PANES)?;
    hold_the_floor(&machine)?;
    let answer = answer_of(say_as(&machine, PANES[1])?)?;
    assert!(is_withheld_for_the_floor(&answer), "{answer}");
    assert_eq!(spoken_times(&machine), 0);
    Ok(())
}

#[test]
fn a_withheld_session_does_not_queue_the_holder_behind_it() -> TestResult {
    let machine = machine_with_panes(BOTH_PANES)?;
    hold_the_floor(&machine)?;
    answer_of(say_as(&machine, PANES[1])?)?;
    let answer = answer_of(say_as(&machine, PANES[0])?)?;
    assert_eq!(answer["status"], "finished");
    assert_eq!(spoken_times(&machine), 1);
    Ok(())
}

#[test]
fn a_holder_with_no_live_pane_yields_the_floor_to_the_session_that_speaks() -> TestResult {
    let machine = machine_with_panes(ONLY_SECOND_PANE)?;
    hold_the_floor(&machine)?;
    let answer = answer_of(say_as(&machine, PANES[1])?)?;
    assert_eq!(answer["status"], "finished");
    assert_eq!(spoken_times(&machine), 1);
    Ok(())
}

fn every_pane_says_at_once(machine: &Machine) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
    let racers: Vec<Child> = PANES
        .iter()
        .map(|pane| say_as(machine, pane))
        .collect::<Result<_, _>>()?;
    racers.into_iter().map(answer_of).collect()
}

#[test]
fn two_sessions_replying_at_once_to_a_free_floor_leave_exactly_one_speaking() -> TestResult {
    let machine = machine_with_panes(BOTH_PANES)?;
    let answers = every_pane_says_at_once(&machine)?;
    let withheld = answers
        .iter()
        .filter(|answer| is_withheld_for_the_floor(answer));
    assert_eq!(withheld.count(), 1, "{answers:?}");
    assert_eq!(spoken_times(&machine), 1);
    Ok(())
}
