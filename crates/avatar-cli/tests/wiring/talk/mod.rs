use std::fs;

use serde_json::Value;

use super::{Machine, TestResult, text};

mod channel;
mod follower;
mod members;
mod speaking;

const INACTIVE_UNITS: &str = "exit 3";
const CONVERSATION_COMMANDS: [&str; 9] = [
    "open", "say", "ask", "hear", "follow", "status", "show", "hide", "close",
];

fn idle_machine() -> Result<Machine, Box<dyn std::error::Error>> {
    Machine::with_tools(&[("systemctl", INACTIVE_UNITS)])
}

#[test]
fn status_of_a_closed_conversation_prints_the_status_line() -> TestResult {
    let machine = idle_machine()?;
    let output = machine.run(&["status"])?;
    assert_eq!(output.status.code(), Some(0));
    let status: Value = serde_json::from_str(text(&output.stdout).trim())?;
    assert_eq!(status["open"], false);
    Ok(())
}

#[test]
fn every_talk_is_logged_as_a_talk_record_in_the_private_wake_log() -> TestResult {
    let machine = idle_machine()?;
    machine.run(&["status"])?;
    let log = machine.wake_log()?;
    let record: Value = serde_json::from_str(log.trim())?;
    let expected = ("talk", "status", "testroom");
    assert_eq!(
        (&record["phase"], &record["action"], &record["room"]),
        (&expected.0.into(), &expected.1.into(), &expected.2.into())
    );
    Ok(())
}

#[test]
fn hearing_with_no_conversation_open_is_refused_with_status_one() -> TestResult {
    let machine = idle_machine()?;
    let output = machine.run(&["hear"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("No conversation is open; run avatar open"));
    Ok(())
}

#[test]
fn an_unknown_command_is_a_conversation_usage_error_with_status_two() -> TestResult {
    let machine = idle_machine()?;
    let output = machine.run(&["juggle"])?;
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("avatar"));
    Ok(())
}

fn listed_conversation_commands(help: &str) -> Vec<&str> {
    let listing = help
        .split("Conversation commands:")
        .nth(1)
        .unwrap_or_default();
    listing
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .collect()
}

#[test]
fn the_top_level_help_lists_every_conversation_command() -> TestResult {
    let output = idle_machine()?.run(&["--help"])?;
    assert_eq!(output.status.code(), Some(0));
    let help = text(&output.stdout);
    let listed = listed_conversation_commands(&help);
    for name in CONVERSATION_COMMANDS {
        assert!(listed.contains(&name), "{name} is missing from {help}");
    }
    Ok(())
}

#[test]
fn a_conversation_command_answers_its_own_help_at_the_top_level() -> TestResult {
    let machine = idle_machine()?;
    let output = machine.run(&["open", "--help"])?;
    assert_eq!(output.status.code(), Some(0));
    assert!(text(&output.stdout).contains("Open the conversation"));
    Ok(())
}

#[test]
fn the_wake_log_is_created_private() -> TestResult {
    let machine = idle_machine()?;
    machine.run(&["status"])?;
    let mode = fs::metadata(machine.path("state/avatar/wake.log"))?;
    assert_eq!(
        std::os::unix::fs::PermissionsExt::mode(&mode.permissions()) & 0o777,
        0o600
    );
    Ok(())
}
