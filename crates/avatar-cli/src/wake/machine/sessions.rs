use avatar_adapters::commands::{AgentDirectory, FocusProvider, ListedAgent, Programs};
use avatar_routing::names::session::Session;
use avatar_wake::arbitration::pane_moves::AgentPane;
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

pub(crate) fn agent_panes() -> Option<Vec<AgentPane>> {
    let agents = listed_agents()?.into_iter();
    let panes = agents.map(|agent| AgentPane {
        pane_id: agent.pane_id,
        harness_session: agent.harness_session,
    });
    Some(panes.collect())
}

pub(crate) fn sessions_in_every_pane() -> Vec<Session> {
    let agents = listed_agents().unwrap_or_default().into_iter();
    agents
        .filter_map(|agent| {
            Some(Session {
                servant: agent.servant?,
                pane: agent.pane_id,
                host: None,
            })
        })
        .collect()
}
