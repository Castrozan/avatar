use std::fs;

use serde_json::Value;

use super::{Machine, TestResult, text};

const MAC: &str = r#"{"machine": {"role": "remote"}}"#;
const HOST: &str = r#"{"machine": {"role": "host"}}"#;
const HELD: &str = r#"{"pane": "p9", "servant": "Mara", "heard_through": 0}"#;

fn mac_with_tools(tools: &[(&str, &str)]) -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = Machine::with_tools(tools)?;
    machine.configure(MAC)?;
    Ok(machine)
}

fn idle_machine() -> Result<Machine, Box<dyn std::error::Error>> {
    mac_with_tools(&[])
}

fn machine_holding_a_conversation(
    configuration: &str,
) -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = Machine::with_tools(&[("systemctl", "exit 0")])?;
    machine.configure(configuration)?;
    fs::write(machine.runtime().join("addressee.json"), HELD)?;
    Ok(machine)
}

#[test]
fn the_mac_wake_claim_without_a_room_is_a_usage_error_with_status_two() -> TestResult {
    let output = idle_machine()?.run(&["wake", "--claim", "pane-1"])?;
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("--claim needs --room"));
    Ok(())
}

#[test]
fn the_mac_wake_claim_is_won_once_then_refused_for_another_room() -> TestResult {
    let machine = idle_machine()?;
    let first = machine.run(&["wake", "--claim", "pane-1", "--room", "alpha"])?;
    assert_eq!(first.status.code(), Some(0));
    let record = fs::read_to_string(machine.runtime().join("wake-claims/pane-pane-1"))?;
    assert_eq!(serde_json::from_str::<Value>(&record)?["room"], "alpha");
    let second = machine.run(&["wake", "--claim", "pane-1", "--room", "beta"])?;
    assert_eq!(second.status.code(), Some(1));
    Ok(())
}

#[test]
fn the_mac_wake_reports_no_conversation_while_no_launchd_listener_runs() -> TestResult {
    let machine = idle_machine()?;
    fs::write(machine.runtime().join("addressee.json"), HELD)?;
    let held = machine.run(&["wake", "--conversation"])?;
    assert_eq!(text(&held.stdout), "null\n");
    Ok(())
}

#[test]
fn the_mac_wake_reports_that_nothing_was_heard_while_no_launchd_listener_runs() -> TestResult {
    let output = idle_machine()?.run(&["wake", "--heard-within", "5"])?;
    assert_eq!(text(&output.stdout), "false\n");
    Ok(())
}

#[test]
fn the_mac_wake_lists_a2a_sessions_in_rex_blocks_without_herdr() -> TestResult {
    let a2a = r#"echo '{"s1": {"paneId": "block:01a2", "servant": "Mara"}}'"#;
    let machine = mac_with_tools(&[("a2a", a2a)])?;
    let output = machine.run(&["wake", "--sessions"])?;
    let listing: Value = serde_json::from_str(text(&output.stdout).trim())?;
    assert_eq!(listing["sessions"][0]["servant"], "Mara");
    assert_eq!(listing["sessions"][0]["pane"], "block:01a2");
    Ok(())
}

#[test]
fn listening_on_a_mac_needs_the_avatar_host() -> TestResult {
    let output = idle_machine()?.run(&["wake"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("machine.host is not set"));
    Ok(())
}

#[test]
fn the_same_wake_command_runs_the_host_or_the_mac_implementation_by_the_machine_role() -> TestResult
{
    let on_the_host = machine_holding_a_conversation(HOST)?.run(&["wake", "--conversation"])?;
    let held: Value = serde_json::from_str(text(&on_the_host.stdout).trim())?;
    assert_eq!(held["pane"], "p9");
    let on_the_mac = machine_holding_a_conversation(MAC)?.run(&["wake", "--conversation"])?;
    assert_eq!(text(&on_the_mac.stdout), "null\n");
    Ok(())
}
