use super::super::fakes::{
    MemoryAnnouncer, MemoryArchive, MemoryShelf, ScriptedPage, ScriptedRoom, SteppingPace, Trace,
};
use super::script::Script;
use avatar_seat::meetings::recording::ports::Ports;
use avatar_seat::meetings::recording::recorder::{Ending, Settings, record_meeting};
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

fn page_of(script: &mut Script, trace: &Trace) -> ScriptedPage {
    let observations = std::mem::take(&mut script.observations);
    ScriptedPage {
        connecting: script.connecting,
        trace: Rc::clone(trace),
        ..ScriptedPage::new(observations, script.application)
    }
}

fn world_of(mut script: Script, clock: &Rc<Cell<f64>>, trace: &Trace) -> World {
    World {
        page: page_of(&mut script, trace),
        room: ScriptedRoom::new(script.listening, script.hears_for),
        archive: MemoryArchive::new(clock, script.utterances, trace),
        pace: SteppingPace::new(clock, script.waits),
        shelf: MemoryShelf::default(),
        announcer: MemoryAnnouncer::tracing(trace),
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
    let mut world = world_of(script, &clock, &Trace::default());
    let ending = play(&mut world);
    outcome_of(world, ending, clock.get())
}
