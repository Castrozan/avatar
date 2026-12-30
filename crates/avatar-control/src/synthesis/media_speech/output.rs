use std::path::PathBuf;

use serde::Deserialize;

use crate::synthesis::contract::SynthesisError;

#[derive(Debug, Deserialize)]
pub struct MediaSpeechOutput {
    pub audio: MediaAudio,
}

#[derive(Debug, Deserialize)]
pub struct MediaAudio {
    pub path: PathBuf,
    pub duration_seconds: f64,
}

impl MediaSpeechOutput {
    pub fn parse(bytes: &[u8]) -> Result<Self, SynthesisError> {
        serde_json::from_slice(bytes)
            .map_err(|error| SynthesisError::MalformedOutput(error.to_string()))
    }
}
