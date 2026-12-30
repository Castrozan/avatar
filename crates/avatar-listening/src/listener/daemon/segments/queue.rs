use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, SyncSender, TrySendError, sync_channel};
use std::time::Duration;

use super::pending::PendingWork;
use crate::listener::capture::{HeardMoments, Ignored, SegmentDesk};
use crate::listener::diagnostics::Diagnostics;
use crate::numeric::count_as_f64;
use crate::speech_segmenter::FRAME_SECONDS;

pub const PENDING_SEGMENT_LIMIT: usize = 16;

#[derive(Debug, Clone, PartialEq)]
pub struct QueuedSegment {
    pub source: String,
    pub speaker: Option<String>,
    pub audio: Vec<u8>,
    pub turn_finished: bool,
    pub heard: HeardMoments,
}

pub trait SegmentSource {
    fn next(&mut self, timeout_seconds: f64) -> Result<QueuedSegment, RecvTimeoutError>;
}

impl SegmentSource for Receiver<QueuedSegment> {
    fn next(&mut self, timeout_seconds: f64) -> Result<QueuedSegment, RecvTimeoutError> {
        self.recv_timeout(Duration::from_secs_f64(timeout_seconds))
    }
}

pub struct QueueDesk<Work, Notes> {
    sender: SyncSender<QueuedSegment>,
    speaker: Option<String>,
    pending: Arc<Work>,
    notes: Notes,
}

impl<Work, Notes: Clone> Clone for QueueDesk<Work, Notes> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
            speaker: self.speaker.clone(),
            pending: Arc::clone(&self.pending),
            notes: self.notes.clone(),
        }
    }
}

#[must_use]
pub fn segment_queue<Work, Notes>(
    pending: Arc<Work>,
    notes: Notes,
) -> (QueueDesk<Work, Notes>, Receiver<QueuedSegment>) {
    let (sender, receiver) = sync_channel(PENDING_SEGMENT_LIMIT);
    (
        QueueDesk {
            sender,
            speaker: None,
            pending,
            notes,
        },
        receiver,
    )
}

impl<Work: PendingWork, Notes: Diagnostics> SegmentDesk for QueueDesk<Work, Notes> {
    fn begin_pending(&mut self) {
        self.pending.begin();
    }

    fn finish_pending(&mut self) {
        self.pending.finish();
    }

    fn enqueue(
        &mut self,
        source: &str,
        segment: Vec<u8>,
        finished: bool,
        heard: HeardMoments,
    ) -> bool {
        let queued = QueuedSegment {
            source: source.to_owned(),
            speaker: self.speaker.clone(),
            audio: segment,
            turn_finished: finished,
            heard,
        };
        let sent = self.sender.try_send(queued);
        let accepted = sent.is_ok();
        (matches!(sent, Err(TrySendError::Full(_)))).then(|| self.announce_backlog(source));
        accepted
    }

    fn ignore(&mut self, source: &str, ignored: Ignored) {
        let seconds = count_as_f64(ignored.frames) * FRAME_SECONDS;
        let closest = ignored
            .closest
            .map_or_else(|| "none".to_owned(), |closest| format!("{closest:.2}"));
        self.notes.note(&format!(
            "Ignored {seconds:.1} s of {source} speech: closest enrolled voice {closest}, needs {:.2}",
            ignored.needed
        ));
    }
}

impl<Work, Notes> QueueDesk<Work, Notes> {
    #[must_use]
    pub fn spoken_by(self, name: &str) -> Self {
        Self {
            speaker: Some(name.to_owned()),
            ..self
        }
    }
}

impl<Work, Notes: Diagnostics> QueueDesk<Work, Notes> {
    fn announce_backlog(&mut self, source: &str) {
        let line = format!("Dropped a {source} segment: transcription is behind");
        self.notes.note(&line);
    }
}
