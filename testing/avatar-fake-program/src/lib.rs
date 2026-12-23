use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::Path;

const ALREADY_VETTED_LAUNCHER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/launcher.sh");

pub fn install(program: &Path, body: &str) -> io::Result<()> {
    fs::write(program.with_added_extension("body"), format!("{body}\n"))?;
    if program.is_symlink() {
        return Ok(());
    }
    symlink(ALREADY_VETTED_LAUNCHER, program)
}

#[cfg(test)]
mod tests;
