use avatar_adapters::commands::FocusProvider;

use crate::fakes::{TestResult, Tools};

const APP: &str =
    r#"{"info":{"kind":"app"},"connection_state":"connected","session_ids":["session:1"]}"#;
const VIEW: &str = r#"{"session_id":"session:1","active_window_id":"second","windows":[
{"window_id":"first","focused_block_id":"block:other"},
{"window_id":"second","focused_block_id":"block:active"}]}"#;

fn script(clients: &str, view: &str) -> String {
    format!(
        r#"case "$*" in
    "--autostart=false client ls --json") echo '{{"clients":[{clients}]}}' ;;
    "--autostart=false session inspect session:1 --json") echo '{view}' ;;
    *) exit 1 ;;
esac"#
    )
}

#[test]
fn rex_tracks_the_active_window_of_the_connected_app() -> TestResult {
    let tools = Tools::with(&[("rex", &script(APP, VIEW))])?;
    let focus = FocusProvider::Rex.focused_pane(tools.programs());
    assert_eq!(focus.as_deref(), Some("block:active"));
    Ok(())
}

#[test]
fn ambiguous_or_unavailable_rex_focus_does_not_target_an_agent() -> TestResult {
    let tools = Tools::with(&[])?;
    for body in unavailable_focus() {
        tools.write("rex", &body)?;
        assert_eq!(FocusProvider::Rex.focused_pane(tools.programs()), None);
    }
    Ok(())
}

#[test]
fn only_a_session_still_attached_to_the_app_can_supply_focus() -> TestResult {
    let tools = Tools::with(&[("rex", &script(&two_sessions(), VIEW))])?;
    for (command, expected) in SAVED_SESSIONS {
        tools.write("rex-focused-session", command)?;
        let focus = FocusProvider::Rex.focused_pane(tools.programs());
        assert_eq!(focus.as_deref(), expected);
    }
    Ok(())
}

fn unavailable_focus() -> [String; 7] {
    [
        script("", VIEW),
        script(&format!("{APP},{APP}"), VIEW),
        script(&two_sessions(), VIEW),
        script(APP, &VIEW.replace("session:1", "session:2")),
        script(APP, "{}"),
        "exit 1".to_owned(),
        "echo invalid".to_owned(),
    ]
}

fn two_sessions() -> String {
    APP.replace(r#""session:1""#, r#""session:2","session:1""#)
}

const SAVED_SESSIONS: [(&str, Option<&str>); 4] = [
    ("echo session:1", Some("block:active")),
    ("echo session:gone", None),
    ("echo session:1; exit 1", None),
    ("exit 0", None),
];
