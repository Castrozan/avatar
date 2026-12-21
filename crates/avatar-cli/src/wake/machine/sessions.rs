use avatar_adapters::commands::{AgentDirectory, FocusProvider, ListedAgent, Programs};
use avatar_routing::names::session::Session;
use avatar_wake::panes::{LivePane, live_sessions};

fn listed_agents() -> Option<Vec<ListedAgent>> {
    AgentDirectory::new(Programs::on_path()).listed_agents()
}

fn live_pane(focused: Option<&str>, agent: ListedAgent) -> LivePane {
    LivePane {
        focused: focused == Some(agent.pane_id.as_str()),
        pane_id: agent.pane_id,
        servant: agent.servant,
        harness_session: agent.harness_session,
    }
}

pub(crate) fn local_sessions(provider: FocusProvider) -> Vec<Session> {
    let focused = provider.focused_pane(Programs::on_path());
    let agents = listed_agents().unwrap_or_default().into_iter();
    let panes: Vec<LivePane> = agents
        .map(|agent| live_pane(focused.as_deref(), agent))
        .collect();
    live_sessions(&panes)
}

pub(crate) fn agent_panes() -> Option<Vec<String>> {
    let agents = listed_agents()?.into_iter();
    Some(agents.map(|agent| agent.pane_id).collect())
}
