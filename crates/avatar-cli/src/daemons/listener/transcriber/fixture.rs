use std::collections::HashMap;
use std::error::Error;
use std::ffi::OsString;
use std::fs;

use avatar_assets::AssetLocations;
use avatar_listening::listener::daemon::{TranscribeFailure, Transcriber};
use avatar_transcription::{HexClient, ScribeClient};
use tempfile::TempDir;
use tokio::runtime::{Builder, Runtime};

use super::CloudFirstTranscriber;
use super::scripted_sender::ScriptedSender;
use super::settings::scribe_client;

const SEGMENT: [u8; 4] = [0, 1, 2, 3];
const HEX_DISCOVERY: &str = r#"{"port":7,"token":"token"}"#;

pub(super) struct Fixture {
    runtime: Runtime,
    directory: TempDir,
}

impl Fixture {
    pub(super) fn new() -> Result<Self, Box<dyn Error>> {
        let directory = tempfile::tempdir()?;
        fs::write(directory.path().join("roster.txt"), "Ozymandias | a king\n")?;
        let runtime = Builder::new_multi_thread().enable_all().build()?;
        Ok(Self { runtime, directory })
    }

    pub(super) fn with_hex_running(self) -> Result<Self, Box<dyn Error>> {
        fs::write(self.directory.path().join("local-api.json"), HEX_DISCOVERY)?;
        Ok(self)
    }

    fn environment() -> HashMap<String, OsString> {
        HashMap::from([("ELEVENLABS_API_KEY".to_owned(), "test-key".into())])
    }

    fn scribe(&self, sender: &ScriptedSender) -> ScribeClient<ScriptedSender> {
        let roster = Some(self.directory.path().join("roster.txt"));
        scribe_client(
            sender.clone(),
            &Self::environment(),
            roster,
            &AssetLocations::default(),
        )
    }

    pub(super) fn hear(&self, sender: &ScriptedSender) -> Result<String, TranscribeFailure> {
        self.hear_with(sender, Some(self.scribe(sender)))
    }

    pub(super) fn hear_with(
        &self,
        sender: &ScriptedSender,
        cloud: Option<ScribeClient<ScriptedSender>>,
    ) -> Result<String, TranscribeFailure> {
        let discovery = self.directory.path().join("local-api.json");
        let local = HexClient::with_the_selected_model(sender.clone(), discovery);
        let mut transcriber =
            CloudFirstTranscriber::new(self.runtime.handle().clone(), cloud, local);
        transcriber.transcribe(&SEGMENT, Some("en"))
    }
}
