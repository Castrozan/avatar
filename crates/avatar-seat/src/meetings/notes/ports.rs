use super::observation::PageObservation;
use serde_json::Value;
use std::io;

pub trait MeetingPage {
    fn observe(&mut self) -> Option<PageObservation>;
    fn capture_screen(&mut self) -> Option<Vec<u8>>;
}

pub trait Hearing {
    fn heard_since(&mut self, sequence: i64) -> Vec<Value>;
    fn listening(&mut self) -> bool;
}

pub trait Notebook {
    fn save_capture(&mut self, time: f64, image: &[u8]) -> io::Result<String>;
    fn write_digest(&mut self, number: usize, lines: &[Value]) -> io::Result<String>;
    fn announce(&mut self, event: &Value);
}

pub trait Pace {
    fn now(&mut self) -> f64;
    fn wait(&mut self, seconds: f64) -> bool;
}

pub struct Ports<'ports> {
    pub page: &'ports mut dyn MeetingPage,
    pub hearing: &'ports mut dyn Hearing,
    pub notebook: &'ports mut dyn Notebook,
    pub pace: &'ports mut dyn Pace,
}
