use std::fs;

use super::live_machine;
use crate::TestResult;

#[test]
fn a_missing_api_key_is_a_failure_before_anything_is_played() -> TestResult {
    let machine = live_machine()?;
    fs::remove_file(machine.path(".secrets/elevenlabs-api-key"))?;
    let output = machine.run(&["live", "--endpoint", "http://127.0.0.1:9"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(!machine.path("pacat.log").exists());
    Ok(())
}
