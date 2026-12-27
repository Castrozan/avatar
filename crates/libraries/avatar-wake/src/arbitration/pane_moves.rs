use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentPane {
    pub pane_id: String,
    pub harness_session: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneMove {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Default)]
pub struct SessionTrail {
    session_in: BTreeMap<String, String>,
}

impl SessionTrail {
    #[must_use]
    pub fn moves(&self, panes: &[AgentPane]) -> Vec<PaneMove> {
        self.session_in
            .iter()
            .filter(|(pane, _)| panes.iter().all(|listed| &listed.pane_id != *pane))
            .filter_map(|(pane, session)| moved(pane, session, panes))
            .collect()
    }

    pub fn note(&mut self, panes: &[AgentPane]) {
        for pane in panes {
            if let Some(session) = &pane.harness_session {
                self.session_in
                    .insert(pane.pane_id.clone(), session.clone());
            }
        }
    }

    pub fn forget(&mut self, pane: &str) {
        self.session_in.remove(pane);
    }
}

fn moved(from: &str, session: &str, panes: &[AgentPane]) -> Option<PaneMove> {
    let now = panes
        .iter()
        .find(|listed| listed.harness_session.as_deref() == Some(session))?;
    Some(PaneMove {
        from: from.to_owned(),
        to: now.pane_id.clone(),
    })
}
