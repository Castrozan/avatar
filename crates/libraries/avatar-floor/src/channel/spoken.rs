use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub const SPOKEN_FILE: &str = "spoken.jsonl";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Spoken {
    pub pane: String,
    pub at: f64,
    pub text: String,
}

pub fn note_spoken(directory: &Path, spoken: &Spoken) -> io::Result<()> {
    if !directory.exists() {
        return Ok(());
    }
    let mut line = serde_json::to_string(spoken)?;
    line.push('\n');
    OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(directory.join(SPOKEN_FILE))?
        .write_all(line.as_bytes())
}

pub fn spoken_between(directory: &Path, since: f64, until: f64) -> io::Result<Vec<Spoken>> {
    match fs::read_to_string(directory.join(SPOKEN_FILE)) {
        Ok(text) => Ok(text
            .lines()
            .filter_map(|line| serde_json::from_str::<Spoken>(line).ok())
            .filter(|spoken| spoken.at > since && spoken.at < until)
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}
