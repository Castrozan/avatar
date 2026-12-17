use std::thread;
use std::time::{Duration, Instant};

use rusqlite::functions::FunctionFlags;
use rusqlite::{Connection, ErrorCode, Result, Transaction, TransactionBehavior};

use super::sql::SCHEMA;

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const BUSY_RETRY_PAUSE: Duration = Duration::from_millis(10);
const SCHEMA_VERSION: i64 = 1;
const SYNCHRONOUS_AT_CHECKPOINT_ONLY: &str = "NORMAL";

pub(super) fn configure(connection: &Connection) -> Result<()> {
    connection.busy_timeout(BUSY_TIMEOUT)?;
    enter_wal_mode(connection)?;
    connection.pragma_update(None, "synchronous", SYNCHRONOUS_AT_CHECKPOINT_ONLY)?;
    create_schema(connection)?;
    register_casefold(connection)
}

fn enter_wal_mode(connection: &Connection) -> Result<()> {
    let deadline = Instant::now() + BUSY_TIMEOUT;
    let mut outcome = switch_to_wal(connection);
    while should_retry(&outcome, deadline) {
        thread::sleep(BUSY_RETRY_PAUSE);
        outcome = switch_to_wal(connection);
    }
    outcome
}

fn should_retry(outcome: &Result<()>, deadline: Instant) -> bool {
    let busy = outcome.as_ref().err().is_some_and(is_busy);
    busy && Instant::now() < deadline
}

fn switch_to_wal(connection: &Connection) -> Result<()> {
    let pragma = connection
        .pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get::<_, String>(0));
    pragma.map(drop)
}

fn is_busy(error: &rusqlite::Error) -> bool {
    error.sqlite_error_code() == Some(ErrorCode::DatabaseBusy)
}

fn create_schema(connection: &Connection) -> Result<()> {
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == SCHEMA_VERSION {
        return Ok(());
    }
    let creation = Transaction::new_unchecked(connection, TransactionBehavior::Immediate)?;
    creation.execute_batch(SCHEMA)?;
    creation.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    creation.commit()
}

fn register_casefold(connection: &Connection) -> Result<()> {
    connection.create_scalar_function(
        "casefold",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |context| {
            Ok(context
                .get::<Option<String>>(0)?
                .map(|text| text.to_lowercase()))
        },
    )
}
