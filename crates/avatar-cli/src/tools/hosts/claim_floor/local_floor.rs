use std::collections::BTreeSet;
use std::path::Path;

use avatar_floor::addressee::current;
use avatar_floor::agent_pane::caller_host;
use avatar_floor::floor::{FloorBoundaries, Session};
use avatar_wake::peer::listing::sessions_of_peer;

use crate::mac::LaunchdCapture;
use crate::support::configuration::Configuration;
use crate::wake::machine::{LocalCapture, Shell, SystemdCapture, local_sessions};

pub(super) struct LocalFloor {
    focus_provider: avatar_adapters::commands::FocusProvider,
    capture: Box<dyn LocalCapture>,
    other_hosts: BTreeSet<String>,
}

fn systemctl_on_path() -> bool {
    std::env::var_os("PATH").is_some_and(|path| {
        std::env::split_paths(&path).any(|directory| directory.join("systemctl").is_file())
    })
}

fn capture_on_this_machine(configuration: &Configuration) -> Box<dyn LocalCapture> {
    if cfg!(target_os = "macos") && !systemctl_on_path() {
        return Box::new(LaunchdCapture::on_this_mac());
    }
    Box::new(SystemdCapture::new(configuration))
}

fn hosts_of_the_holder_and_the_caller(
    directory: &Path,
    this_machine: Option<&str>,
) -> BTreeSet<String> {
    let holder = current(directory).ok().flatten();
    let holding = holder.and_then(|held| held.host);
    let calling = caller_host(|name| std::env::var(name).ok(), this_machine);
    let hosts = holding.into_iter().chain(calling);
    hosts.filter(|host| !host.is_empty()).collect()
}

fn sessions_at(host: &str) -> Vec<avatar_routing::names::session::Session> {
    sessions_of_peer(host, &Shell).map_or_else(Vec::new, |listing| listing.sessions)
}

impl LocalFloor {
    pub(super) fn on_this_machine(directory: &Path, configuration: &Configuration) -> Self {
        Self {
            focus_provider: configuration.programs.focus_provider,
            capture: capture_on_this_machine(configuration),
            other_hosts: hosts_of_the_holder_and_the_caller(
                directory,
                configuration.machine.name.as_deref(),
            ),
        }
    }
}

impl FloorBoundaries for LocalFloor {
    fn sessions(&self) -> Vec<Session> {
        let elsewhere = self.other_hosts.iter().flat_map(|host| sessions_at(host));
        let everywhere = local_sessions(self.focus_provider)
            .into_iter()
            .chain(elsewhere);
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
