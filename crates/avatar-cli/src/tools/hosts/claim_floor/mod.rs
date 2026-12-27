use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use avatar_floor::floor::{RemoteAgent, follow_session, show_the_holder};
use avatar_wake::floor_cli::ClaimOutcome;
use clap::Args;

mod agent;
mod character;
mod local_floor;
mod lookup;
mod pane;

pub(crate) use pane::claim_the_room;
mod parsing;
mod speaker;

use crate::support::configuration::Configuration;
use crate::support::runtime::session_directory;
use character::ListedCharacter;
use parsing::{NamedAgent, parse_named_agent};

#[derive(Args)]
pub(crate) struct ClaimFloorOptions {
    #[arg(long, value_name = "HOST:PANE", value_parser = parse_named_agent, conflicts_with = "speaker", help = "Hand the floor to this agent and show its character")]
    agent: Option<NamedAgent>,
    #[arg(long, value_name = "HOST:PANE", value_parser = parse_named_agent, help = "Speak for this agent from another machine if it may")]
    speaker: Option<NamedAgent>,
    #[arg(
        long,
        default_value_t = 0,
        help = "With --agent, the transcript position the agent has heard through"
    )]
    heard_through: i64,

    #[arg(
        long,
        value_name = "PANE",
        requires = "agent",
        help = "With --agent, the pane that session left, whose place in the conversation it keeps"
    )]
    moved_from: Option<String>,
}

pub(super) fn fail(message: &str) -> io::Result<ExitCode> {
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

pub(super) fn unreadable_session(reason: &str) -> io::Result<ExitCode> {
    fail(&format!("The agent's session could not be read: {reason}"))
}

fn agent_of(named: Option<&NamedAgent>, configuration: &Configuration) -> Option<RemoteAgent> {
    named.map(|agent| agent.seen_from(configuration.machine.name.as_deref()))
}

fn claim_for_pane(
    directory: &Path,
    configuration: &Configuration,
    characters: &ListedCharacter,
) -> io::Result<ExitCode> {
    let outcome = pane::claim_for_this_pane(directory, configuration)?;
    conclude(directory, outcome, characters)
}

pub(crate) fn run(
    options: &ClaimFloorOptions,
    configuration: &Configuration,
) -> io::Result<ExitCode> {
    let directory = session_directory();
    let characters = ListedCharacter::new(configuration.asset_locations());
    let agent = agent_of(options.agent.as_ref(), configuration);
    let speaker = agent_of(options.speaker.as_ref(), configuration);
    if let (Some(agent), Some(from)) = (&agent, &options.moved_from) {
        follow_session(&directory, from, agent)?;
        return Ok(ExitCode::SUCCESS);
    }
    match (&agent, &speaker) {
        (Some(agent), _) => agent::hand_to(&directory, agent, options.heard_through, &characters),
        (None, _) if options.heard_through != 0 => misuse("--heard-through needs --agent"),
        (None, Some(speaker)) => speaker::claim_for_speaker(&directory, speaker, &characters),
        (None, None) => claim_for_pane(&directory, configuration, &characters),
    }
}

pub(crate) fn claim_floor_for_speaking(configuration: &Configuration) -> io::Result<bool> {
    let directory = session_directory();
    let outcome = pane::claim_for_this_pane(&directory, configuration)?;
    let granted = matches!(outcome, ClaimOutcome::Speaks { .. });
    let characters = ListedCharacter::new(configuration.asset_locations());
    conclude(&directory, outcome, &characters)?;
    Ok(granted)
}

fn misuse(message: &str) -> io::Result<ExitCode> {
    writeln!(io::stderr(), "avatar claim-floor: error: {message}")?;
    Ok(ExitCode::from(2))
}
