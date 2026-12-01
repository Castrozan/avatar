use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use nix::sys::signal::{Signal, kill};
use nix::unistd::Pid;

const RECORD_FILE: &str = "note-taker.lock";
const DIRECTORY_MODE: u32 = 0o700;
const FILE_MODE: u32 = 0o600;
const STOP_LIMIT: Duration = Duration::from_secs(15);
const STOP_SLICE: Duration = Duration::from_millis(100);
const ALREADY_RUNNING: &str = "A note taker is already running; run avatar-notes stop first";
const STILL_RUNNING: &str = "The note taker did not stop within 15 s";

pub(super) struct Claim {
    _held: File,
}

pub(super) fn claim(session_directory: &Path) -> Result<Claim, String> {
    let mut file = unheld(session_directory).ok_or(ALREADY_RUNNING)?;
    let emptied = file.set_len(0);
    let written = emptied.and_then(|()| write!(file, "{}", std::process::id()));
    written.map_err(|failure| failure.to_string())?;
    Ok(Claim { _held: file })
}

pub(super) fn stop_the_holder(session_directory: &Path) -> Result<bool, String> {
    let Some(holder) = holder(session_directory) else {
        return Ok(false);
    };
    kill(holder, Signal::SIGTERM).map_err(|failure| failure.to_string())?;
    let deadline = Instant::now() + STOP_LIMIT;
    while holder_remains(session_directory) && Instant::now() < deadline {
        thread::sleep(STOP_SLICE);
    }
    let stopped = !holder_remains(session_directory);
    stopped.then_some(true).ok_or(STILL_RUNNING.to_owned())
}

fn holder_remains(session_directory: &Path) -> bool {
    unheld(session_directory).is_none()
}

fn holder(session_directory: &Path) -> Option<Pid> {
    if !holder_remains(session_directory) {
        return None;
    }
    let text = fs::read_to_string(session_directory.join(RECORD_FILE)).ok()?;
    text.trim().parse().ok().map(Pid::from_raw)
}

fn unheld(session_directory: &Path) -> Option<File> {
    let file = open(session_directory).ok()?;
    file.try_lock().ok().map(|()| file)
}

fn open(session_directory: &Path) -> io::Result<File> {
    let mut directory = DirBuilder::new();
    directory.recursive(true).mode(DIRECTORY_MODE);
    directory.create(session_directory)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    let record = session_directory.join(RECORD_FILE);
    options.mode(FILE_MODE).open(record)
}
