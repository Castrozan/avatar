use super::*;
use crate::machine::{TestResult, text};

const HOST: &str = r#"{"machine": {"role": "host"}}"#;
const REMOTE: &str = r#"{"machine": {"role": "remote"}}"#;
const SPEAKING: [&str; 3] = ["command", "speak", "hello"];

#[test]
fn a_host_pane_that_does_not_hold_the_floor_is_refused_before_anything_is_dispatched() -> TestResult
{
    let machine = live_machine()?;
    machine.configure(HOST)?;
    hold(&machine, "w1-1", "Circe", None)?;
    let output = claim(&machine, &SPEAKING, Some("w1-2"))?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Circe holds the avatar's floor"));
    assert!(output.stdout.is_empty());
    assert_eq!(machine.logged(), "");
    Ok(())
}

#[test]
fn a_host_that_is_the_default_role_claims_the_floor_the_same_way() -> TestResult {
    let machine = live_machine()?;
    hold(&machine, "w1-1", "Circe", None)?;
    let output = claim(&machine, &SPEAKING, Some("w1-2"))?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Circe holds the avatar's floor"));
    Ok(())
}

#[test]
fn a_remote_that_does_not_hold_the_floor_is_refused_as_well() -> TestResult {
    let machine = live_machine()?;
    machine.configure(REMOTE)?;
    hold(&machine, "w1-1", "Circe", None)?;
    let output = claim(&machine, &SPEAKING, Some("w1-2"))?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Circe holds the avatar's floor"));
    assert_eq!(machine.logged(), "");
    Ok(())
}
