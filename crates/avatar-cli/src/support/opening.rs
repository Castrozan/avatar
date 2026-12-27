use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, thread};

use avatar_listening::listener::session::SessionDirectory;

const OPENING_FILE: &str = "opening";
const ANSWERING_VERBS: [&str; 4] = ["say", "ask", "hear", "follow"];
const LONGEST_OPENING: Duration = Duration::from_secs(30);
const LOOK: Duration = Duration::from_millis(100);

fn opening_file(directory: &Path) -> PathBuf {
    directory.join(OPENING_FILE)
}

pub(crate) fn begin_opening(directory: &Path) -> io::Result<()> {
    SessionDirectory::new(directory).create()?;
    fs::write(opening_file(directory), "")
}

pub(crate) fn end_opening(directory: &Path) {
    let _ = fs::remove_file(opening_file(directory));
}

fn is_opening(directory: &Path) -> bool {
    fs::metadata(opening_file(directory))
        .and_then(|marker| marker.modified())
        .ok()
        .and_then(|begun| begun.elapsed().ok())
        .is_some_and(|age| age < LONGEST_OPENING)
}

pub(crate) fn wait_while_opening(directory: &Path, arguments: &[String]) {
    let answers = arguments
        .first()
        .is_some_and(|verb| ANSWERING_VERBS.contains(&verb.as_str()));
    while answers && is_opening(directory) {
        thread::sleep(LOOK);
    }
}
