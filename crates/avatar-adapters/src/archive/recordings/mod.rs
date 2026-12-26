mod name;
mod reading;

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

use super::state_directory;
use name::{name_of, start_of};

pub use reading::{Recording, SAMPLES_PER_SECOND, recordings_between};

const RECORDINGS: &str = "recordings";
pub const KEPT_SECONDS: f64 = 7.0 * 24.0 * 60.0 * 60.0;

#[must_use]
pub fn recordings_directory() -> PathBuf {
    state_directory().join(RECORDINGS)
}

pub fn create_recording(directory: &Path, source: &str, started_at: f64) -> io::Result<File> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)?;
    remove_expired(directory, started_at)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(directory.join(name_of(source, started_at)))
}

pub fn remove_expired(directory: &Path, now: f64) -> io::Result<()> {
    fs::read_dir(directory)?
        .map(|entry| entry.map(|found| found.path()))
        .filter(|path| path.as_ref().map_or(true, |path| expired(path, now)))
        .try_for_each(|path| fs::remove_file(path?))
}

fn expired(path: &Path, now: f64) -> bool {
    start_of(path).is_some_and(|started_at| started_at + KEPT_SECONDS < now)
}
