use std::path::{Path, PathBuf};

use avatar_adapters::commands::{
    AgentDirectory, Endpoints, FlockConsumerLock, HealthProbe, Programs, ReadinessTiming,
    RoomChannel, RoomFloor, SystemdUnits, TalkListener, TalkProcess,
};
use avatar_assets::Asset;
use avatar_floor::agent_pane::caller_host;

use super::host::RuntimeFiles;

pub(crate) struct TalkBoundaries<Booted = SystemdUnits, Listening = TalkListener> {
    pub(super) process: TalkProcess,
    pub(super) files: RuntimeFiles,
    pub(super) units: Booted,
    pub(super) listener: Listening,
    pub(super) floor: RoomFloor,
    pub(super) lock: FlockConsumerLock,
    pub(super) channel: RoomChannel,
    pub(super) pane: Option<String>,
}

fn units(process: &TalkProcess) -> SystemdUnits {
    let health = HealthProbe::new(Endpoints::default());
    SystemdUnits::new(process.clone(), health, ReadinessTiming::default())
}

fn floor(directory: &Path) -> RoomFloor {
    let process = TalkProcess::new(Programs::on_path());
    let characters = avatar_assets::resolve(Asset::ServantCharacters).ok();
    RoomFloor::new(directory, process, characters)
}

fn channel(directory: &Path) -> RoomChannel {
    let caller = caller_host(|name| std::env::var(name).ok());
    RoomChannel::new(directory, AgentDirectory::new(Programs::on_path())).called_from(caller)
}

impl<Booted, Listening> TalkBoundaries<Booted, Listening> {
    pub(crate) fn with_parts(directory: PathBuf, booted: Booted, listening: Listening) -> Self {
        Self {
            files: RuntimeFiles::new(&directory),
            units: booted,
            listener: listening,
            floor: floor(&directory),
            channel: channel(&directory),
            lock: FlockConsumerLock::new(directory),
            process: TalkProcess::new(Programs::on_path()),
            pane: None,
        }
    }

    pub(crate) fn speaking_as(mut self, pane: String) -> Self {
        self.pane = Some(pane);
        self
    }
}

impl TalkBoundaries {
    pub(crate) fn on_this_machine(directory: PathBuf) -> Self {
        let process = TalkProcess::new(Programs::on_path());
        let listener = TalkListener::new(&directory, process.clone(), units(&process));
        Self::with_parts(directory, units(&process), listener)
    }
}
