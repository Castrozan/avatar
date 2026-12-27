use serde_json::{Value, json};

use crate::listener::cli::arguments::HearingArguments;
use crate::listener::cli::failure::ListenFailure;
use crate::listener::cli::ports::ListenPorts;
use crate::listener::cli::python_json::python_json;
use crate::listener::runtime::listening;
use crate::listener::session::SessionDirectory;
use crate::listener::speaker_identity::{RoomHearing, VoiceProfiles};

const EVERYONE: &str = "everyone";
const CONFIGURED: &str = "configured";

fn enrolled(voices: &[String], profiles: &VoiceProfiles) -> Result<Vec<String>, ListenFailure> {
    if voices == [EVERYONE] {
        return Ok(Vec::new());
    }
    let known = profiles.names()?;
    match voices.iter().find(|voice| !known.contains(voice)) {
        Some(stranger) => Err(ListenFailure::refused(&format!(
            "{stranger} is not enrolled; enrolled voices: {}",
            known.join(", ")
        ))),
        None => Ok(voices.to_vec()),
    }
}

fn within(value: f64, least: f64, most: f64, name: &str) -> Result<f64, ListenFailure> {
    if (least..=most).contains(&value) {
        return Ok(value);
    }
    Err(ListenFailure::refused(&format!(
        "{name} goes from {least} to {most}"
    )))
}

fn changed(
    arguments: &HearingArguments,
    mut hearing: RoomHearing,
    profiles: &VoiceProfiles,
) -> Result<RoomHearing, ListenFailure> {
    if !arguments.voices.is_empty() {
        hearing.voices = Some(enrolled(&arguments.voices, profiles)?);
    }
    if let Some(strictness) = arguments.strictness {
        hearing.strictness = Some(within(strictness, 0.0, 1.0, "Strictness")?);
    }
    if let Some(decibels) = arguments.louder_than {
        hearing.quietest_decibels = Some(within(decibels, -90.0, 0.0, "Loudness")?);
    }
    Ok(hearing)
}

fn report_of(hearing: &RoomHearing) -> Value {
    let voices = hearing
        .voices
        .as_ref()
        .map(|voices| match voices.is_empty() {
            true => json!(EVERYONE),
            false => json!(voices),
        });
    json!({
        "voices": voices.unwrap_or_else(|| json!(CONFIGURED)),
        "strictness": hearing.strictness.map_or_else(|| json!(CONFIGURED), |least| json!(least)),
        "louder_than": hearing.quietest_decibels.map_or_else(|| json!(CONFIGURED), |least| json!(least)),
    })
}

pub(super) fn choose(
    arguments: &HearingArguments,
    directory: &SessionDirectory,
    ports: &mut ListenPorts,
) -> Result<(), ListenFailure> {
    if !listening(&mut ports.units) {
        return Err(ListenFailure::refused("No conversation is open to change"));
    }
    let current = RoomHearing::chosen(directory.path())?;
    let asks_only = arguments.voices.is_empty()
        && arguments.strictness.is_none()
        && arguments.louder_than.is_none();
    if arguments.configured {
        RoomHearing::follow_the_configuration(directory.path())?;
    } else if !asks_only {
        changed(arguments, current, ports.voices)?.choose(directory.path())?;
    }
    let hearing = RoomHearing::chosen(directory.path())?;
    ports.output.line(&python_json(&report_of(&hearing)));
    Ok(())
}
