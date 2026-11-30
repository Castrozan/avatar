use std::time::Duration;

use serde_json::Value;

use super::programs::Programs;
use crate::process::run_captured;

const PANE_LIST_TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedPane {
    pub pane_id: String,
    pub harness_session: Option<String>,
    pub directory: String,
    pub focused: bool,
    pub runs_agent: bool,
}

pub struct Herdr {
    programs: Programs,
}

impl Herdr {
    #[must_use]
    pub const fn new(programs: Programs) -> Self {
        Self { programs }
    }

    #[must_use]
    pub fn live_panes(&self) -> Vec<ListedPane> {
        self.listed_panes().unwrap_or_default()
    }

    #[must_use]
    pub fn listed_panes(&self) -> Option<Vec<ListedPane>> {
        let command = self.programs.words(&["herdr", "pane", "list"]);
        let captured = run_captured(&command, &[], PANE_LIST_TIMEOUT).ok()?;
        parse_panes(&captured.stdout).filter(|_| captured.succeeded())
    }
}

fn parse_panes(stdout: &[u8]) -> Option<Vec<ListedPane>> {
    let document = serde_json::from_slice::<Value>(stdout).ok()?;
    let panes = document.pointer("/result/panes")?.as_array()?;
    Some(panes.iter().filter_map(pane_of).collect())
}

fn pane_of(pane: &Value) -> Option<ListedPane> {
    let session = pane.get("agent_session");
    Some(ListedPane {
        pane_id: pane.get("pane_id")?.as_str()?.to_owned(),
        harness_session: session.and_then(harness_session),
        directory: text_of(pane, "cwd"),
        focused: pane.get("focused").and_then(Value::as_bool) == Some(true),
        runs_agent: pane.get("agent").is_some_and(Value::is_string),
    })
}

fn text_of(pane: &Value, key: &str) -> String {
    let text = pane.get(key).and_then(Value::as_str);
    text.unwrap_or_default().to_owned()
}

fn harness_session(session: &Value) -> Option<String> {
    let reports_id = session.get("kind").and_then(Value::as_str) == Some("id");
    let harness = session.get("agent").and_then(Value::as_str)?;
    let value = session.get("value").and_then(Value::as_str)?;
    let known = ["claude", "codex", "opencode"].contains(&harness);
    (reports_id && known && !value.is_empty()).then(|| value.to_owned())
}
