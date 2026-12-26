use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::{ArchiveReader, Attribution, Capture, MeetingRecorder};
use avatar_transcript::archive::query::Query;
use avatar_transcript::archive::utterance::{HeardUtterance, KeptUtterance, Voice, VoiceKind};
use rusqlite::{Result, Row, params};

use super::{SqliteArchive, failure, sql};

impl SqliteArchive {
    fn select_after(&self, after_id: i64, since: f64, until: f64) -> Result<Vec<KeptUtterance>> {
        let mut statement = self.connection.prepare_cached(sql::UTTERANCES_AFTER)?;
        let rows = statement.query_map(params![after_id, since, until], to_kept)?;
        rows.collect()
    }
}

impl MeetingRecorder for SqliteArchive {
    fn open_meeting(&self, started_at: f64, title: Option<&str>) -> ArchiveResult<i64> {
        let params = params![started_at, title];
        self.connection
            .execute(sql::OPEN_MEETING, params)
            .map(|_| self.connection.last_insert_rowid())
            .map_err(failure)
    }

    fn named_lines(&self, meeting_id: i64) -> ArchiveResult<Vec<Line>> {
        self.lines(&Query::of_meeting(meeting_id))
    }

    fn keep_final_lines(&self, meeting_id: i64, lines: &[Line]) -> ArchiveResult<()> {
        self.replace_final_lines(meeting_id, lines).map_err(failure)
    }

    fn record_application(&self, meeting_id: i64, application: &str) -> ArchiveResult<()> {
        let params = params![meeting_id, application];
        let recorded = self.connection.execute(sql::RECORD_APPLICATION, params);
        recorded.map(drop).map_err(failure)
    }

    fn move_heard_until(&self, meeting_id: i64, heard_until: f64) -> ArchiveResult<()> {
        let params = params![meeting_id, heard_until];
        let moved = self.connection.execute(sql::MOVE_HEARD_UNTIL, params);
        moved.map(drop).map_err(failure)
    }

    fn attribute(&self, attribution: &Attribution) -> ArchiveResult<()> {
        let Attribution {
            utterance_id,
            speaker,
            audience,
        } = attribution;
        let params = params![utterance_id, speaker, audience];
        self.connection
            .execute(sql::ATTRIBUTE, params)
            .map(drop)
            .map_err(failure)
    }

    fn record_capture(&self, capture: &Capture) -> ArchiveResult<()> {
        let params = params![
            capture.meeting_id,
            capture.taken_at,
            capture.file,
            capture.presenter
        ];
        self.connection
            .execute(sql::RECORD_CAPTURE, params)
            .map(drop)
            .map_err(failure)
    }

    fn utterances_after(
        &self,
        after_id: i64,
        since: f64,
        until: f64,
    ) -> ArchiveResult<Vec<KeptUtterance>> {
        self.select_after(after_id, since, until).map_err(failure)
    }
}

fn to_kept(row: &Row) -> Result<KeptUtterance> {
    Ok(KeptUtterance {
        id: row.get("id")?,
        heard: to_heard(row)?,
    })
}

fn to_heard(row: &Row) -> Result<HeardUtterance> {
    Ok(HeardUtterance {
        started_at: row.get("started_at")?,
        ended_at: row.get("ended_at")?,
        source: row.get("source")?,
        text: row.get("text")?,
        voice: to_voice(row.get("voice")?, row.get("voice_kind")?),
    })
}

fn to_voice(label: Option<String>, kind: Option<String>) -> Option<Voice> {
    let kind = VoiceKind::from_name(&kind?)?;
    Some(Voice {
        label: label?,
        kind,
    })
}
