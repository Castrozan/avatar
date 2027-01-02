use std::path::PathBuf;

use avatar_adapters::decisions::{DecisionsApi, URL};
use avatar_adapters::keyboard::HeldKeysWatch;
use avatar_transcription::{ReqwestSender, RunningHex};
use tokio::runtime::{Builder, Runtime};

mod capture;
mod claims;
mod commands;
mod effects;
mod outbox;
mod peers;
mod seat;
mod sessions;
mod transcriber;
mod transcript;

pub(crate) use capture::LocalCapture;
pub(super) use claims::{claim_here, with_site};
pub(crate) use commands::{Shell, exit_status, on_host};
pub(crate) use sessions::{local_sessions, sessions_in_every_pane};
pub(super) use transcript::heard_entries;

use super::archive::OnDemandArchive;
use crate::support::configuration::Configuration;
use crate::support::hex::fastest_hex;
use crate::support::runtime::session_directory;
use crate::talk::TalkBoundaries;
pub(crate) use capture::SystemdCapture;
use outbox::Outbox;
use peers::Peers;

pub(crate) struct Machine {
    capture: Box<dyn LocalCapture>,
    directory: PathBuf,
    peers: Peers,
    outbox: Outbox,
    decisions: DecisionsApi,
    transcriber: RunningHex<ReqwestSender>,
    archive: OnDemandArchive,
    keyboard: HeldKeysWatch,
    runtime: Runtime,
    configuration: Configuration,
}

fn key_file() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    home.join(".secrets").join("openai-api-key")
}

fn decisions_of(configuration: &Configuration) -> DecisionsApi {
    match &configuration.decisions.local_url {
        Some(url) => DecisionsApi::on_this_machine(url),
        None => DecisionsApi::new(URL, key_file()),
    }
}

fn single_worker_runtime() -> std::io::Result<Runtime> {
    Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
}

impl Machine {
    pub(super) fn on_this_machine(configuration: &Configuration) -> std::io::Result<Self> {
        Self::capturing_with(Box::new(SystemdCapture::new(configuration)), configuration)
    }

    pub(crate) fn capturing_with(
        capture: Box<dyn LocalCapture>,
        configuration: &Configuration,
    ) -> std::io::Result<Self> {
        let keyboard = HeldKeysWatch::default();
        keyboard.watch()?;
        Ok(Self {
            capture,
            directory: session_directory(),
            outbox: Outbox::new(configuration.machine.name.clone()),
            peers: Peers::new(configuration.machine.peers.clone()),
            decisions: decisions_of(configuration),
            transcriber: fastest_hex(),
            archive: OnDemandArchive::at_default_path(),
            keyboard,
            runtime: single_worker_runtime()?,
            configuration: configuration.clone(),
        })
    }

    pub(crate) const fn decides_on_this_machine(&self) -> bool {
        self.configuration.decisions.local_url.is_some()
    }

    pub(crate) const fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    pub(super) fn capture(&self) -> &dyn LocalCapture {
        self.capture.as_ref()
    }

    pub(crate) fn directory(&self) -> &std::path::Path {
        &self.directory
    }

    fn talk(&self) -> TalkBoundaries {
        TalkBoundaries::on_this_machine(self.directory.clone(), &self.configuration)
    }
}
