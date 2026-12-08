use std::fs;

use crate::{Machine, TestResult, text};

use super::follower::{PANES, open_conversation};

const ONLY_FIRST_PANE: &str = r#"echo '{"a": {"paneId": "w1:p1", "servant": "Circe"}}'"#;
const DEAD_PANE: &str = "w1:p9";
const SYSTEMCTL: &str = r#"case "$*" in *is-active*avatar.target*) exit 3;; *) exit 0;; esac"#;

fn machine_with_a_dead_member() -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = open_conversation()?;
    machine.install("systemctl", SYSTEMCTL)?;
    machine.install("avatar-command", "exit 0")?;
    machine.install("avatar-stop", "exit 0")?;
    machine.install("a2a", ONLY_FIRST_PANE)?;
    let joined = r#"{"cursor": 0}"#;
    let members = format!(r#"{{"{}": {joined}, "{DEAD_PANE}": {joined}}}"#, PANES[0]);
    fs::write(machine.runtime().join("members.json"), members)?;
    Ok(machine)
}

fn close_as(machine: &Machine, pane: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = machine
        .command(&["talk", "close"])
        .env("HERDR_PANE_ID", pane)
        .output()?;
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    Ok(text(&output.stdout))
}

#[test]
fn a_member_that_died_without_leaving_does_not_keep_the_conversation_open() -> TestResult {
    let machine = machine_with_a_dead_member()?;
    let printed = close_as(&machine, PANES[0])?;
    assert!(printed.contains("\"open\": false"), "{printed}");
    assert!(!machine.runtime().join("members.json").exists());
    Ok(())
}

#[test]
fn a_member_whose_pane_is_still_there_keeps_the_conversation_open() -> TestResult {
    let machine = machine_with_a_dead_member()?;
    machine.install(
        "a2a",
        r#"echo '{"a": {"paneId": "w1:p1"}, "b": {"paneId": "w1:p9"}}'"#,
    )?;
    let printed = close_as(&machine, PANES[0])?;
    assert!(printed.contains("\"left\": true"), "{printed}");
    Ok(())
}
