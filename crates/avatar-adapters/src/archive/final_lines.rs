use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::query::MeetingChoice;
use rusqlite::{Result, Transaction, params};

use super::SqliteArchive;
use super::sql::rows::{explicit_meeting, to_line};

const CLEAR: &str = "DELETE FROM final_lines WHERE meeting = ?1";
const INSERT: &str = "
INSERT INTO final_lines(
    meeting, started_at, ended_at, source, text, speaker, audience)
VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
const SELECT: &str = "
SELECT id, started_at, ended_at, source, text, speaker, audience, meeting,
    CASE WHEN speaker IS NOT NULL THEN 'captions' END AS speaker_source
FROM final_lines
WHERE meeting = COALESCE(
    ?1, (SELECT id FROM meetings ORDER BY started_at DESC, id DESC LIMIT 1))
ORDER BY started_at, id";

fn insert(transaction: &Transaction, meeting_id: i64, line: &Line) -> Result<()> {
    let values = params![
        meeting_id,
        line.started_at,
        line.ended_at,
        line.source,
        line.text,
        line.speaker,
        line.audience,
    ];
    transaction.execute(INSERT, values).map(drop)
}

impl SqliteArchive {
    pub(super) fn replace_final_lines(&self, meeting_id: i64, lines: &[Line]) -> Result<()> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(CLEAR, [meeting_id])?;
        lines
            .iter()
            .try_for_each(|line| insert(&transaction, meeting_id, line))?;
        transaction.commit()
    }

    pub(super) fn read_final_lines(&self, meeting: MeetingChoice) -> Result<Vec<Line>> {
        let mut statement = self.connection.prepare_cached(SELECT)?;
        let rows = statement.query_map([explicit_meeting(Some(meeting))], to_line)?;
        rows.collect()
    }
}
