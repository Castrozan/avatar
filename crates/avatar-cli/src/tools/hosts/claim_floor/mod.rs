use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use avatar_floor::floor::{ServantCharacter, show_the_holder, show_the_speaker};
use avatar_wake::floor_cli::ClaimOutcome;

mod character;
mod local_floor;
mod pane;

pub(crate) use pane::claim_the_room;

use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use character::ListedCharacter;

fn fail(message: &str) -> io::Result<ExitCode> {
    writeln!(io::stderr(), "{message}")?;
    Ok(ExitCode::FAILURE)
}

fn conclude(
    directory: &Path,
    outcome: ClaimOutcome,
    characters: &ListedCharacter,
) -> io::Result<ExitCode> {
    match outcome {
        ClaimOutcome::Refused { message } => fail(&message),
        ClaimOutcome::Speaks { servant } => {
            show_servant(directory, servant, characters)?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn show_servant(
    directory: &Path,
    servant: Option<String>,
    characters: &ListedCharacter,
) -> io::Result<()> {
    servant.map_or(Ok(()), |name| show_the_holder(directory, &name, characters))
}

fn show_speaking_servant(
    directory: &Path,
    pane: &str,
    characters: &ListedCharacter,
) -> io::Result<()> {
    pane::servant_of_pane(pane).map_or(Ok(()), |name| {
        show_the_speaker(directory, &name, characters)
    })
}

pub(crate) fn run(configuration: &Configuration) -> io::Result<ExitCode> {
    let directory = session_directory();
    let characters = ListedCharacter::new(configuration.asset_locations());
    let outcome = pane::claim_for_this_pane(&directory, configuration)?;
    conclude(&directory, outcome, &characters)
}

pub(crate) fn show_caller(configuration: &Configuration) {
    if let Some(servant) = pane::servant_of_this_process() {
        ListedCharacter::new(configuration.asset_locations()).show_for(&servant);
    }
}

pub(crate) fn claim_floor_for_speaking(configuration: &Configuration) -> io::Result<bool> {
    let directory = session_directory();
    let characters = ListedCharacter::new(configuration.asset_locations());
    let outcome = pane::claim_for_this_pane(&directory, configuration)?;
    let granted = matches!(outcome, ClaimOutcome::Speaks { .. });
    if !granted && let Some(pane) = pane::joined_pane(&directory)? {
        show_speaking_servant(&directory, &pane, &characters)?;
        return Ok(true);
    }
    conclude(&directory, outcome, &characters)?;
    Ok(granted)
}
