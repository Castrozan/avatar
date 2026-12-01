use avatar_mac::failure::Failure;
use avatar_mac::meeting::{
    CONVERSATION_OPEN, NOTES_MEETING_OPEN, begin_note_taking, end_note_taking, hears_the_call,
};
use serde_json::{Value, json};

use crate::stage::outcome;
use crate::world::World;

const STAGE_WINDOW_OR_CAMERA: [&str; 6] = [
    "unit_active",
    "start",
    "open_window",
    "command",
    "camera_start",
    "hide",
];

fn world_in(phase: &str) -> World {
    World::new(&json!({"phase": phase, "health": [{"attached": true}], "fail": {}}))
}

fn step_names(world: &World) -> Vec<String> {
    let entries = world.log.entries();
    let names = entries.iter().filter_map(|entry| entry[0].as_str());
    names.map(str::to_owned).collect()
}

fn silent_start_steps() -> Value {
    json!([
        ["restore_defaults"],
        ["begin_listening", "meeting",
            {"meeting": "meeting", "human": "the microphone of this Mac in a meeting"},
            {"language": "pt", "identify_speakers": true}],
        ["health"],
        ["route_defaults_to_the_call"]
    ])
}

#[test]
fn note_taking_starts_silently_in_the_exact_order() -> Result<(), Failure> {
    let mut world = world_in("closed");
    begin_note_taking(&mut world, Some("pt"))?;
    assert_eq!(Value::from(world.log.entries()), silent_start_steps());
    assert_eq!(world.stdout, "");
    Ok(())
}

#[test]
fn note_taking_runs_no_stage_window_or_camera_step() -> Result<(), Failure> {
    let mut world = world_in("closed");
    begin_note_taking(&mut world, None)?;
    let names = step_names(&world);
    assert!(
        names
            .iter()
            .all(|name| !STAGE_WINDOW_OR_CAMERA.contains(&name.as_str()))
    );
    Ok(())
}

#[test]
fn a_failed_note_taking_start_cleans_up() -> Result<(), Failure> {
    let mut world = World::new(&json!({"phase": "closed", "health": [{"attached": true}],
        "fail": {"route_defaults_to_the_call": "runtime"}}));
    let result = begin_note_taking(&mut world, None);
    assert_eq!(outcome(&result)[0], "fail");
    assert!(
        step_names(&world)
            .iter()
            .any(|name| name == "stop_listening")
    );
    end_note_taking(&mut world)
}

#[test]
fn note_taking_refuses_while_a_conversation_is_open() {
    let mut world = world_in("open");
    let result = begin_note_taking(&mut world, None);
    assert_eq!(
        outcome(&result),
        json!(["fail", "runtime", CONVERSATION_OPEN])
    );
    assert!(world.log.entries().is_empty());
}

#[test]
fn note_taking_refuses_while_a_meeting_is_running() {
    let mut world = world_in("meeting");
    let result = begin_note_taking(&mut world, None);
    assert_eq!(
        outcome(&result),
        json!(["fail", "runtime", NOTES_MEETING_OPEN])
    );
    assert!(world.log.entries().is_empty());
}

#[test]
fn the_call_is_heard_only_while_a_meeting_runs() {
    let heard =
        ["closed", "open", "live", "meeting"].map(|phase| hears_the_call(&mut world_in(phase)));
    assert_eq!(heard, [false, false, false, true]);
}
