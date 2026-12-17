mod concurrency;
mod majority;
mod meetings;
mod recorder;
mod search;
mod speaker_filter;
mod speakers;
mod storage;
mod window;

use std::error::Error;
use std::io;

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::{MeetingRecorder, UtteranceKeeper};
use avatar_transcript::archive::query::Query;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice, VoiceKind};
use tempfile::{TempDir, tempdir};

type Outcome = Result<(), Box<dyn Error>>;

fn open_temp() -> io::Result<(TempDir, SqliteArchive)> {
    let directory = tempdir()?;
    let path = directory.path().join("state").join("transcript.sqlite");
    let archive = SqliteArchive::open(&path)?;
    Ok((directory, archive))
}

fn heard(started_at: f64, text: &str) -> HeardUtterance {
    HeardUtterance {
        started_at,
        ended_at: started_at + 1.0,
        source: "room".to_owned(),
        text: text.to_owned(),
        voice: None,
    }
}

fn heard_by(started_at: f64, label: &str, kind: VoiceKind) -> HeardUtterance {
    let voice = Voice {
        label: label.to_owned(),
        kind,
    };
    HeardUtterance {
        voice: Some(voice),
        ..heard(started_at, "words")
    }
}

fn keep_at(archive: &SqliteArchive, seconds: &[f64]) -> ArchiveResult<Vec<i64>> {
    let kept = seconds
        .iter()
        .map(|second| archive.keep(&heard(*second, "words")));
    kept.collect()
}

fn cover(archive: &SqliteArchive, start: f64, end: f64) -> ArchiveResult<i64> {
    let meeting = archive.open_meeting(start, None, None)?;
    archive.move_heard_until(meeting, end)?;
    Ok(meeting)
}

fn everything() -> Query {
    Query::last(100_000)
}

fn texts(lines: &[Line]) -> Vec<&str> {
    lines.iter().map(|line| line.text.as_str()).collect()
}
