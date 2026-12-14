use std::fs;

use avatar_live::conversation::NOT_HANDED_OVER;
use serde_json::{Value, json};

use super::discord::{HEARD_THEN_HELD, STREAM_REQUEST, bridge, in_a_call, session};
use super::server::MockLive;
use super::{live_machine, spawn_live};
use crate::{TestResult, text};

const HELD_BY_OKITA: &str =
    r#"{"pane":"pane-1","servant":"Okita Souji","heard_through":0,"host":null}"#;

fn names_taught(holder: &str) -> Result<Value, Box<dyn std::error::Error>> {
    let machine = live_machine()?;
    fs::write(machine.runtime().join("addressee.json"), holder)?;
    let server = MockLive::start()?;
    let child = spawn_live(&machine, &format!("http://{}", server.address))?;
    child.wait_with_output()?;
    Ok(server.heard().recognizer_names())
}

#[test]
fn a_session_teaches_the_recognizer_the_name_its_floor_holder_is_called_by() -> TestResult {
    assert_eq!(names_taught(HELD_BY_OKITA)?, json!(["Okita"]));
    Ok(())
}

#[test]
fn a_call_withholds_a_task_asked_without_the_holder_name_and_tells_the_voice() -> TestResult {
    let machine = in_a_call(HEARD_THEN_HELD)?;
    fs::write(machine.runtime().join("addressee.json"), HELD_BY_OKITA)?;
    let bridge = bridge(&machine)?;
    let server = MockLive::start()?;
    let output = session(&machine, &server)?;
    assert!(text(&output.stdout).contains("withheld task: Servant, check the build"));
    assert!(server.heard().told(NOT_HANDED_OVER));
    let voice = bridge.join().map_err(|_| "the fake bridge failed")?;
    assert_eq!(voice, STREAM_REQUEST);
    Ok(())
}
