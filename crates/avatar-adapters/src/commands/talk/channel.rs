use std::io;
use std::path::{Path, PathBuf};

use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::Channel;
use avatar_floor::channel::{self, AddressedTo};

use super::lock::is_held;
use crate::commands::panes::{AgentDirectory, ListedAgent};

pub struct RoomChannel {
    directory: PathBuf,
    agents: AgentDirectory,
}

impl RoomChannel {
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>, agents: AgentDirectory) -> Self {
        Self {
            directory: directory.into(),
            agents,
        }
    }

    fn prune_the_dead(&self, keeping: Option<&str>) -> Result<usize, TalkFailure> {
        let panes = self.agents.listed_agents();
        let alive =
            |member: &str| is_kept_or_alive(&self.directory, panes.as_deref(), keeping, member);
        channel::prune(&self.directory, alive).map_err(|error| failure_of(&error))
    }
}

fn is_kept_or_alive(
    directory: &Path,
    panes: Option<&[ListedAgent]>,
    keeping: Option<&str>,
    member: &str,
) -> bool {
    keeping == Some(member) || is_alive(directory, panes, member)
}

fn is_alive(directory: &Path, panes: Option<&[ListedAgent]>, member: &str) -> bool {
    let listed = panes.is_none_or(|panes| panes.iter().any(|pane| pane.pane_id == member));
    member.is_empty() || listed || is_held(directory, member)
}

fn failure_of(error: &io::Error) -> TalkFailure {
    TalkFailure::new(error.to_string())
}

impl Channel for RoomChannel {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        let joined = channel::join(&self.directory, member, cursor);
        let joined = joined.map_err(|error| failure_of(&error))?;
        self.prune_the_dead(Some(member))?;
        Ok(joined)
    }

    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure> {
        channel::cursor(&self.directory, member).map_err(|error| failure_of(&error))
    }

    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure> {
        channel::advance(&self.directory, member, sequence).map_err(|error| failure_of(&error))
    }

    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure> {
        channel::leave(&self.directory, member).map_err(|error| failure_of(&error))?;
        self.prune_the_dead(None)
    }

    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        channel::addressed_to(&self.directory, sequence).map_err(|error| failure_of(&error))
    }
}
