use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::{Line, Meeting};
use avatar_transcript::archive::ports::{ArchiveReader, Capture};
use avatar_transcript::archive::query::{MeetingChoice, Query};
use rusqlite::types::ToSql;
use rusqlite::{Result, Statement};

const UNLIMITED_ROWS: i64 = -1;

use super::searching::match_expression;
use super::sql::rows::{explicit_meeting, row_limit, to_line};
use super::{SqliteArchive, failure, sql};

impl SqliteArchive {
    fn read_lines(&self, query: &Query) -> Result<Vec<Line>> {
        let mut statement = self.connection.prepare_cached(sql::lines::LINES)?;
        bind_all(&mut statement, query)?;
        let mut lines = statement
            .raw_query()
            .mapped(to_line)
            .collect::<Result<Vec<_>>>()?;
        lines.reverse();
        Ok(lines)
    }
}

impl ArchiveReader for SqliteArchive {
    fn lines(&self, query: &Query) -> ArchiveResult<Vec<Line>> {
        self.read_lines(query).map_err(failure)
    }

    fn final_lines(&self, meeting: MeetingChoice) -> ArchiveResult<Vec<Line>> {
        self.read_final_lines(meeting).map_err(failure)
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
    bind(statement, ":limit", line_limit(query.limit))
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

fn line_limit(limit: Option<usize>) -> i64 {
    limit.map_or(UNLIMITED_ROWS, row_limit)
}
