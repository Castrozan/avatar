mod connection;
mod final_lines;
mod listing;
mod location;
mod meetings;
mod reading;
pub mod recordings;
mod searching;
mod sql;

use std::fs::{DirBuilder, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

use avatar_transcript::archive::error::{ArchiveError, ArchiveResult};
use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::archive::utterance::HeardUtterance;
use rusqlite::{Connection, params};

pub use location::{default_path, state_directory};

pub struct SqliteArchive {
    connection: Connection,
}

impl SqliteArchive {
    pub fn open(path: &Path) -> ArchiveResult<Self> {
        create_private_file(path).map_err(failure)?;
        let connection = Connection::open(path).map_err(failure)?;
        connection::configure(&connection).map_err(failure)?;
        Ok(Self { connection })
    }

    fn insert(&self, utterance: &HeardUtterance) -> rusqlite::Result<i64> {
        let (label, kind) = voice_columns(utterance);
        let HeardUtterance { source, text, .. } = utterance;
        let (start, end) = (utterance.started_at, utterance.ended_at);
        let values = params![start, end, source, text, label, kind];
        self.connection.execute(sql::INSERT_UTTERANCE, values)?;
        Ok(self.connection.last_insert_rowid())
    }
}

impl UtteranceKeeper for SqliteArchive {
    fn keep(&self, utterance: &HeardUtterance) -> ArchiveResult<i64> {
        self.insert(utterance).map_err(failure)
    }
}

fn voice_columns(utterance: &HeardUtterance) -> (Option<&str>, Option<&str>) {
    let voice = utterance.voice.as_ref();
    let label = voice.map(|voice| voice.label.as_str());
    (label, voice.map(|voice| voice.kind.name()))
}

fn create_private_file(path: &Path) -> io::Result<()> {
    if let Some(directory) = path.parent() {
        create_private_directory(directory)?;
    }
    let mut options = OpenOptions::new();
    options.append(true).create(true).mode(0o600);
    options.open(path).map(drop)
}

fn create_private_directory(directory: &Path) -> io::Result<()> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)
}

fn failure(error: impl std::fmt::Display) -> ArchiveError {
    ArchiveError::new(error)
}
