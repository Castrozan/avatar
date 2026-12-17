mod page;
mod state;
mod utterances;

use super::ports::{Listening, Ports};
use page::watch_page;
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
    let ending = follow(&mut recorder, ports, settings);
    let released = release(ports, listening);
    finish(&mut recorder, ports, ending);
    released.map(|()| ending)
}

fn open(ports: &mut Ports, settings: &Settings) -> Result<Recorder, String> {
    let now = ports.pace.now();
    let (title, application) = (settings.title.as_deref(), ports.page.application());
    let opened = ports.archive.open_meeting(now, title, application);
    let meeting = opened.map_err(|failure| failure.to_string())?;
    announce_start(ports, meeting);
    Ok(Recorder::opened(meeting, now))
}

fn announce_start(ports: &mut Ports, meeting: i64) {
    let started = json!({"meeting": "started", "id": meeting, "notice": NOTICE});
    ports.announcer.announce(&started);
    let reason = ports.page.unavailable_reason();
    let unavailable = reason.map(|reason| json!({"meeting": "page_unavailable", "reason": reason}));
    if let Some(event) = unavailable {
        ports.announcer.announce(&event);
    }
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
