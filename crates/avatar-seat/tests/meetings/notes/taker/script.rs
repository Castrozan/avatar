use super::super::fakes::{MemoryNotebook, ScriptedPage, SteppingPace, TimedHearing};
use avatar_seat::meetings::notes::observation::{Caption, PageObservation};
use avatar_seat::meetings::notes::ports::Ports;
use avatar_seat::meetings::notes::taker::{Ending, Settings, take_notes};
use serde_json::{Value, json};
use std::cell::Cell;
use std::rc::Rc;

pub(super) struct Script {
    pub(super) started: f64,
    pub(super) observations: Vec<Option<PageObservation>>,
    pub(super) entries: Vec<Value>,
    pub(super) waits: usize,
    pub(super) digest_seconds: f64,
}

struct Fakes {
    page: ScriptedPage,
    hearing: TimedHearing,
    notebook: MemoryNotebook,
    pace: SteppingPace,
}

fn caption(speaker: &str, text: &str) -> Caption {
    let (speaker, text) = (speaker.into(), text.into());
    Caption { speaker, text }
}

fn captions_on_the_page() -> Vec<Caption> {
    let spoken = [("Ada", "zibble wobber"), ("Grace", "plonk farrow")];
    spoken.map(|(speaker, text)| caption(speaker, text)).into()
}

pub(super) fn in_call(screen: Option<Vec<u8>>) -> PageObservation {
    PageObservation {
        in_call: true,
        muted: Some(false),
        captions_visible: true,
        captions: captions_on_the_page(),
        presenter: Some("Grace".into()),
        screen,
    }
}

pub(super) fn entry(sequence: i64, time: f64, source: &str, text: &str) -> Value {
    json!({"sequence": sequence, "time": time, "speech_ended": time, "source": source,
        "text": text, "speaker": null, "turn_finished": true})
}

fn page_of(observations: Vec<Option<PageObservation>>) -> ScriptedPage {
    let observations = observations.into();
    let image = vec![1, 2, 3];
    ScriptedPage {
        observations,
        image,
    }
}

fn hearing_of(clock: &Rc<Cell<f64>>, entries: Vec<Value>) -> TimedHearing {
    let clock = Rc::clone(clock);
    let listening = true;
    TimedHearing {
        clock,
        entries,
        listening,
    }
}

fn fakes_of(script: Script) -> Fakes {
    let clock = Rc::new(Cell::new(script.started));
    Fakes {
        page: page_of(script.observations),
        hearing: hearing_of(&clock, script.entries),
        notebook: MemoryNotebook::default(),
        pace: SteppingPace {
            clock,
            waits_left: script.waits,
        },
    }
}

const fn settings_of(digest_seconds: f64) -> Settings {
    let poll_seconds = 1.0;
    Settings {
        poll_seconds,
        digest_seconds,
    }
}

pub(super) fn run(script: Script) -> (Ending, MemoryNotebook) {
    let settings = settings_of(script.digest_seconds);
    let mut fakes = fakes_of(script);
    let mut ports = Ports {
        page: &mut fakes.page,
        hearing: &mut fakes.hearing,
        notebook: &mut fakes.notebook,
        pace: &mut fakes.pace,
    };
    let ending = take_notes(&mut ports, settings);
    (ending, fakes.notebook)
}
