use std::io;
use std::path::Path;
use std::process::ExitCode;

use avatar_conversation::talk::ports::RoomClaim;
use avatar_floor::agent_pane::agent_pane;
use avatar_floor::floor::{claim, may_speak};
use avatar_wake::floor_cli::pane_claim_outcome;

use super::character::ListedCharacter;
use super::conclude;
use super::local_floor::LocalFloor;
use crate::support::configuration::Configuration;
use crate::wake::machine::local_sessions;

fn servant_of_pane(pane: &str) -> Option<String> {
    let sessions = local_sessions();
    sessions
        .into_iter()
        .find(|session| session.pane == pane)
        .map(|session| session.servant)
}

pub(crate) fn claim_the_room(
    directory: &Path,
    pane: &str,
    configuration: &Configuration,
) -> io::Result<RoomClaim> {
    let floor = LocalFloor::on_this_machine(directory, configuration);
    let holder = claim(directory, pane, &floor)?;
    let other = holder.filter(|held| !may_speak(Some(held), pane));
    Ok(other.map_or(RoomClaim::Granted, |held| RoomClaim::HeldBy(held.servant)))
}

fn claim_for(
    directory: &Path,
    pane: &str,
    configuration: &Configuration,
    characters: &ListedCharacter,
) -> io::Result<ExitCode> {
    let floor = LocalFloor::on_this_machine(directory, configuration);
    let holder = claim(directory, pane, &floor)?;
    let outcome = pane_claim_outcome(holder.as_ref(), pane, || servant_of_pane(pane));
    conclude(outcome, characters)
}

pub(super) fn claim_for_this_pane(
    directory: &Path,
    configuration: &Configuration,
    characters: &ListedCharacter,
) -> io::Result<ExitCode> {
    match agent_pane(|name| std::env::var(name).ok()) {
        Some(pane) => claim_for(directory, &pane, configuration, characters),
        None => Ok(ExitCode::SUCCESS),
    }
}
