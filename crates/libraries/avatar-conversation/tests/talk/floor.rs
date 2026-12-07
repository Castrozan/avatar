use avatar_conversation::talk::run;
use serde_json::{Value, json};

use super::fake::World;

const PANE: &str = "wW:pPT";
const SPEECH: &str = "{\"type\": \"speakAck\", \"status\": \"finished\"}\n";

fn environment_of(pane: Option<&str>) -> Value {
    pane.map_or_else(|| json!({}), |pane| json!({"HERDR_PANE_ID": pane}))
}

fn said(held_by: Option<&str>, pane: Option<&str>) -> Value {
    let scenario = json!({
        "entry": "talk", "argv": ["say", "oi"], "env": environment_of(pane), "ignore_streams": false,
        "units": {"avatar-conversation.target": [[0, true]], "avatar-listener.service": [[0, true]]},
        "files": {"listener.json": "{\"purpose\": \"conversation\"}"},
        "processes": {"avatar-command speak": {"status": 0, "stdout": SPEECH}},
        "floor_held_by": held_by,
    });
    let mut world = World::new(&scenario);
    let exit = run(&mut world, &["say".to_owned(), "oi".to_owned()]);
    world.outcome(exit, None, &Value::Null)
}

fn calls_of(outcome: &Value) -> Vec<&str> {
    let log = outcome["log"].as_array().map_or(&[][..], Vec::as_slice);
    log.iter()
        .filter_map(|entry| entry["call"].as_str())
        .collect()
}

#[test]
fn a_reply_while_another_servant_holds_the_floor_is_withheld_without_speaking() {
    let outcome = said(Some("Circe"), Some(PANE));
    let answer: Value = serde_json::from_str(outcome["stdout"].as_str().unwrap_or_default().trim())
        .unwrap_or(Value::Null);
    assert_eq!(outcome["exit"], 0, "{outcome}");
    assert_eq!(answer["status"], "withheld", "{outcome}");
    assert_eq!(answer["reason"], "floor", "{outcome}");
    assert!(!calls_of(&outcome).contains(&"process"), "{outcome}");
}

#[test]
fn a_reply_withheld_for_the_floor_is_not_remembered_as_a_stopped_one() {
    let outcome = said(Some("Circe"), Some(PANE));
    let calls = calls_of(&outcome);
    let touched = calls.iter().filter(|call| **call == "touch").count();
    assert_eq!(touched, 1, "{outcome}");
    assert!(
        !outcome["log"].to_string().contains("stopped-reply"),
        "{outcome}"
    );
}

#[test]
fn the_session_that_holds_or_wins_the_floor_speaks() {
    let outcome = said(None, Some(PANE));
    assert!(calls_of(&outcome).contains(&"process"), "{outcome}");
}

#[test]
fn a_session_outside_any_pane_is_not_held_to_the_floor() {
    let outcome = said(Some("Circe"), None);
    assert!(calls_of(&outcome).contains(&"process"), "{outcome}");
}
