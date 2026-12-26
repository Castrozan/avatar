use super::Trace;
use avatar_seat::meetings::recording::observation::PageObservation;
use avatar_seat::meetings::recording::ports::{CallRoom, Listening, MeetingPage, Pace};
use std::collections::VecDeque;

pub(in crate::recording) struct ScriptedPage {
    pub(in crate::recording) observations: VecDeque<Option<PageObservation>>,
    pub(in crate::recording) image: Vec<u8>,
    pub(in crate::recording) application: Option<&'static str>,
    pub(in crate::recording) connecting: Option<f64>,
    pub(in crate::recording) trace: Trace,
}

impl ScriptedPage {
    pub(in crate::recording) fn new(
        observations: Vec<Option<PageObservation>>,
        application: Option<&'static str>,
    ) -> Self {
        Self {
            observations: observations.into(),
            image: vec![1, 2, 3],
            application,
            connecting: None,
            trace: Trace::default(),
        }
    }
}

impl MeetingPage for ScriptedPage {
    fn connect(&mut self, pace: &mut dyn Pace) {
        self.trace.borrow_mut().push("connect".to_owned());
        let connected = self.connecting.is_none_or(|seconds| pace.wait(seconds));
        self.application = self.application.filter(|_| connected);
    }

    fn observe(&mut self) -> Option<PageObservation> {
        self.observations.pop_front().flatten()
    }

    fn capture_screen(&mut self) -> Option<Vec<u8>> {
        Some(self.image.clone())
    }

    fn application(&self) -> Option<&'static str> {
        self.application
    }

    fn unavailable_reason(&self) -> Option<String> {
        self.application.is_none().then(|| "no browser".to_owned())
    }
}

pub(in crate::recording) struct ScriptedRoom {
    pub(in crate::recording) listening: Listening,
    pub(in crate::recording) hears_for: usize,
    pub(in crate::recording) ended: usize,
}

impl ScriptedRoom {
    pub(in crate::recording) const fn new(listening: Listening, hears_for: usize) -> Self {
        Self {
            listening,
            hears_for,
            ended: 0,
        }
    }
}

impl CallRoom for ScriptedRoom {
    fn begin(&mut self, _language: Option<&str>, _local_only: bool) -> Result<Listening, String> {
        Ok(self.listening)
    }

    fn end(&mut self) -> Result<(), String> {
        self.ended += 1;
        Ok(())
    }

    fn hears_the_call(&mut self) -> bool {
        self.hears_for = self.hears_for.saturating_sub(1);
        self.hears_for > 0
    }
}
