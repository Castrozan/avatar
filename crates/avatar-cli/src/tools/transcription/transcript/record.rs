use std::io;

use avatar_transcript::archive::line::{Line, SpeakerSource};
use jiff::{SignedDuration, Timestamp};
use serde::Serialize;

#[derive(Default, Serialize)]
struct LineRecord<'line> {
    id: i64,
    started_at: String,
    ended_at: String,
    source: &'line str,
    text: &'line str,
    #[serde(skip_serializing_if = "Option::is_none")]
    speaker: Option<&'line str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    speaker_source: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    audience: Option<&'line str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    meeting: Option<i64>,
}

pub(super) fn render(line: &Line) -> io::Result<String> {
    let record = LineRecord {
        id: line.id,
        started_at: utc(line.started_at)?,
        ended_at: utc(line.ended_at)?,
        source: &line.source,
        text: &line.text,
        ..optional_fields(line)
    };
    serde_json::to_string(&record).map_err(io::Error::other)
}

fn optional_fields(line: &Line) -> LineRecord<'_> {
    LineRecord {
        speaker: line.speaker.as_deref(),
        speaker_source: line.speaker_source.map(SpeakerSource::name),
        audience: line.audience.as_deref(),
        meeting: line.meeting,
        ..LineRecord::default()
    }
}

pub(super) fn utc(unix_seconds: f64) -> io::Result<String> {
    let duration = SignedDuration::try_from_secs_f64(unix_seconds).map_err(io::Error::other)?;
    let moment = Timestamp::from_duration(duration).map_err(io::Error::other)?;
    Ok(moment.strftime("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
}
