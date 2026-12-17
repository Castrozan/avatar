mod health;
mod process;

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use process::{ControlProcess, identify_agent};
use serde_json::json;

type TestResult = Result<(), Box<dyn Error>>;

#[test]
fn control_subcommand_answers_identify_over_websocket() -> TestResult {
    let process = ControlProcess::start()?;
    let ack = identify_agent(&process.address)?;
    assert_eq!(ack["type"], "identifyAck");
    assert_eq!(ack["role"], "agent");
    Ok(())
}

#[test]
fn control_subcommand_serves_from_the_embedded_cast_in_an_empty_data_directory() -> TestResult {
    let home = tempfile::tempdir()?;
    let environment: [(&str, &OsStr); 1] = [("HOME", home.path().as_os_str())];
    let assets = json!({"data_directory": home.path()});
    let process = ControlProcess::start_with(&[], &environment, &assets)?;
    assert_eq!(identify_agent(&process.address)?["type"], "identifyAck");
    assert!(home.path().join("cast/character-voices.json").is_file());
    Ok(())
}

fn write_characters(home: &Path) -> Result<PathBuf, Box<dyn Error>> {
    let characters = home.join("characters.json");
    std::fs::write(&characters, r#"[{"name": "Test"}]"#)?;
    Ok(characters)
}

#[test]
fn control_subcommand_serves_with_the_real_speech_port_by_default() -> TestResult {
    let home = tempfile::tempdir()?;
    let characters = write_characters(home.path())?;
    let environment: [(&str, &OsStr); 1] = [("HOME", home.path().as_os_str())];
    let assets = json!({"character_voices": characters});
    let process = ControlProcess::start_with(&[], &environment, &assets)?;
    assert_eq!(identify_agent(&process.address)?["type"], "identifyAck");
    Ok(())
}
