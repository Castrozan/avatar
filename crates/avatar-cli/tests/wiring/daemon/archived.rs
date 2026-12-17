use std::process::{Child, Stdio};
use std::time::Duration;

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::ArchiveReader;
use avatar_transcript::archive::query::Query;

use super::listener::{
    models_installed, prepared_machine, sampled_machine, start_daemon, terminate,
};
use super::waiting::eventually;
use crate::{Machine, TestResult};

const ARCHIVE: &str = "state/avatar/transcript.sqlite";

fn archived(machine: &Machine) -> Vec<Line> {
    let opened = SqliteArchive::open(&machine.path(ARCHIVE));
    opened
        .and_then(|archive| archive.lines(&Query::last(10)))
        .unwrap_or_default()
}

fn kept_within_a_minute(machine: &Machine) -> bool {
    eventually(|| !archived(machine).is_empty(), Duration::from_mins(1))
}

fn assert_first_line(machine: &Machine, source: &str) {
    let lines = archived(machine);
    assert_eq!(
        (lines[0].source.as_str(), lines[0].text.as_str()),
        (source, "hello there")
    );
}

fn start_wake(machine: &Machine) -> std::io::Result<Child> {
    machine
        .command_with_system_tools(&["wake", "--dry-run"])
        .stderr(Stdio::null())
        .spawn()
}

#[test]
fn the_daemon_keeps_what_it_transcribes_in_the_archive() -> TestResult {
    if !models_installed() {
        return Ok(());
    }
    let machine = prepared_machine()?;
    let child = start_daemon(&machine)?;
    let kept = kept_within_a_minute(&machine);
    assert_eq!(terminate(child)?, Some(0));
    assert!(kept);
    assert_first_line(&machine, "human");
    Ok(())
}

#[test]
fn the_wake_keeps_what_it_hears_in_the_archive_with_no_live_session() -> TestResult {
    let machine = sampled_machine()?;
    machine.install("systemctl", "exit 3")?;
    let mut child = start_wake(&machine)?;
    let kept = kept_within_a_minute(&machine);
    child.kill()?;
    child.wait()?;
    assert!(kept);
    assert_first_line(&machine, "room");
    Ok(())
}
