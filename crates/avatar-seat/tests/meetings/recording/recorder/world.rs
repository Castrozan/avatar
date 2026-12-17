use super::super::fakes::{
    MemoryAnnouncer, MemoryArchive, MemoryShelf, ScriptedPage, ScriptedRoom, SteppingPace,
};
use super::script::{Script, Written, written_fields};
use avatar_seat::meetings::recording::ports::Ports;
use avatar_seat::meetings::recording::recorder::{Ending, Settings, record_meeting};
use avatar_transcript::archive::ports::Attribution;
use serde_json::Value;
use std::cell::Cell;
use std::rc::Rc;

pub(super) struct Outcome {
    pub(super) ending: Result<Ending, String>,
    pub(super) finished_at: f64,
    pub(super) archive: MemoryArchive,
    pub(super) shelf: MemoryShelf,
    pub(super) announcer: MemoryAnnouncer,
    pub(super) room: ScriptedRoom,
}

struct World {
    page: ScriptedPage,
    room: ScriptedRoom,
    archive: MemoryArchive,
    pace: SteppingPace,
    shelf: MemoryShelf,
    announcer: MemoryAnnouncer,
}

fn world_of(script: Script, clock: &Rc<Cell<f64>>) -> World {
    World {
        page: ScriptedPage::new(script.observations, script.application),
        room: ScriptedRoom::new(script.listening, script.hears_for),
        archive: MemoryArchive::new(clock, script.utterances),
        pace: SteppingPace::new(clock, script.waits),
        shelf: MemoryShelf::default(),
        announcer: MemoryAnnouncer::default(),
    }
}

fn settings() -> Settings {
    Settings {
        poll_seconds: 1.0,
        title: Some("Planning".into()),
        language: None,
    }
}

fn play(world: &mut World) -> Result<Ending, String> {
    let mut ports = Ports {
        page: &mut world.page,
        room: &mut world.room,
        archive: &world.archive,
        shelf: &mut world.shelf,
        announcer: &mut world.announcer,
        pace: &mut world.pace,
    };
    record_meeting(&mut ports, &settings())
}

fn outcome_of(world: World, ending: Result<Ending, String>, finished_at: f64) -> Outcome {
    Outcome {
        ending,
        finished_at,
        archive: world.archive,
        shelf: world.shelf,
        announcer: world.announcer,
        room: world.room,
    }
}

pub(super) fn run(script: Script) -> Outcome {
    let clock = Rc::new(Cell::new(script.started));
    let mut world = world_of(script, &clock);
    let ending = play(&mut world);
    outcome_of(world, ending, clock.get())
}

impl Outcome {
    pub(super) fn event_names(&self) -> Vec<String> {
        let events = self.announcer.events.iter();
        let names = events.map(|event| event["meeting"].as_str());
        names
            .map(|name| name.unwrap_or_default().to_owned())
            .collect()
    }

    pub(super) fn last_event(&self) -> Value {
        self.announcer.events.last().cloned().unwrap_or_default()
    }

    pub(super) fn written(&self) -> Vec<Written> {
        let written = self.archive.attributions.borrow();
        written
            .iter()
            .map(|(attribution, _)| written_fields(attribution))
            .collect()
    }

    pub(super) fn written_at(&self) -> Vec<(i64, f64)> {
        let written = self.archive.attributions.borrow();
        let when = |(attribution, time): &(Attribution, f64)| (attribution.utterance_id, *time);
        written.iter().map(when).collect()
    }
}
