use std::path::PathBuf;

use avatar_adapters::holder::StopSignal;
use avatar_adapters::holder::StoppableClock;
use avatar_conversation::talk::state::configuration::read_configuration;
use avatar_holder::default_holder::{DefaultHolder, configured_holder};
use avatar_holder::floor_holder::{FloorHolder, HoldingInterruption};
use avatar_holder::holder_cli::ConversationSession;

use super::floor::HolderRoom;
use super::voice::HolderVoice;
use crate::support::configuration::Configuration;
use crate::talk::TalkBoundaries;

pub(super) struct RuntimeSession {
    directory: PathBuf,
    stop: StopSignal,
    configuration: Configuration,
}

impl RuntimeSession {
    pub(super) fn new(directory: PathBuf, stop: StopSignal, configuration: &Configuration) -> Self {
        Self {
            directory,
            stop,
            configuration: configuration.clone(),
        }
    }

    fn boundaries(&self) -> TalkBoundaries {
        TalkBoundaries::on_this_machine(self.directory.clone(), &self.configuration)
    }
}

impl ConversationSession for RuntimeSession {
    fn configured_holder(&mut self) -> Result<Option<DefaultHolder>, String> {
        let configuration = read_configuration(&mut self.boundaries());
        let record = configuration.map_err(|failure| failure.to_string())?;
        configured_holder(&record).map_err(|failure| failure.to_string())
    }

    fn hold_floor(&mut self, holder: &DefaultHolder) -> HoldingInterruption {
        let clock = StoppableClock::new(self.stop.clone());
        let room = HolderRoom::new(self.boundaries(), clock, holder.pane());
        let voice = HolderVoice::new(holder.profile(), &self.directory, &self.configuration);
        FloorHolder::new(holder.clone(), room, voice).hold()
    }
}
