use crate::addressee::exclusive;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub const MEMBERS_FILE: &str = "members.json";
const STAGED_FILE: &str = ".members.json";

type Cursors = BTreeMap<String, u64>;

fn read(directory: &Path) -> io::Result<Cursors> {
    match fs::read_to_string(directory.join(MEMBERS_FILE)) {
        Ok(text) => Ok(serde_json::from_str(&text)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Cursors::new()),
        Err(error) => Err(error),
    }
}

fn write(directory: &Path, cursors: &Cursors) -> io::Result<()> {
    let staged = directory.join(STAGED_FILE);
    let mut output = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&staged)?;
    output.write_all(&serde_json::to_vec(cursors)?)?;
    fs::rename(staged, directory.join(MEMBERS_FILE))
}

fn update<Outcome>(
    directory: &Path,
    change: impl FnOnce(&mut Cursors) -> Outcome,
) -> io::Result<Outcome> {
    let _lock = exclusive(directory)?;
    let mut cursors = read(directory)?;
    let outcome = change(&mut cursors);
    write(directory, &cursors)?;
    Ok(outcome)
}

pub fn join(directory: &Path, pane: &str, cursor: u64) -> io::Result<u64> {
    update(directory, |cursors| {
        *cursors.entry(pane.to_owned()).or_insert(cursor)
    })
}

pub fn cursor(directory: &Path, pane: &str) -> io::Result<Option<u64>> {
    Ok(read(directory)?.get(pane).copied())
}

pub fn advance(directory: &Path, pane: &str, sequence: u64) -> io::Result<()> {
    update(directory, |cursors| {
        cursors
            .get_mut(pane)
            .into_iter()
            .for_each(|cursor| *cursor = (*cursor).max(sequence));
    })
}

pub fn leave(directory: &Path, pane: &str) -> io::Result<usize> {
    update(directory, |cursors| {
        cursors.remove(pane);
        cursors.len()
    })
}

pub fn prune(directory: &Path, is_live: impl Fn(&str) -> bool) -> io::Result<usize> {
    update(directory, |cursors| {
        cursors.retain(|member, _| is_live(member));
        cursors.len()
    })
}
