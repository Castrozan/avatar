use super::super::fakes::{
    MemoryAnnouncer, MemoryArchive, MemoryShelf, ScriptedFinal, ScriptedPage, ScriptedRoom,
    SteppingPace, Trace,
};
use super::script::Script;
use avatar_seat::meetings::recording::ports::Ports;
use avatar_seat::meetings::recording::recorder::{
    Ending, Settings, record_meeting, write_final_transcript,
};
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
    final_transcriber: ScriptedFinal,
}

fn page_of(script: &mut Script, trace: &Trace) -> ScriptedPage {
    let observations = std::mem::take(&mut script.observations);
    ScriptedPage {
        connecting: script.connecting,
        trace: Rc::clone(trace),
        ..ScriptedPage::new(observations, script.application)
    }
}

fn archive_of(script: &mut Script, clock: &Rc<Cell<f64>>, trace: &Trace) -> MemoryArchive {
    let utterances = std::mem::take(&mut script.utterances);
    MemoryArchive {
        named: std::mem::take(&mut script.named),
        ..MemoryArchive::new(clock, utterances, trace)
    }
}

fn world_of(mut script: Script, clock: &Rc<Cell<f64>>, trace: &Trace) -> World {
    World {
        page: page_of(&mut script, trace),
        room: ScriptedRoom::new(script.listening, script.hears_for),
        archive: archive_of(&mut script, clock, trace),
        pace: SteppingPace::new(clock, script.waits),
        shelf: MemoryShelf::default(),
        announcer: MemoryAnnouncer::tracing(trace),
        final_transcriber: ScriptedFinal(script.final_transcript),
    }
}

fn settings() -> Settings {
    Settings {
        poll_seconds: 1.0,
        title: Some("Planning".into()),
        language: None,
        local_only: false,
    }
}

fn ports_of(world: &mut World) -> Ports<'_> {
    Ports {
        page: &mut world.page,
        room: &mut world.room,
        archive: &world.archive,
        shelf: &mut world.shelf,
        announcer: &mut world.announcer,
        pace: &mut world.pace,
        final_transcriber: &mut world.final_transcriber,
    }
}

fn play(world: &mut World) -> Result<Ending, String> {
    let mut ports = ports_of(world);
    let recorded = record_meeting(&mut ports, &settings())?;
    write_final_transcript(&recorded, &mut ports);
    recorded.ending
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
