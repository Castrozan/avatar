use std::time::Duration;

use serde_json::Value;

use crate::commands::programs::Programs;
use crate::process::{Captured, run_captured};

const LISTING_TIMEOUT: Duration = Duration::from_secs(20);
const NO_AGENT_ATTACHED: &str = "no pane is hosting an agent";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedAgent {
    pub pane_id: String,
    pub servant: Option<String>,
    pub harness_session: Option<String>,
}

pub struct AgentDirectory {
    programs: Programs,
}

impl AgentDirectory {
    #[must_use]
    pub const fn new(programs: Programs) -> Self {
        Self { programs }
    }

    #[must_use]
    pub fn listed_agents(&self) -> Option<Vec<ListedAgent>> {
        let command = self.programs.words(&["a2a", "list", "--json"]);
        let captured = run_captured(&command, &[], LISTING_TIMEOUT).ok()?;
        listing_of(&captured)
    }
}

fn listing_of(captured: &Captured) -> Option<Vec<ListedAgent>> {
    if reports_no_agent_attached(captured) {
        return Some(Vec::new());
    }
    parse_agents(&captured.stdout).filter(|_| captured.succeeded())
}

fn reports_no_agent_attached(captured: &Captured) -> bool {
    let refusal = String::from_utf8_lossy(&captured.stderr);
    !captured.succeeded() && refusal.contains(NO_AGENT_ATTACHED)
}

fn parse_agents(stdout: &[u8]) -> Option<Vec<ListedAgent>> {
    let listing = serde_json::from_slice::<Value>(stdout).ok()?;
    Some(listing.as_object()?.values().filter_map(agent_of).collect())
}

fn agent_of(entry: &Value) -> Option<ListedAgent> {
    Some(ListedAgent {
        pane_id: text_of(entry, "paneId")?,
        servant: text_of(entry, "servant"),
        harness_session: text_of(entry, "sessionId"),
    })
}

fn text_of(entry: &Value, key: &str) -> Option<String> {
    let text = entry.get(key).and_then(Value::as_str);
    text.filter(|text| !text.is_empty()).map(str::to_owned)
}
