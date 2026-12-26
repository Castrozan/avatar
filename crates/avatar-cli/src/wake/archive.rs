use std::cell::RefCell;
use std::path::PathBuf;

use avatar_adapters::archive::recordings::{recordings_directory, remove_expired};
use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::archive::utterance::HeardUtterance;

pub(crate) struct OnDemandArchive {
    path: PathBuf,
    opened: RefCell<Option<SqliteArchive>>,
}

impl OnDemandArchive {
    pub(crate) fn at_default_path() -> Self {
        Self {
            path: default_path(),
            opened: RefCell::new(None),
        }
    }
}

impl UtteranceKeeper for OnDemandArchive {
    fn keep(&self, utterance: &HeardUtterance) -> ArchiveResult<i64> {
        drop(remove_expired(&recordings_directory(), utterance.ended_at));
        let mut slot = self.opened.borrow_mut();
        let archive = match slot.take() {
            Some(open) => open,
            None => SqliteArchive::open(&self.path)?,
        };
        slot.insert(archive).keep(utterance)
    }
}
