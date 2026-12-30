use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Herdr;
use crate::commands::Programs;
use crate::process::run_captured;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FocusProvider {
    #[default]
    Herdr,
    Rex,
}

impl FocusProvider {
    #[must_use]
    pub fn focused_pane(self, programs: Programs) -> Option<String> {
        match self {
            Self::Herdr => Herdr::new(programs).focused_pane(),
            Self::Rex => rex_focus(&programs),
        }
    }
}

fn rex_query(programs: &Programs, arguments: &[&str]) -> Option<Value> {
    let mut command = programs.words(&["rex", "--autostart=false"]);
    command.extend(arguments.iter().map(|word| (*word).to_owned()));
    command.push("--json".to_owned());
    let captured = run_captured(&command, &[], Duration::from_secs(2)).ok()?;
    if !captured.succeeded() {
        return None;
    }
    serde_json::from_slice(&captured.stdout).ok()
}

fn rex_focus(programs: &Programs) -> Option<String> {
    let listing = rex_query(programs, &["client", "ls"])?;
    let sessions = local_app_sessions(&listing)?;
    let session = selected_session(programs, &sessions)?;
    let view = rex_query(programs, &["session", "inspect", session])?;
    if view.get("session_id").and_then(Value::as_str) != Some(session) {
        return None;
    }
    active_block(&view)
}

fn local_app_sessions(listing: &Value) -> Option<Vec<Value>> {
    let mut sessions: Vec<Value> = Vec::new();
    for client in listing.get("clients")?.as_array()? {
        if !is_connected_local_app(client) {
            continue;
        }
        for session in client.get("session_ids").and_then(Value::as_array).into_iter().flatten() {
            if !sessions.contains(session) {
                sessions.push(session.clone());
            }
        }
    }
    Some(sessions)
}

fn is_connected_local_app(client: &Value) -> bool {
    let text = |pointer| client.pointer(pointer).and_then(Value::as_str);
    text("/info/kind") == Some("app")
        && text("/info/platform") == Some(std::env::consts::OS)
        && text("/connection_state") == Some("connected")
}

fn active_block(view: &Value) -> Option<String> {
    let active = view.get("active_window_id")?.as_str()?;
    let windows = view.get("windows")?.as_array()?;
    let window = windows
        .iter()
        .find(|window| window.get("window_id").and_then(Value::as_str) == Some(active))?;
    let block = window.get("focused_block_id")?.as_str()?;
    block.starts_with("block:").then(|| block.to_owned())
}

fn selected_session<'a>(programs: &Programs, sessions: &'a [Value]) -> Option<&'a str> {
    let selected = match sessions {
        [] => return None,
        [session] => session,
        _ => saved_session(programs, sessions)?,
    };
    selected
        .as_str()
        .filter(|id| id.starts_with("session:") && id.len() > "session:".len())
}

fn saved_session<'a>(programs: &Programs, sessions: &'a [Value]) -> Option<&'a Value> {
    let command = programs.words(&["rex-focused-session"]);
    let captured = run_captured(&command, &[], Duration::from_secs(2)).ok()?;
    if !captured.succeeded() {
        return None;
    }
    let focused = std::str::from_utf8(&captured.stdout).ok()?.trim();
    sessions
        .iter()
        .find(|session| session.as_str() == Some(focused))
}
