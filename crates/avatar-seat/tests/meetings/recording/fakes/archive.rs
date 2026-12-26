use super::Trace;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::{Attribution, Capture, MeetingRecorder};
use avatar_transcript::archive::utterance::KeptUtterance;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

const MEETING: i64 = 7;

pub(in crate::recording) struct OpenedMeeting {
    pub(in crate::recording) started_at: f64,
    pub(in crate::recording) title: Option<String>,
}

pub(in crate::recording) struct MemoryArchive {
    pub(in crate::recording) clock: Rc<Cell<f64>>,
    pub(in crate::recording) utterances: Vec<KeptUtterance>,
    pub(in crate::recording) opened: RefCell<Vec<OpenedMeeting>>,
    pub(in crate::recording) attributions: RefCell<Vec<(Attribution, f64)>>,
    pub(in crate::recording) heard_until: RefCell<Vec<f64>>,
    pub(in crate::recording) captures: RefCell<Vec<Capture>>,
    pub(in crate::recording) final_lines: RefCell<Vec<Line>>,
    pub(in crate::recording) trace: Trace,
}

impl MemoryArchive {
    pub(in crate::recording) fn new(
        clock: &Rc<Cell<f64>>,
        utterances: Vec<KeptUtterance>,
        trace: &Trace,
    ) -> Self {
        Self {
            clock: Rc::clone(clock),
            utterances,
            opened: RefCell::default(),
            attributions: RefCell::default(),
            heard_until: RefCell::default(),
            captures: RefCell::default(),
            final_lines: RefCell::default(),
            trace: Rc::clone(trace),
        }
    }
}

impl MeetingRecorder for MemoryArchive {
    fn open_meeting(&self, started_at: f64, title: Option<&str>) -> ArchiveResult<i64> {
        let title = title.map(str::to_owned);
        self.trace.borrow_mut().push("open".to_owned());
        self.opened
            .borrow_mut()
            .push(OpenedMeeting { started_at, title });
        Ok(MEETING)
    }

    fn keep_final_lines(&self, _meeting_id: i64, lines: &[Line]) -> ArchiveResult<()> {
        self.final_lines.borrow_mut().extend_from_slice(lines);
        Ok(())
    }

    fn record_application(&self, _meeting_id: i64, application: &str) -> ArchiveResult<()> {
        let recorded = format!("application {application}");
        self.trace.borrow_mut().push(recorded);
        Ok(())
    }

    fn move_heard_until(&self, _meeting_id: i64, heard_until: f64) -> ArchiveResult<()> {
        self.heard_until.borrow_mut().push(heard_until);
        Ok(())
    }

    fn attribute(&self, attribution: &Attribution) -> ArchiveResult<()> {
        let written = (attribution.clone(), self.clock.get());
        self.attributions.borrow_mut().push(written);
        Ok(())
    }

    fn record_capture(&self, capture: &Capture) -> ArchiveResult<()> {
        self.captures.borrow_mut().push(capture.clone());
        Ok(())
    }

    fn utterances_after(
        &self,
        after_id: i64,
        since: f64,
        until: f64,
    ) -> ArchiveResult<Vec<KeptUtterance>> {
        let kept = self.utterances.iter();
        let inserted = kept.filter(|kept| kept.heard.ended_at <= self.clock.get());
        let within = inserted.filter(|kept| (since..=until).contains(&kept.heard.started_at));
        Ok(within.filter(|kept| kept.id > after_id).cloned().collect())
    }
}
