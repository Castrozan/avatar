use avatar_floor::addressee::{Addressee, holds_without_a_pane};

use super::pane_moves::AgentPane;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HolderPresence {
    Present,
    Gone,
    Unknown,
}

#[must_use]
pub fn holder_presence(
    holder: Option<&Addressee>,
    agent_panes: Option<&[AgentPane]>,
) -> HolderPresence {
    match holder {
        Some(holder) if holder.host.is_none() => presence_here(holder, agent_panes),
        _ => HolderPresence::Unknown,
    }
}

fn presence_here(holder: &Addressee, agent_panes: Option<&[AgentPane]>) -> HolderPresence {
    if holds_without_a_pane(holder) {
        return HolderPresence::Present;
    }
    match agent_panes {
        None => HolderPresence::Unknown,
        Some(panes) if panes.iter().any(|listed| listed.pane_id == holder.pane) => {
            HolderPresence::Present
        }
        Some(_) => HolderPresence::Gone,
    }
}

#[derive(Debug, Default)]
pub struct HolderAbsence {
    gone_since: Option<f64>,
}

impl HolderAbsence {
    pub fn observe(&mut self, presence: HolderPresence, now: f64) -> Option<f64> {
        match presence {
            HolderPresence::Present => self.gone_since.take().and(None),
            HolderPresence::Gone => Some(now - *self.gone_since.get_or_insert(now)),
            HolderPresence::Unknown => None,
        }
    }
}
