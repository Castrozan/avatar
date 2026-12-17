use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::{Line, Meeting, SpeakerSource};
use avatar_transcript::archive::ports::{ArchiveReader, Capture};
use avatar_transcript::archive::query::{MeetingChoice, Query};
use rusqlite::types::ToSql;
use rusqlite::{Result, Row, Statement};

use super::searching::match_expression;
use super::{SqliteArchive, failure, lines_sql, sql};

impl SqliteArchive {
    fn read_lines(&self, query: &Query) -> Result<Vec<Line>> {
        let mut statement = self.connection.prepare_cached(lines_sql::LINES)?;
        bind_all(&mut statement, query)?;
        let mut lines = statement
            .raw_query()
            .mapped(to_line)
            .collect::<Result<Vec<_>>>()?;
        lines.reverse();
        Ok(lines)
    }

    fn read_meetings(&self, limit: usize) -> Result<Vec<Meeting>> {
        let mut statement = self.connection.prepare_cached(sql::MEETINGS)?;
        let rows = statement.query_map([row_limit(limit)], to_meeting)?;
        rows.collect()
    }

    fn read_captures(&self, meeting_id: i64) -> Result<Vec<Capture>> {
        let mut statement = self.connection.prepare_cached(sql::CAPTURES)?;
        let rows = statement.query_map([meeting_id], to_capture)?;
        rows.collect()
    }
}

impl ArchiveReader for SqliteArchive {
    fn lines(&self, query: &Query) -> ArchiveResult<Vec<Line>> {
        self.read_lines(query).map_err(failure)
    }

    fn meetings(&self, limit: usize) -> ArchiveResult<Vec<Meeting>> {
        self.read_meetings(limit).map_err(failure)
    }

    fn captures(&self, meeting_id: i64) -> ArchiveResult<Vec<Capture>> {
        self.read_captures(meeting_id).map_err(failure)
    }
}

fn bind_all(statement: &mut Statement, query: &Query) -> Result<()> {
    bind_window(statement, query)?;
    bind_filters(statement, query)
}

fn bind_window(statement: &mut Statement, query: &Query) -> Result<()> {
    bind(statement, ":since", query.since)?;
    bind(statement, ":until", query.until)?;
    bind(statement, ":choose", query.meeting.is_some())?;
    bind(statement, ":meeting", explicit_meeting(query.meeting))?;
    bind(statement, ":limit", row_limit(query.limit))
}

fn bind_filters(statement: &mut Statement, query: &Query) -> Result<()> {
    let search = match_expression(query.search.as_deref());
    bind(statement, ":speaker", query.speaker.as_deref())?;
    bind(statement, ":source", query.source.as_deref())?;
    bind(statement, ":search", search)
}

fn bind(statement: &mut Statement, name: &str, value: impl ToSql) -> Result<()> {
    let index = statement
        .parameter_index(name)?
        .ok_or_else(|| rusqlite::Error::InvalidParameterName(name.to_owned()))?;
    statement.raw_bind_parameter(index, value)
}

fn explicit_meeting(choice: Option<MeetingChoice>) -> Option<i64> {
    match choice {
        Some(MeetingChoice::Id(id)) => Some(id),
        _ => None,
    }
}

fn row_limit(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

fn to_line(row: &Row) -> Result<Line> {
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

fn to_meeting(row: &Row) -> Result<Meeting> {
    Ok(Meeting {
        id: row.get("id")?,
        started_at: row.get("started_at")?,
        heard_until: row.get("heard_until")?,
        title: row.get("title")?,
        application: row.get("application")?,
    })
}

fn to_capture(row: &Row) -> Result<Capture> {
    Ok(Capture {
        meeting_id: row.get("meeting_id")?,
        taken_at: row.get("taken_at")?,
        file: row.get("file")?,
        presenter: row.get("presenter")?,
    })
}
