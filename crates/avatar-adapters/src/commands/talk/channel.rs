use std::io;
use std::path::PathBuf;

use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::Channel;
use avatar_floor::channel::{self, AddressedTo};

pub struct RoomChannel {
    directory: PathBuf,
}

impl RoomChannel {
    #[must_use]
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }
}

fn failure_of(error: &io::Error) -> TalkFailure {
    TalkFailure::new(error.to_string())
}

impl Channel for RoomChannel {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        channel::join(&self.directory, member, cursor).map_err(|error| failure_of(&error))
    }

    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure> {
        channel::cursor(&self.directory, member).map_err(|error| failure_of(&error))
    }

    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure> {
        channel::advance(&self.directory, member, sequence).map_err(|error| failure_of(&error))
    }

    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure> {
        channel::leave(&self.directory, member).map_err(|error| failure_of(&error))
    }

    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        channel::addressed_to(&self.directory, sequence).map_err(|error| failure_of(&error))
    }
}
