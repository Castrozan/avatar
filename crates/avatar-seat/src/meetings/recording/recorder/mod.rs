mod page;
mod state;
mod utterances;

use super::ports::{Listening, Ports};
use page::{connect_page, watch_page};
use serde_json::json;
use state::Recorder;
pub use state::{Ending, Settings};
use utterances::{attribute_pending, hear, move_heard_until, read};

const NOTICE: &str = "ElevenLabs transcribes this call in the cloud: tell the people in it.";

pub fn record_meeting(ports: &mut Ports, settings: &Settings) -> Result<Ending, String> {
    let listening = ports.room.begin(settings.language.as_deref())?;
    let mut recorder = match open(ports, settings) {
        Ok(recorder) => recorder,
        Err(failure) => return release(ports, listening).and(Err(failure)),
    };
    connect_page(&recorder, ports);
    let ending = follow(&mut recorder, ports, settings);
    let released = release(ports, listening);
    finish(&mut recorder, ports, ending);
    released.map(|()| ending)
}

fn open(ports: &mut Ports, settings: &Settings) -> Result<Recorder, String> {
    let now = ports.pace.now();
    let opened = ports.archive.open_meeting(now, settings.title.as_deref());
    let meeting = opened.map_err(|failure| failure.to_string())?;
    let started = json!({"meeting": "started", "id": meeting, "notice": NOTICE});
    ports.announcer.announce(&started);
    Ok(Recorder::opened(meeting, now))
}

fn release(ports: &mut Ports, listening: Listening) -> Result<(), String> {
    match listening {
        Listening::Started => ports.room.end(),
        Listening::Adopted => Ok(()),
    }
}

fn follow(recorder: &mut Recorder, ports: &mut Ports, settings: &Settings) -> Ending {
    let mut steps = std::iter::repeat_with(|| step(recorder, ports, settings));
    steps.find_map(|ending| ending).unwrap_or(Ending::Stopped)
}

fn step(recorder: &mut Recorder, ports: &mut Ports, settings: &Settings) -> Option<Ending> {
    let now = ports.pace.now();
    if watch_page(recorder, ports, now) {
        return Some(Ending::CallEnded);
    }
    hear(recorder, ports, now);
    if !ports.room.hears_the_call() {
        return Some(Ending::ListeningStopped);
    }
    (!ports.pace.wait(settings.poll_seconds)).then_some(Ending::Stopped)
}

fn finish(recorder: &mut Recorder, ports: &mut Ports, ending: Ending) {
    let now = ports.pace.now();
    read(recorder, ports, now);
    attribute_pending(recorder, ports, f64::INFINITY);
    move_heard_until(recorder, ports, now);
    let (id, lines) = (recorder.meeting, recorder.seen);
    let event = json!({"meeting": "ended", "id": id, "reason": ending.reason(), "lines": lines});
    ports.announcer.announce(&event);
}
