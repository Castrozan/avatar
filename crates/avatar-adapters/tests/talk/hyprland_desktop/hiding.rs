use avatar_adapters::commands::hide_avatar_window;
use serde_json::json;

use super::{CLIENTS_QUERY, HyprlandFake, avatar_window};
use crate::tools::TestResult;

#[test]
fn hiding_without_an_avatar_window_only_asks_for_the_clients() -> TestResult {
    let mut desktop = HyprlandFake::answering(&[(CLIENTS_QUERY, json!([]))]);
    hide_avatar_window(&mut desktop)?;
    assert_eq!(desktop.ran, [CLIENTS_QUERY]);
    Ok(())
}

#[test]
fn hiding_moves_the_window_to_the_avatar_special_workspace() -> TestResult {
    let mut desktop = HyprlandFake::answering(&[(CLIENTS_QUERY, json!([avatar_window(false)]))]);
    hide_avatar_window(&mut desktop)?;
    assert_eq!(
        desktop.ran,
        [
            CLIENTS_QUERY,
            "hyprctl --instance 0 dispatch movetoworkspacesilent special:avatar,address:0xa"
        ]
    );
    Ok(())
}
