mod page;
mod record;

use super::attribution::Attribution;
use super::audience::Audience;
use super::call::CallWatch;
use super::digest::Digest;
use super::ports::Ports;
use super::screen::ScreenWatch;
use page::call_ended_on_the_page;
use record::{hear, write_digest};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub poll_seconds: f64,
    pub digest_seconds: f64,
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
struct Taker {
    attribution: Attribution,
    audience: Audience,
    call: CallWatch,
    screen: ScreenWatch,
    pending: Digest,
    cursor: i64,
    digests: usize,
    digest_started: f64,
    attached: bool,
    captions_off: bool,
}

pub fn take_notes(ports: &mut Ports, settings: Settings) -> Ending {
    let mut taker = Taker {
        digest_started: ports.pace.now(),
        ..Taker::default()
    };
    let mut steps = std::iter::repeat_with(|| step(&mut taker, ports, settings));
    let ending = steps.find_map(|ending| ending).unwrap_or(Ending::Stopped);
    finish(&mut taker, ports, ending);
    ending
}

fn step(taker: &mut Taker, ports: &mut Ports, settings: Settings) -> Option<Ending> {
    let now = ports.pace.now();
    if call_ended_on_the_page(taker, ports, now) {
        return Some(Ending::CallEnded);
    }
    hear(taker, ports);
    if !ports.hearing.listening() {
        return Some(Ending::ListeningStopped);
    }
    write_due_digest(taker, ports, settings, now);
    (!ports.pace.wait(settings.poll_seconds)).then_some(Ending::Stopped)
}

fn write_due_digest(taker: &mut Taker, ports: &mut Ports, settings: Settings, now: f64) {
    if now - taker.digest_started >= settings.digest_seconds {
        write_digest(taker, ports, now);
    }
}

fn finish(taker: &mut Taker, ports: &mut Ports, ending: Ending) {
    hear(taker, ports);
    let now = ports.pace.now();
    write_digest(taker, ports, now);
    let event = json!({"notes": "ended", "reason": ending.reason(), "digests": taker.digests});
    ports.notebook.announce(&event);
}
