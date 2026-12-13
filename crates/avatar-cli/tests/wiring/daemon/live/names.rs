use std::fs;

use serde_json::{Value, json};

use super::server::MockLive;
use super::{live_machine, spawn_live};
use crate::TestResult;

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
