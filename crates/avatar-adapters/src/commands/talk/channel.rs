use std::io;
use std::path::{Path, PathBuf};

use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::Channel;
use avatar_floor::channel::{self, AddressedTo, Spoken};

use super::lock::is_listening;
use crate::commands::panes::{AgentDirectory, Listings};

pub struct RoomChannel {
    directory: PathBuf,
    agents: AgentDirectory,
    caller_host: Option<String>,
}

impl RoomChannel {
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>, agents: AgentDirectory) -> Self {
        Self {
            directory: directory.into(),
            agents,
            caller_host: None,
        }
    }

    #[must_use]
    pub fn called_from(mut self, host: Option<String>) -> Self {
        self.caller_host = host;
        self
    }

    fn prune_the_dead(&self, keeping: Option<&str>) -> Result<usize, TalkFailure> {
        let liveness = Liveness {
            directory: &self.directory,
            listings: Listings::of(&self.agents),
            keeping,
        };
        let pruned = channel::prune(&self.directory, |member, host| liveness.of(member, host));
        pruned.map_err(|error| failure_of(&error))
    }
}

struct Liveness<'room> {
    directory: &'room Path,
    listings: Listings<'room>,
    keeping: Option<&'room str>,
}

impl Liveness<'_> {
    fn of(&self, member: &str, host: Option<&str>) -> bool {
        let kept = self.keeping == Some(member) || member.is_empty();
        kept || is_listening(self.directory, member) || self.listings.may_list(host, member)
    }
}

fn failure_of(error: &io::Error) -> TalkFailure {
    TalkFailure::new(error.to_string())
}

impl Channel for RoomChannel {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        let host = self.caller_host.as_deref();
        let joined = channel::join(&self.directory, member, cursor, host);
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

    fn note_spoken(&mut self, spoken: &Spoken) -> Result<(), TalkFailure> {
        channel::note_spoken(&self.directory, spoken).map_err(|error| failure_of(&error))
    }

    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        channel::addressed_to(&self.directory, sequence).map_err(|error| failure_of(&error))
    }
}
