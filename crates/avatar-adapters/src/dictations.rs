use std::path::PathBuf;
use std::time::Duration;

use avatar_wake::addressing::Dictation;
use rusqlite::{Connection, OpenFlags, Result, Row, params};

const HISTORY: &str = ".blood-hex/history.sqlite";
const BUSY_TIMEOUT: Duration = Duration::from_millis(200);
const FINISHED_BETWEEN: &str = "select created_ms / 1000.0, duration_ms / 1000.0, app_bundle, raw_text \
     from transcripts where created_ms > ?1 * 1000 and created_ms < ?2 * 1000 order by created_ms";

pub fn finished_between(since: f64, until: f64) -> Result<Vec<Dictation>> {
    let history = PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(HISTORY);
    if !history.exists() {
        return Ok(Vec::new());
    }
    let connection = Connection::open_with_flags(history, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    connection.busy_timeout(BUSY_TIMEOUT)?;
    let mut statement = connection.prepare(FINISHED_BETWEEN)?;
    statement
        .query_map(params![since, until], dictation)?
        .collect()
}

fn dictation(row: &Row) -> Result<Dictation> {
    let ended_at: f64 = row.get(0)?;
    let app: String = row.get(2)?;
    Ok(Dictation {
        started_at: ended_at - row.get::<_, f64>(1)?,
        ended_at,
        app: spoken_app(&app).to_owned(),
        text: row.get(3)?,
    })
}

fn spoken_app(app: &str) -> &str {
    match app {
        "com.superlogical.rex" | "Rex" => "the Rex terminal",
        "" => "another app",
        named => named,
    }
}
