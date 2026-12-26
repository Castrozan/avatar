use avatar_transcript::archive::line::Meeting;
use avatar_transcript::archive::ports::Capture;
use rusqlite::{Result, Row};

use super::sql::rows::row_limit;
use super::{SqliteArchive, sql};

impl SqliteArchive {
    pub(super) fn read_meetings(&self, limit: usize) -> Result<Vec<Meeting>> {
        let mut statement = self.connection.prepare_cached(sql::MEETINGS)?;
        let rows = statement.query_map([row_limit(limit)], to_meeting)?;
        rows.collect()
    }

    pub(super) fn read_captures(&self, meeting_id: i64) -> Result<Vec<Capture>> {
        let mut statement = self.connection.prepare_cached(sql::CAPTURES)?;
        let rows = statement.query_map([meeting_id], to_capture)?;
        rows.collect()
    }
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
