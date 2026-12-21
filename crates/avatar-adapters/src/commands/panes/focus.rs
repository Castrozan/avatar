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
    let app = connected_app(&listing)?;
    let session = selected_session(programs, app.get("session_ids")?.as_array()?)?;
    let view = rex_query(programs, &["session", "inspect", session])?;
    if view.get("session_id").and_then(Value::as_str) != Some(session) {
        return None;
    }
    active_block(&view)
}

fn connected_app(listing: &Value) -> Option<&Value> {
    let clients = listing.get("clients")?.as_array()?;
    let mut apps = clients.iter().filter(|client| {
        client.pointer("/info/kind").and_then(Value::as_str) == Some("app")
            && client.get("connection_state").and_then(Value::as_str) == Some("connected")
    });
    let app = apps.next()?;
    apps.next().is_none().then_some(app)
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
