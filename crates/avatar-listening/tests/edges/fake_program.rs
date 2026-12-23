use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn fake_program(directory: &Path, name: &str, body: &str) -> io::Result<PathBuf> {
    let path = directory.join(name);
    avatar_fake_program::install(&path, body)?;
    Ok(path)
}
