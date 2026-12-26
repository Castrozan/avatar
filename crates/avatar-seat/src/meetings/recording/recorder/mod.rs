mod final_transcript;
mod naming;
mod page;
mod spoken_turns;
mod state;
mod utterances;

use super::ports::{Listening, Ports};
pub use final_transcript::write_final_transcript;
use page::{connect_page, watch_page};
use serde_json::json;
use state::Recorder;
pub use state::{Ending, Recorded, Settings};
use utterances::{attribute_pending, hear, move_heard_until, read};

const CLOUD_NOTICE: &str = "ElevenLabs transcribes this call in the cloud and this machine saves its sound: tell the people in it.";
const LOCAL_NOTICE: &str =
    "This machine transcribes this call and saves its sound: tell the people in it.";

pub fn record_meeting(ports: &mut Ports, settings: &Settings) -> Result<Recorded, String> {
    let (language, local_only) = (settings.language.as_deref(), settings.local_only);
    let listening = ports.room.begin(language, local_only)?;
    match open(ports, settings) {
        Ok(recorder) => Ok(record_call(recorder, ports, settings, listening)),
        Err(failure) => release(ports, listening).and(Err(failure)),
    }
}

fn record_call(
    mut recorder: Recorder,
    ports: &mut Ports,
    settings: &Settings,
    listening: Listening,
) -> Recorded {
    connect_page(&recorder, ports);
    let ending = follow(&mut recorder, ports, settings);
    let released = release(ports, listening);
    finish(&mut recorder, ports, ending);
    let ending = released.map(|()| ending);
    Recorded { recorder, ending }
}

const fn notice_of(settings: &Settings) -> &'static str {
    if settings.local_only {
        LOCAL_NOTICE
    } else {
        CLOUD_NOTICE
    }
}

fn open(ports: &mut Ports, settings: &Settings) -> Result<Recorder, String> {
    let now = ports.pace.now();
    let opened = ports.archive.open_meeting(now, settings.title.as_deref());
    let meeting = opened.map_err(|failure| failure.to_string())?;
    let notice = notice_of(settings);
    let started = json!({"meeting": "started", "id": meeting, "notice": notice});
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
