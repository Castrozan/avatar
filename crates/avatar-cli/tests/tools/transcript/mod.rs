mod filters;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::ports::{MeetingRecorder, UtteranceKeeper};
use avatar_transcript::archive::utterance::{HeardUtterance, Voice, VoiceKind};
use serde_json::Value;
use tempfile::{TempDir, tempdir};

use crate::{TestResult, run_isolated};

fn heard(started_at: f64, text: &str, voice: Option<Voice>) -> HeardUtterance {
    HeardUtterance {
        started_at,
        ended_at: started_at + 2.0,
        source: "room".to_owned(),
        text: text.to_owned(),
        voice,
    }
}

pub(super) fn default_store(home: &Path) -> PathBuf {
    home.join(".local/state/avatar/transcript.sqlite")
}

pub(super) fn seed(store: &Path) -> TestResult {
    let archive = SqliteArchive::open(store)?;
    let lucas = Voice {
        label: "Lucas".to_owned(),
        kind: VoiceKind::Enrolled,
    };
    let meeting = archive.open_meeting(1_700_000_000.0, Some("Sync"), None)?;
    archive.move_heard_until(meeting, 1_700_000_100.0)?;
    archive.keep(&heard(1_700_000_010.0, "budget review", Some(lucas)))?;
    archive.keep(&heard(1_700_000_500.0, "after the call", None))?;
    Ok(())
}

pub(super) fn seeded_home() -> Result<TempDir, Box<dyn Error>> {
    let home = tempdir()?;
    seed(&default_store(home.path()))?;
    Ok(home)
}

pub(super) fn printed(home: &Path, arguments: &[&str]) -> Result<Vec<Value>, Box<dyn Error>> {
    let output = run_isolated(arguments, home, b"")?;
    assert!(output.status.success(), "{:?}", output.stderr);
    let text = String::from_utf8(output.stdout)?;
    Ok(text
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?)
}

pub(super) fn texts(home: &Path, arguments: &[&str]) -> Result<Vec<String>, Box<dyn Error>> {
    let lines = printed(home, arguments)?;
    Ok(lines.iter().map(|line| line["text"].to_string()).collect())
}

#[test]
fn a_store_that_does_not_exist_prints_nothing_and_succeeds() -> TestResult {
    let home = tempdir()?;
    assert!(printed(home.path(), &["transcript"])?.is_empty());
    assert!(!home.path().join(".local/state/avatar").exists());
    Ok(())
}

#[test]
fn a_named_line_in_a_meeting_carries_every_field() -> TestResult {
    let home = seeded_home()?;
    let lines = printed(home.path(), &["transcript", "--limit", "5"])?;
    assert_eq!(lines[0]["speaker"], "Lucas");
    assert_eq!(lines[0]["speaker_source"], "voice");
    assert_eq!(lines[0]["meeting"], 1);
    Ok(())
}

#[test]
fn lines_come_oldest_first_with_utc_times_and_only_the_fields_they_have() -> TestResult {
    let home = seeded_home()?;
    let lines = printed(home.path(), &["transcript", "--limit", "5"])?;
    assert_eq!(lines[0]["started_at"], "2023-11-14T22:13:30.000Z");
    assert_eq!(lines[1].as_object().map(serde_json::Map::len), Some(5));
    Ok(())
}

#[test]
fn a_state_home_overrides_the_default_location() -> TestResult {
    let home = tempdir()?;
    seed(&home.path().join("elsewhere/avatar/transcript.sqlite"))?;
    let output = Command::new(env!("CARGO_BIN_EXE_avatar"))
        .arg("transcript")
        .env_clear()
        .env("HOME", home.path())
        .env("XDG_STATE_HOME", home.path().join("elsewhere"))
        .output()?;
    assert_eq!(String::from_utf8(output.stdout)?.lines().count(), 2);
    Ok(())
}
