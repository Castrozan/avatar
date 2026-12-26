use super::error::ArchiveResult;
use super::line::{Line, Meeting};
use super::query::{MeetingChoice, Query};
use super::utterance::{HeardUtterance, KeptUtterance};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attribution {
    pub utterance_id: i64,
    pub speaker: Option<String>,
    pub audience: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Capture {
    pub meeting_id: i64,
    pub taken_at: f64,
    pub file: String,
    pub presenter: Option<String>,
}

pub trait UtteranceKeeper {
    fn keep(&self, utterance: &HeardUtterance) -> ArchiveResult<i64>;
}

pub trait MeetingRecorder {
    fn open_meeting(&self, started_at: f64, title: Option<&str>) -> ArchiveResult<i64>;
    fn record_application(&self, meeting_id: i64, application: &str) -> ArchiveResult<()>;
    fn move_heard_until(&self, meeting_id: i64, heard_until: f64) -> ArchiveResult<()>;
    fn attribute(&self, attribution: &Attribution) -> ArchiveResult<()>;
    fn record_capture(&self, capture: &Capture) -> ArchiveResult<()>;
    fn named_lines(&self, meeting_id: i64) -> ArchiveResult<Vec<Line>>;
    fn keep_final_lines(&self, meeting_id: i64, lines: &[Line]) -> ArchiveResult<()>;
    fn utterances_after(
        &self,
        after_id: i64,
        since: f64,
        until: f64,
    ) -> ArchiveResult<Vec<KeptUtterance>>;
}

pub trait ArchiveReader {
    fn lines(&self, query: &Query) -> ArchiveResult<Vec<Line>>;
    fn meetings(&self, limit: usize) -> ArchiveResult<Vec<Meeting>>;
    fn captures(&self, meeting_id: i64) -> ArchiveResult<Vec<Capture>>;
    fn final_lines(&self, meeting: MeetingChoice) -> ArchiveResult<Vec<Line>>;
}
