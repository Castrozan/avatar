use std::collections::BTreeSet;
use std::io;
use std::path::Path;
use std::process::ExitCode;

use avatar_conversation::talk::ports::RoomClaim;
use avatar_floor::addressee::current;
use avatar_floor::agent_pane::{agent_pane, caller_host};
use avatar_floor::floor::{FloorBoundaries, Session, claim, may_speak};
use avatar_wake::floor_cli::pane_claim_outcome;
use avatar_wake::peer::listing::sessions_of_peer;

use super::conclude;
use crate::mac::LaunchdCapture;
use crate::wake::machine::{LocalCapture, Shell, SystemdCapture, local_sessions};

struct LocalFloor {
    capture: Box<dyn LocalCapture>,
    other_hosts: BTreeSet<String>,
}

fn systemctl_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|directory| directory.join("systemctl").is_file())
    })
}

fn capture_on_this_machine() -> Box<dyn LocalCapture> {
    if cfg!(target_os = "macos") && !systemctl_on_path() {
        return Box::new(LaunchdCapture::on_this_mac());
    }
    Box::new(SystemdCapture)
}

fn hosts_of_the_holder_and_the_caller(directory: &Path) -> BTreeSet<String> {
    let holder = current(directory).ok().flatten();
    let holding = holder.and_then(|held| held.host);
    let calling = caller_host(|name| std::env::var(name).ok());
    let hosts = holding.into_iter().chain(calling);
    hosts.filter(|host| !host.is_empty()).collect()
}

fn sessions_at(host: &str) -> Vec<avatar_routing::names::session::Session> {
    sessions_of_peer(host, &Shell).map_or_else(Vec::new, |listing| listing.sessions)
}

impl LocalFloor {
    fn on_this_machine(directory: &Path) -> Self {
        Self {
            capture: capture_on_this_machine(),
            other_hosts: hosts_of_the_holder_and_the_caller(directory),
        }
    }
}

impl FloorBoundaries for LocalFloor {
    fn sessions(&self) -> Vec<Session> {
        let elsewhere = self.other_hosts.iter().flat_map(|host| sessions_at(host));
        let everywhere = local_sessions().into_iter().chain(elsewhere);
        everywhere.map(floor_session).collect()
    }

    fn listening(&self) -> bool {
        self.capture.listening()
    }
}

fn floor_session(session: avatar_routing::names::session::Session) -> Session {
    Session {
        servant: session.servant,
        pane: session.pane,
        host: session.host,
    }
}

fn servant_of_pane(pane: &str) -> Option<String> {
    let sessions = local_sessions();
    sessions
        .into_iter()
        .find(|session| session.pane == pane)
        .map(|session| session.servant)
}

pub(crate) fn claim_the_room(directory: &Path, pane: &str) -> io::Result<RoomClaim> {
    let holder = claim(directory, pane, &LocalFloor::on_this_machine(directory))?;
    let other = holder.filter(|held| !may_speak(Some(held), pane));
    Ok(other.map_or(RoomClaim::Granted, |held| RoomClaim::HeldBy(held.servant)))
}

fn claim_for(directory: &Path, pane: &str) -> io::Result<ExitCode> {
    let holder = claim(directory, pane, &LocalFloor::on_this_machine(directory))?;
    conclude(pane_claim_outcome(holder.as_ref(), pane, || {
        servant_of_pane(pane)
    }))
}

pub(super) fn claim_for_this_pane(directory: &Path) -> io::Result<ExitCode> {
    match agent_pane(|name| std::env::var(name).ok()) {
        Some(pane) => claim_for(directory, &pane),
        None => Ok(ExitCode::SUCCESS),
    }
}
