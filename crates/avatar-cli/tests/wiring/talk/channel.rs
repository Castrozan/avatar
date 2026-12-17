use std::fs;

use crate::{Machine, TestResult, text};

use super::follower::{PANES, follow_as, follow_everywhere, open_conversation, transcribe};

const SERVANTS_LISTING: &str = r#"echo '{"a": {"paneId": "w1:p1", "servant": "Circe"}, "b": {"paneId": "w1:p2", "servant": "Medea"}}'"#;

const CIRCE_HOLDS: &str =
    r#"{"pane": "w1:p1", "servant": "Circe", "heard_through": 0, "host": null}"#;

fn list_characters(machine: &Machine) -> TestResult {
    let configuration = serde_json::json!({
        "machine": {"name": "testroom"},
        "assets": {"servant_characters": machine.path("characters.txt")},
    });
    machine.configure(&configuration.to_string())
}

fn machine_where_circe_holds_the_floor() -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = open_conversation()?;
    machine.install("a2a", SERVANTS_LISTING)?;
    let characters = "Circe | witch\nMedea | sorceress\n";
    fs::write(machine.path("characters.txt"), characters)?;
    list_characters(&machine)?;
    fs::write(machine.runtime().join("addressee.json"), CIRCE_HOLDS)?;
    Ok(machine)
}

#[test]
fn two_sessions_following_at_once_both_hear_the_same_line() -> TestResult {
    let machine = open_conversation()?;
    let followers = follow_everywhere(&machine)?;
    transcribe(&machine, "hello everyone")?;
    for follower in &followers {
        assert_eq!(follower.heard()?, "[voice] [to: unknown] hello everyone");
    }
    Ok(())
}

#[test]
fn joining_keeps_the_follow_of_the_session_already_there_running_and_takes_no_floor() -> TestResult
{
    let machine = open_conversation()?;
    let first = follow_as(&machine, PANES[0])?;
    let _second = follow_as(&machine, PANES[1])?;
    transcribe(&machine, "still here")?;
    assert_eq!(first.heard()?, "[voice] [to: unknown] still here");
    assert!(!machine.runtime().join("addressee.json").exists());
    Ok(())
}

#[test]
fn a_joined_session_that_is_not_the_holder_is_refused_the_floor() -> TestResult {
    let machine = machine_where_circe_holds_the_floor()?;
    let _followers = follow_everywhere(&machine)?;
    let output = machine
        .command(&["claim-floor"])
        .env("HERDR_PANE_ID", PANES[1])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Circe holds the avatar's floor"));
    Ok(())
}

#[test]
fn a_second_follower_for_the_same_session_is_refused() -> TestResult {
    let machine = open_conversation()?;
    let _first = follow_as(&machine, PANES[0])?;
    let output = machine
        .command(&["talk", "follow"])
        .env("HERDR_PANE_ID", PANES[0])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(!text(&output.stderr).is_empty());
    Ok(())
}

fn close_as(machine: &Machine, pane: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = machine
        .command(&["talk", "close"])
        .env("HERDR_PANE_ID", pane)
        .output()?;
    assert_eq!(output.status.code(), Some(0));
    Ok(text(&output.stdout))
}

#[test]
fn a_session_that_leaves_ends_its_own_follow_while_the_others_keep_hearing() -> TestResult {
    let machine = open_conversation()?;
    let mut leaving = follow_as(&machine, PANES[0])?;
    let staying = follow_as(&machine, PANES[1])?;
    assert!(close_as(&machine, PANES[0])?.contains("\"left\": true"));
    leaving.ends_within_the_wait()?;
    transcribe(&machine, "carry on")?;
    assert_eq!(staying.heard()?, "[voice] [to: unknown] carry on");
    Ok(())
}
