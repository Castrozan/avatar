use crate::addressee::exclusive;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub const MEMBERS_FILE: &str = "members.json";
const STAGED_FILE: &str = ".members.json";

#[derive(Serialize, Deserialize)]
struct Member {
    cursor: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    host: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Joined {
    pub pane: String,
    pub host: Option<String>,
    pub listening: bool,
}

type Cursors = BTreeMap<String, Member>;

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

pub fn join(directory: &Path, pane: &str, cursor: u64, host: Option<&str>) -> io::Result<u64> {
    let host = host.map(str::to_owned);
    update(directory, |cursors| {
        let joining = Member { cursor, host };
        cursors.entry(pane.to_owned()).or_insert(joining).cursor
    })
}

pub fn cursor(directory: &Path, pane: &str) -> io::Result<Option<u64>> {
    Ok(read(directory)?.get(pane).map(|member| member.cursor))
}

pub fn joined_before(directory: &Path, sequence: u64) -> io::Result<Vec<Joined>> {
    let unread = read(directory)?
        .into_iter()
        .filter(|(_, member)| member.cursor < sequence);
    Ok(unread
        .map(|(pane, member)| Joined {
            pane,
            host: member.host,
            listening: false,
        })
        .collect())
}

pub fn advance(directory: &Path, pane: &str, sequence: u64) -> io::Result<()> {
    update(directory, |cursors| {
        cursors
            .get_mut(pane)
            .into_iter()
            .for_each(|member| member.cursor = member.cursor.max(sequence));
    })
}

pub fn leave(directory: &Path, pane: &str) -> io::Result<usize> {
    update(directory, |cursors| {
        cursors.remove(pane);
        cursors.len()
    })
}

pub fn prune(directory: &Path, is_live: impl Fn(&str, Option<&str>) -> bool) -> io::Result<usize> {
    update(directory, |cursors| {
        cursors.retain(|pane, member| is_live(pane, member.host.as_deref()));
        cursors.len()
    })
}

pub fn move_member(directory: &Path, from: &str, to: &str, host: Option<&str>) -> io::Result<()> {
    let is_here = |member: &Member| member.host.as_deref() == host;
    if !read(directory)?.get(from).is_some_and(is_here) {
        return Ok(());
    }
    update(directory, |cursors| {
        if let Some(member) = cursors.remove(from) {
            cursors.entry(to.to_owned()).or_insert(member);
        }
    })
}
