pub(super) mod lines;
pub(super) mod rows;

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS utterances(
    id INTEGER PRIMARY KEY,
    started_at REAL NOT NULL,
    ended_at REAL NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    voice TEXT,
    voice_kind TEXT);
CREATE INDEX IF NOT EXISTS utterances_by_start ON utterances(started_at);
CREATE VIRTUAL TABLE IF NOT EXISTS utterance_search USING fts5(
    text, content='utterances', content_rowid='id', tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER IF NOT EXISTS utterances_indexed AFTER INSERT ON utterances BEGIN
    INSERT INTO utterance_search(rowid, text) VALUES (new.id, new.text);
END;
CREATE TABLE IF NOT EXISTS meetings(
    id INTEGER PRIMARY KEY,
    started_at REAL NOT NULL,
    heard_until REAL NOT NULL,
    title TEXT,
    application TEXT);
CREATE TABLE IF NOT EXISTS attributions(
    utterance_id INTEGER PRIMARY KEY REFERENCES utterances(id),
    speaker TEXT,
    audience TEXT);
CREATE TABLE IF NOT EXISTS captures(
    id INTEGER PRIMARY KEY,
    meeting_id INTEGER NOT NULL REFERENCES meetings(id),
    taken_at REAL NOT NULL,
    file TEXT NOT NULL,
    presenter TEXT);
CREATE TABLE IF NOT EXISTS final_lines(
    id INTEGER PRIMARY KEY,
    meeting INTEGER NOT NULL REFERENCES meetings(id),
    started_at REAL NOT NULL,
    ended_at REAL NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    speaker TEXT,
    speaker_source TEXT,
    audience TEXT);
";

pub(super) const INSERT_UTTERANCE: &str = "
INSERT INTO utterances(started_at, ended_at, source, text, voice, voice_kind)
VALUES (?1, ?2, ?3, ?4, ?5, ?6)";

pub(super) const OPEN_MEETING: &str = "
INSERT INTO meetings(started_at, heard_until, title) VALUES (?1, ?1, ?2)";

pub(super) const RECORD_APPLICATION: &str = "UPDATE meetings SET application = ?2 WHERE id = ?1";

pub(super) const MOVE_HEARD_UNTIL: &str = "UPDATE meetings SET heard_until = ?2 WHERE id = ?1";

pub(super) const ATTRIBUTE: &str = "
INSERT INTO attributions(utterance_id, speaker, audience) VALUES (?1, ?2, ?3)
ON CONFLICT(utterance_id) DO UPDATE SET speaker = excluded.speaker, audience = excluded.audience";

pub(super) const RECORD_CAPTURE: &str = "
INSERT INTO captures(meeting_id, taken_at, file, presenter) VALUES (?1, ?2, ?3, ?4)";

pub(super) const UTTERANCES_AFTER: &str = "
SELECT id, started_at, ended_at, source, text, voice, voice_kind FROM utterances
WHERE id > ?1 AND started_at BETWEEN ?2 AND ?3 ORDER BY id";

pub(super) const MEETINGS: &str = "
SELECT id, started_at, heard_until, title, application FROM (
    SELECT * FROM meetings ORDER BY started_at DESC, id DESC LIMIT ?1)
ORDER BY started_at, id";

pub(super) const CAPTURES: &str = "
SELECT meeting_id, taken_at, file, presenter FROM captures
WHERE meeting_id = ?1 ORDER BY taken_at, id";
