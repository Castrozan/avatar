use std::path::Path;
use std::thread::{self, JoinHandle};

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use tempfile::tempdir;

use super::{Outcome, everything, heard};

const WRITES_PER_CONNECTION: u32 = 100;

#[test]
fn connections_to_one_file_all_write_without_loss() -> Outcome {
    let directory = tempdir()?;
    let path = directory.path().join("transcript.sqlite");
    let writers: Vec<_> = (0..4).map(|writer| spawn_writer(&path, writer)).collect();
    let finished: Vec<_> = writers.into_iter().map(JoinHandle::join).collect();
    assert!(finished.iter().all(succeeded), "{finished:?}");
    let lines = SqliteArchive::open(&path)?.lines(&everything())?;
    assert_eq!(lines.len(), 4 * WRITES_PER_CONNECTION as usize);
    Ok(())
}

fn succeeded(result: &thread::Result<ArchiveResult<()>>) -> bool {
    matches!(result, Ok(Ok(())))
}

fn spawn_writer(path: &Path, writer: u32) -> JoinHandle<ArchiveResult<()>> {
    let path = path.to_owned();
    thread::spawn(move || write_many(&path, writer))
}

fn write_many(path: &Path, writer: u32) -> ArchiveResult<()> {
    let archive = SqliteArchive::open(path)?;
    for index in 0..WRITES_PER_CONNECTION {
        let second = f64::from(writer * WRITES_PER_CONNECTION + index);
        archive.keep(&heard(second, "concurrent"))?;
    }
    Ok(())
}
