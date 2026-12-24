use std::fs::{DirBuilder, File, OpenOptions};
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

const ADDRESSEE_LOCK: &str = ".addressee.lock";
const SHOWN_CHARACTER_LOCK: &str = ".shown-character.lock";

#[derive(Debug)]
pub struct ExclusiveLock {
    file: File,
}

impl Drop for ExclusiveLock {
    fn drop(&mut self) {
        drop(self.file.unlock());
    }
}

pub fn exclusive(directory: &Path) -> io::Result<ExclusiveLock> {
    locked(directory, ADDRESSEE_LOCK)
}

pub fn showing_a_character(directory: &Path) -> io::Result<ExclusiveLock> {
    locked(directory, SHOWN_CHARACTER_LOCK)
}

fn locked(directory: &Path, name: &str) -> io::Result<ExclusiveLock> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(directory)?;
    let file = lock_file(&directory.join(name))?;
    file.lock()?;
    Ok(ExclusiveLock { file })
}

fn lock_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
}
