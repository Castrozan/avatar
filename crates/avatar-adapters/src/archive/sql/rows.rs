use avatar_transcript::archive::line::{Line, SpeakerSource};
use avatar_transcript::archive::query::MeetingChoice;
use rusqlite::{Result, Row};

pub(in crate::archive) fn explicit_meeting(choice: Option<MeetingChoice>) -> Option<i64> {
    match choice {
        Some(MeetingChoice::Id(id)) => Some(id),
        _ => None,
    }
}

pub(in crate::archive) fn row_limit(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

pub(in crate::archive) fn to_line(row: &Row) -> Result<Line> {
    Ok(Line {
        id: row.get("id")?,
        started_at: row.get("started_at")?,
        ended_at: row.get("ended_at")?,
        source: row.get("source")?,
        text: row.get("text")?,
        ..named_line(row)?
    })
}

fn named_line(row: &Row) -> Result<Line> {
    let source: Option<String> = row.get("speaker_source")?;
    Ok(Line {
        speaker: row.get("speaker")?,
        speaker_source: source.and_then(|name| SpeakerSource::from_name(&name)),
        audience: row.get("audience")?,
        meeting: row.get("meeting")?,
        ..Line::default()
    })
}
