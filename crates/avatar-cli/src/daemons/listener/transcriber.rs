mod settings;

#[cfg(test)]
mod fixture;
#[cfg(test)]
mod scripted_sender;
#[cfg(test)]
mod tests;

use std::io;

use avatar_assets::ProcessEnvironment;
use avatar_listening::listener::daemon::{TranscribeFailure, Transcriber};
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_transcription::{
    HexClient, HttpSender, ReqwestSender, ScribeClient, TranscriptionError, transcribe_locally,
    transcribe_with_local_fallback,
};
use tokio::runtime::Handle;

use super::notes::StandardErrorNotes;
use crate::support::configuration::Configuration;
use crate::support::hex::discovery_file;
use settings::scribe_client;

pub(super) struct CloudFirstTranscriber<Sender> {
    runtime: Handle,
    cloud: Option<ScribeClient<Sender>>,
    local: HexClient<Sender>,
}

impl<Sender: HttpSender> CloudFirstTranscriber<Sender> {
    fn new(runtime: Handle, cloud: Option<ScribeClient<Sender>>, local: HexClient<Sender>) -> Self {
        Self {
            runtime,
            cloud,
            local,
        }
    }

    fn heard(
        &mut self,
        segment: &[u8],
        language: Option<&str>,
        diagnostics: &mut Vec<String>,
    ) -> Result<String, TranscriptionError> {
        let cloud = self.cloud.as_mut();
        let heard = transcribed(cloud, &self.local, segment, language, diagnostics);
        self.runtime.block_on(heard)
    }
}

async fn transcribed<Sender: HttpSender>(
    cloud: Option<&mut ScribeClient<Sender>>,
    local: &HexClient<Sender>,
    segment: &[u8],
    language: Option<&str>,
    diagnostics: &mut Vec<String>,
) -> Result<String, TranscriptionError> {
    match cloud {
        Some(cloud) => {
            transcribe_with_local_fallback(cloud, local, segment, language, diagnostics).await
        }
        None => transcribe_locally(local, segment, language, diagnostics).await,
    }
}

impl CloudFirstTranscriber<ReqwestSender> {
    pub(super) fn from_environment(
        runtime: Handle,
        configuration: &Configuration,
        local_only: bool,
    ) -> io::Result<Self> {
        let sender = ReqwestSender::default();
        let roster = configuration.assets.servant_roster.clone();
        let locations = configuration.asset_locations();
        let cloud = scribe_client(sender.clone(), &ProcessEnvironment, roster, &locations);
        let local = HexClient::with_the_selected_model(sender, discovery_file()?);
        Ok(Self::new(runtime, (!local_only).then_some(cloud), local))
    }
}

fn report(diagnostics: &[String]) {
    let mut notes = StandardErrorNotes;
    for line in diagnostics {
        notes.note(line);
    }
}

fn failure_of(error: &TranscriptionError) -> TranscribeFailure {
    let text = error.to_string();
    match error {
        TranscriptionError::MalformedBody(_) | TranscriptionError::MissingField(_) => {
            TranscribeFailure::Failed(text)
        }
        _ => TranscribeFailure::Unreachable(text),
    }
}

impl<Sender: HttpSender> Transcriber for CloudFirstTranscriber<Sender> {
    fn transcribe(
        &mut self,
        segment: &[u8],
        language: Option<&str>,
    ) -> Result<String, TranscribeFailure> {
        let mut diagnostics = Vec::new();
        let outcome = self.heard(segment, language, &mut diagnostics);
        report(&diagnostics);
        outcome.map_err(|error| failure_of(&error))
    }
}
