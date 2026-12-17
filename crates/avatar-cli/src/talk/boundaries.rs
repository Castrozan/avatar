use std::path::{Path, PathBuf};

use avatar_adapters::commands::{
    AgentDirectory, Endpoints, FlockConsumerLock, HealthProbe, Programs, ReadinessTiming,
    RoomChannel, RoomFloor, SystemdUnits, TalkListener, TalkProcess,
};
use avatar_assets::Asset;
use avatar_floor::agent_pane::caller_host;

use super::host::RuntimeFiles;
use crate::support::configuration::Configuration;

pub(crate) struct TalkBoundaries<Booted = SystemdUnits, Listening = TalkListener> {
    pub(super) process: TalkProcess,
    pub(super) files: RuntimeFiles,
    pub(super) units: Booted,
    pub(super) listener: Listening,
    pub(super) floor: RoomFloor,
    pub(super) lock: FlockConsumerLock,
    pub(super) channel: RoomChannel,
    pub(super) caller: Caller,
}

pub(super) struct Caller {
    pub(super) pane: Option<String>,
    pub(super) configuration: Configuration,
}

impl Caller {
    fn new(configuration: &Configuration) -> Self {
        Self {
            pane: None,
            configuration: configuration.clone(),
        }
    }
}

fn units(process: &TalkProcess, configuration: &Configuration) -> SystemdUnits {
    let health = HealthProbe::new(Endpoints::for_control_port(configuration.ports.http));
    SystemdUnits::new(process.clone(), health, ReadinessTiming::default())
}

fn floor(directory: &Path, configuration: &Configuration) -> RoomFloor {
    let process = TalkProcess::new(Programs::on_path());
    let characters =
        avatar_assets::resolve(Asset::ServantCharacters, &configuration.asset_locations()).ok();
    RoomFloor::new(directory, process, characters)
}

fn channel(directory: &Path, configuration: &Configuration) -> RoomChannel {
    let caller = caller_host(
        |name| std::env::var(name).ok(),
        configuration.machine.name.as_deref(),
    );
    RoomChannel::new(directory, AgentDirectory::new(Programs::on_path())).called_from(caller)
}

impl<Booted, Listening> TalkBoundaries<Booted, Listening> {
    pub(crate) fn with_parts(
        directory: PathBuf,
        booted: Booted,
        listening: Listening,
        configuration: &Configuration,
    ) -> Self {
        Self {
            files: RuntimeFiles::new(&directory),
            units: booted,
            listener: listening,
            floor: floor(&directory, configuration),
            channel: channel(&directory, configuration),
            lock: FlockConsumerLock::new(directory),
            process: TalkProcess::new(Programs::on_path()),
            caller: Caller::new(configuration),
        }
    }

    pub(crate) fn speaking_as(mut self, pane: String) -> Self {
        self.caller.pane = Some(pane);
        self
    }
}

impl TalkBoundaries {
    pub(crate) fn on_this_machine(directory: PathBuf, configuration: &Configuration) -> Self {
        let process = TalkProcess::new(Programs::on_path());
        let listener =
            TalkListener::new(&directory, process.clone(), units(&process, configuration));
        Self::with_parts(
            directory,
            units(&process, configuration),
            listener,
            configuration,
        )
    }
}
