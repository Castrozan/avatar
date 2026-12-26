use super::super::attribution::CaptionMatcher;
use super::super::audience::Audience;
use super::super::call::CallWatch;
use super::super::screen::ScreenWatch;
use avatar_transcript::archive::utterance::KeptUtterance;

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub poll_seconds: f64,
    pub title: Option<String>,
    pub language: Option<String>,
    pub local_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    CallEnded,
    Stopped,
    ListeningStopped,
}

impl Ending {
    #[must_use]
    pub fn reason(self) -> &'static str {
        match self {
            Self::CallEnded => "call_ended",
            Self::Stopped => "stopped",
            Self::ListeningStopped => "listening_stopped",
        }
    }
}

#[derive(Default)]
pub(super) struct Recorder {
    pub(super) meeting: i64,
    pub(super) started_at: f64,
    pub(super) matcher: CaptionMatcher,
    pub(super) audience: Audience,
    pub(super) call: CallWatch,
    pub(super) screen: ScreenWatch,
    pub(super) pending: Vec<KeptUtterance>,
    pub(super) cursor: i64,
    pub(super) seen: usize,
    pub(super) heard_until: f64,
    pub(super) attached: bool,
    pub(super) captions_off: bool,
}

pub struct Recorded {
    pub(super) recorder: Recorder,
    pub ending: Result<Ending, String>,
}

impl Recorder {
    pub(super) fn opened(meeting: i64, now: f64) -> Self {
        Self {
            meeting,
            started_at: now,
            heard_until: now,
            ..Self::default()
        }
    }
}
