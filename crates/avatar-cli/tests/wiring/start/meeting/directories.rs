use std::error::Error;
use std::sync::atomic::Ordering;

use serde_json::json;

use super::browser::{FakeCall, serve_call};
use super::process::{
    Ended, Recording, ended, events_until, machine_in_a_call, meeting_command, start_arguments,
    start_command,
};
use crate::{Machine, TestResult};

fn configure_the_browser_directory(machine: &Machine, directory: &str) -> TestResult {
    let configuration = json!({"meeting": {"browser_directory": directory}});
    machine.configure(&configuration.to_string())
}

fn end_the_call_after_attaching(
    call: &FakeCall,
    recording: Recording,
) -> Result<Ended, Box<dyn Error>> {
    let opening = events_until(&recording, "page_attached");
    call.left.store(true, Ordering::SeqCst);
    let ending = ended(recording)?;
    assert_eq!(
        opening.last().map(|event| &event["meeting"]),
        Some(&json!("page_attached"))
    );
    Ok(ending)
}

#[test]
fn the_configured_browser_directory_is_used_when_the_environment_names_none() -> TestResult {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    configure_the_browser_directory(&machine, &machine.path("browser").display().to_string())?;
    let recording = start_command(machine.command(&start_arguments()))?;
    let ending = end_the_call_after_attaching(&call, recording)?;
    assert_eq!(ending.event["reason"], "call_ended");
    Ok(())
}

#[test]
fn the_environment_wins_over_the_configured_browser_directory() -> TestResult {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    configure_the_browser_directory(&machine, &machine.path("elsewhere").display().to_string())?;
    let recording = start_command(meeting_command(&machine, &start_arguments()))?;
    let ending = end_the_call_after_attaching(&call, recording)?;
    assert_eq!(ending.event["reason"], "call_ended");
    Ok(())
}
