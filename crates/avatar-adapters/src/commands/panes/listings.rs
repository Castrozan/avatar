use std::cell::RefCell;
use std::collections::BTreeMap;

use super::agents::{AgentDirectory, ListedAgent};

type ListingsByHost = BTreeMap<Option<String>, Option<Vec<ListedAgent>>>;

pub(crate) struct Listings<'agents> {
    agents: &'agents AgentDirectory,
    by_host: RefCell<ListingsByHost>,
}

impl<'agents> Listings<'agents> {
    pub(crate) fn of(agents: &'agents AgentDirectory) -> Self {
        Self {
            agents,
            by_host: RefCell::default(),
        }
    }

    pub(crate) fn may_list(&self, host: Option<&str>, pane: &str) -> bool {
        let mut by_host = self.by_host.borrow_mut();
        let listing = by_host
            .entry(host.map(str::to_owned))
            .or_insert_with(|| self.agents.listed_agents_at(host));
        let listed = |agents: &[ListedAgent]| agents.iter().any(|agent| agent.pane_id == pane);
        listing.as_deref().is_none_or(listed)
    }
}
