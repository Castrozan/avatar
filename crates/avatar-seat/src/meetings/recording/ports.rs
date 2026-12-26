use super::observation::PageObservation;
use avatar_transcript::archive::ports::MeetingRecorder;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice};
use serde_json::Value;
use std::io;

pub trait MeetingPage {
    fn connect(&mut self, pace: &mut dyn Pace);
    fn observe(&mut self) -> Option<PageObservation>;
    fn capture_screen(&mut self) -> Option<Vec<u8>>;
    fn application(&self) -> Option<&'static str>;
    fn unavailable_reason(&self) -> Option<String>;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listening {
    Started,
    Adopted,
}

pub trait CallRoom {
    fn begin(&mut self, language: Option<&str>, local_only: bool) -> Result<Listening, String>;
    fn end(&mut self) -> Result<(), String>;
    fn hears_the_call(&mut self) -> bool;
}

pub trait CaptureShelf {
    fn save_capture(&mut self, meeting: i64, time: f64, image: &[u8]) -> io::Result<String>;
}

pub trait Announcer {
    fn announce(&mut self, event: &Value);
}

pub trait FinalTranscriber {
    fn transcribe(&mut self, since: f64, until: f64) -> Result<Vec<HeardUtterance>, String>;
    fn voice_in(&mut self, turn: &HeardUtterance) -> Option<Voice>;
}

pub trait Pace {
    fn now(&mut self) -> f64;
    fn wait(&mut self, seconds: f64) -> bool;
}

pub struct Ports<'ports> {
    pub page: &'ports mut dyn MeetingPage,
    pub room: &'ports mut dyn CallRoom,
    pub archive: &'ports dyn MeetingRecorder,
    pub shelf: &'ports mut dyn CaptureShelf,
    pub announcer: &'ports mut dyn Announcer,
    pub pace: &'ports mut dyn Pace,
    pub final_transcriber: &'ports mut dyn FinalTranscriber,
}
