use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub const ADDRESSED_FILE: &str = "addressed.jsonl";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "servant", rename_all = "snake_case")]
pub enum AddressedTo {
    Servant(String),
    Everyone,
    Unknown,
    Nobody,
}

impl AddressedTo {
    #[must_use]
    pub fn tag(&self) -> String {
        match self {
            Self::Servant(servant) => format!("[to: {servant}]"),
            Self::Everyone => "[to: everyone]".to_owned(),
            Self::Unknown => "[to: unknown]".to_owned(),
            Self::Nobody => "[to: nobody]".to_owned(),
        }
    }
}

#[derive(Serialize, Deserialize)]
struct Note {
    sequence: u64,
    to: AddressedTo,
}

fn appended(directory: &Path) -> io::Result<fs::File> {
    OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .open(directory.join(ADDRESSED_FILE))
}

pub fn note(directory: &Path, sequence: u64, to: &AddressedTo) -> io::Result<()> {
    let record = Note {
        sequence,
        to: to.clone(),
    };
    let mut line = serde_json::to_string(&record)?;
    line.push('\n');
    appended(directory)?.write_all(line.as_bytes())
}

fn notes(directory: &Path) -> io::Result<Vec<Note>> {
    match fs::read_to_string(directory.join(ADDRESSED_FILE)) {
        Ok(text) => Ok(text
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

pub fn judged_through(directory: &Path) -> io::Result<u64> {
    let last = notes(directory)?.into_iter().map(|record| record.sequence).max();
    Ok(last.unwrap_or_default())
}

pub fn addressed_to(directory: &Path, sequence: u64) -> io::Result<Option<AddressedTo>> {
    let noted = notes(directory)?;
    Ok(noted
        .into_iter()
        .rfind(|record| record.sequence == sequence)
        .map(|record| record.to))
}
