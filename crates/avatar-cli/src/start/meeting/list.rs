use std::cmp::Ordering;
use std::io::{self, Write};
use std::time::Duration;

use avatar_adapters::archive::{SqliteArchive, default_path};
use avatar_transcript::archive::line::Meeting;
use avatar_transcript::archive::ports::{ArchiveReader, Capture};
use jiff::Timestamp;
use serde_json::{Map, Value, json};

pub(super) fn print_meetings(limit: usize) -> Result<(), String> {
    let archive = SqliteArchive::open(&default_path()).map_err(|failure| failure.to_string())?;
    let mut meetings = archive
        .meetings(limit)
        .map_err(|failure| failure.to_string())?;
    meetings.sort_by(newest_first);
    let mut output = io::stdout();
    meetings
        .iter()
        .try_for_each(|meeting| print_meeting(&archive, meeting, &mut output))
}

fn print_meeting(
    archive: &SqliteArchive,
    meeting: &Meeting,
    output: &mut impl Write,
) -> Result<(), String> {
    let captures = archive
        .captures(meeting.id)
        .map_err(|failure| failure.to_string())?;
    writeln!(output, "{}", line_of(meeting, &captures)).map_err(|failure| failure.to_string())
}

fn newest_first(left: &Meeting, right: &Meeting) -> Ordering {
    let by_start = right.started_at.total_cmp(&left.started_at);
    by_start.then(right.id.cmp(&left.id))
}

fn started_seconds(seconds: f64) -> u64 {
    Duration::try_from_secs_f64(seconds).map_or(0, |elapsed| elapsed.as_secs())
}

fn line_of(meeting: &Meeting, captures: &[Capture]) -> Value {
    let mut line = Map::new();
    line.insert("id".into(), json!(meeting.id));
    line.insert("started_at".into(), json!(rfc3339(meeting.started_at)));
    line.insert("heard_until".into(), json!(rfc3339(meeting.heard_until)));
    line.extend(named("title", meeting.title.as_ref()));
    line.extend(named("application", meeting.application.as_ref()));
    line.insert("captures".into(), captures.iter().map(capture_of).collect());
    Value::Object(line)
}

fn capture_of(capture: &Capture) -> Value {
    let mut entry = Map::new();
    entry.insert("taken_at".into(), json!(rfc3339(capture.taken_at)));
    entry.insert("file".into(), json!(capture.file));
    entry.extend(named("presenter", capture.presenter.as_ref()));
    Value::Object(entry)
}

fn named(name: &str, value: Option<&String>) -> Option<(String, Value)> {
    value.map(|text| (name.to_owned(), json!(text)))
}

fn rfc3339(seconds: f64) -> Option<String> {
    let whole = i64::try_from(started_seconds(seconds)).ok()?;
    Timestamp::from_second(whole)
        .ok()
        .map(|time| time.to_string())
}
