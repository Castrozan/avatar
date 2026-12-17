use avatar_adapters::commands::present_avatar_window;
use serde_json::json;

use super::{CLIENTS_QUERY, HyprlandFake, avatar_window, controls_window, presented};
use crate::failure::message_of;
use crate::tools::TestResult;

const MOVE_TO_FOURTH: &str = "hyprctl --instance 0 dispatch movetoworkspacesilent 4,address:0xa";
const TOGGLE_FLOATING: &str = "hyprctl --instance 0 dispatch togglefloating address:0xa";

#[test]
fn presenting_moves_the_window_to_the_focused_workspace() -> TestResult {
    let desktop = presented(&[avatar_window(false)])?;
    assert_eq!(desktop.ran.len(), 3);
    assert_eq!(desktop.ran.last().map(String::as_str), Some(MOVE_TO_FOURTH));
    Ok(())
}

#[test]
fn presenting_toggles_floating_only_for_a_floating_window() -> TestResult {
    let desktop = presented(&[avatar_window(true)])?;
    assert_eq!(desktop.ran.len(), 4);
    assert_eq!(
        desktop.ran.last().map(String::as_str),
        Some(TOGGLE_FLOATING)
    );
    Ok(())
}

#[test]
fn presenting_ignores_the_controls_window() -> TestResult {
    let desktop = presented(&[controls_window(), avatar_window(false)])?;
    assert_eq!(desktop.ran.last().map(String::as_str), Some(MOVE_TO_FOURTH));
    Ok(())
}

#[test]
fn a_window_that_never_appears_fails_after_fifteen_seconds() {
    let mut desktop = HyprlandFake::answering(&[(CLIENTS_QUERY, json!([]))]);
    let failure = present_avatar_window(&mut desktop).err();
    assert_eq!(message_of(failure), "The avatar window did not appear");
    assert!(desktop.now >= 15.0);
    assert!(desktop.ran.iter().all(|command| command == CLIENTS_QUERY));
}

#[test]
fn an_answer_that_is_not_a_list_fails_with_its_message() {
    let mut desktop = HyprlandFake::answering(&[(CLIENTS_QUERY, json!({"error": "no"}))]);
    let failure = present_avatar_window(&mut desktop).err();
    assert_eq!(
        message_of(failure),
        "hyprctl answered something other than a JSON list"
    );
}
