use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use rusqlite::Connection;
use tempfile::tempdir;

use super::{Outcome, everything, heard, open_temp};

fn mode(path: &Path) -> Result<u32, std::io::Error> {
    Ok(fs::metadata(path)?.permissions().mode() & 0o777)
}

fn pragma(connection: &Connection, name: &str) -> rusqlite::Result<String> {
    connection
        .pragma_query_value(None, name, |row| row.get::<_, rusqlite::types::Value>(0))
        .map(|value| format!("{value:?}"))
}

#[test]
fn opening_creates_a_wal_store_at_the_current_schema_version() -> Outcome {
    let (directory, _archive) = open_temp()?;
    let path = directory.path().join("state").join("transcript.sqlite");
    let connection = Connection::open(&path)?;
    assert_eq!(pragma(&connection, "journal_mode")?, "Text(\"wal\")");
    assert_eq!(pragma(&connection, "user_version")?, "Integer(2)");
    Ok(())
}

#[test]
fn the_store_and_its_directory_are_private() -> Outcome {
    let (directory, _archive) = open_temp()?;
    let path = directory.path().join("state").join("transcript.sqlite");
    assert_eq!(mode(&path)?, 0o600);
    assert_eq!(mode(path.parent().ok_or("parent")?)?, 0o700);
    Ok(())
}

#[test]
fn reopening_keeps_what_was_kept() -> Outcome {
    let (directory, first) = open_temp()?;
    first.keep(&heard(1.0, "first"))?;
    let reopened = SqliteArchive::open(&directory.path().join("state").join("transcript.sqlite"))?;
    reopened.keep(&heard(2.0, "second"))?;
    assert_eq!(reopened.lines(&everything())?.len(), 2);
    Ok(())
}

#[test]
fn a_store_that_cannot_be_created_reports_an_error() -> Outcome {
    let directory = tempdir()?;
    let blocker = directory.path().join("blocker");
    fs::write(&blocker, "file")?;
    assert!(SqliteArchive::open(&blocker.join("transcript.sqlite")).is_err());
    Ok(())
}
