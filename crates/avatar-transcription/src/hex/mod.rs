mod answer;
mod exchange;
mod request;
mod selection;

use crate::error::{Outcome, TranscriptionError, malformed, transport_failure};
use crate::http::HttpSender;
use crate::segment::wav_bytes;
use answer::{accepted, transcript_of};
use exchange::HexCall;
use request::{HexDiscovery, discovery_of};
use selection::{CONTROL_PATH, ModelPreference, STATUS_COMMAND};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RETRY_AFTER: Duration = Duration::from_millis(150);
const DICTATION_PRIORITY: Duration = Duration::from_secs(20);
const GIVE_UP_AFTER: Duration = Duration::from_secs(120);

pub use request::{HexModel, hex_discovery_file, installed_model, transcription_path};
pub use selection::{SelectedModel, dictation_under_way, model_and_language, selected_model_of};

#[derive(Debug, Clone)]
pub struct HexClient<S> {
    sender: S,
    discovery_file: PathBuf,
    preference: ModelPreference,
}

impl<S: HttpSender> HexClient<S> {
    pub const fn new(sender: S, discovery_file: PathBuf) -> Self {
        Self {
            sender,
            discovery_file,
            preference: ModelPreference::Fastest,
        }
    }

    pub const fn with_the_selected_model(sender: S, discovery_file: PathBuf) -> Self {
        Self {
            sender,
            discovery_file,
            preference: ModelPreference::SelectedInHex,
        }
    }

    pub async fn transcribe(&self, pcm: &[u8], language: Option<&str>) -> Outcome<String> {
        let discovery = read_discovery(&self.discovery_file).await?;
        let models: Vec<HexModel> = self.list_models(&discovery).await?;
        let selected = self.selected_model(&discovery).await;
        let (model, language) = model_and_language(&models, selected.as_ref(), language)?;
        let path = transcription_path(model, language);
        let answer = self.post_segment(&discovery, &path, pcm).await?;
        transcript_of(&answer)
    }

    pub async fn transcribe_with_model(
        &self,
        pcm: &[u8],
        language: Option<&str>,
        model: &str,
    ) -> Outcome<String> {
        let discovery = read_discovery(&self.discovery_file).await?;
        let path = transcription_path(model, language);
        let answer = self.post_segment(&discovery, &path, pcm).await?;
        transcript_of(&answer)
    }

    pub async fn transcribe_when_free(
        &self,
        pcm: &[u8],
        language: Option<&str>,
        model: &str,
    ) -> Outcome<String> {
        let started = Instant::now();
        loop {
            let waited = started.elapsed();
            if waited < DICTATION_PRIORITY && self.dictation_under_way().await {
                tokio::time::sleep(RETRY_AFTER).await;
                continue;
            }
            match self.transcribe_with_model(pcm, language, model).await {
                Err(TranscriptionError::Busy) if waited < GIVE_UP_AFTER => {
                    tokio::time::sleep(RETRY_AFTER).await;
                }
                outcome => return outcome,
            }
        }
    }

    async fn dictation_under_way(&self) -> bool {
        let Ok(discovery) = read_discovery(&self.discovery_file).await else {
            return false;
        };
        let call = HexCall::sending_json(CONTROL_PATH, STATUS_COMMAND.into());
        self.exchange(&discovery, call)
            .await
            .is_ok_and(|(_, body)| dictation_under_way(&body))
    }

    async fn list_models(&self, discovery: &HexDiscovery) -> Outcome<Vec<HexModel>> {
        let (_, body) = self
            .exchange(discovery, HexCall::reading("/models"))
            .await?;
        serde_json::from_slice(&body).map_err(|error| malformed(&error))
    }

    async fn selected_model(&self, discovery: &HexDiscovery) -> Option<SelectedModel> {
        let call = (self.preference == ModelPreference::SelectedInHex)
            .then(|| HexCall::sending_json(CONTROL_PATH, STATUS_COMMAND.into()))?;
        let (_, body) = self.exchange(discovery, call).await.ok()?;
        selected_model_of(&body)
    }

    async fn post_segment(
        &self,
        discovery: &HexDiscovery,
        path: &str,
        pcm: &[u8],
    ) -> Outcome<Value> {
        let call = HexCall::sending_audio(path, wav_bytes(pcm));
        let (status, body) = self.exchange(discovery, call).await?;
        let answer: Value = serde_json::from_slice(&body).map_err(|error| malformed(&error))?;
        accepted(status, answer)
    }

    async fn exchange(
        &self,
        discovery: &HexDiscovery,
        call: HexCall<'_>,
    ) -> Outcome<(u16, Vec<u8>)> {
        let response = self.sender.send(call.request_to(discovery)).await?;
        Ok((response.status, response.body))
    }
}

async fn read_discovery(file: &Path) -> Outcome<HexDiscovery> {
    let text = tokio::fs::read_to_string(file)
        .await
        .map_err(|error| transport_failure(&error))?;
    let value: Value = serde_json::from_str(&text).map_err(|error| malformed(&error))?;
    discovery_of(&value)
}
