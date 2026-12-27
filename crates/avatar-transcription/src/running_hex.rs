use std::path::Path;

use crate::blood_hex::BloodHex;
use crate::error::{Outcome, TranscriptionError};
use crate::hex::HexClient;
use crate::http::HttpSender;

#[derive(Debug, Clone)]
pub struct RunningHex<S> {
    classic: HexClient<S>,
    blood: BloodHex,
}

impl<S: HttpSender> RunningHex<S> {
    #[must_use]
    pub fn new(classic: HexClient<S>, home: &Path) -> Self {
        Self {
            classic,
            blood: BloodHex::of_home(home),
        }
    }

    pub async fn transcribe(&self, pcm: &[u8], language: Option<&str>) -> Outcome<String> {
        match self.classic.transcribe(pcm, language).await {
            Err(TranscriptionError::Unreachable(_)) if self.blood.is_open() => {
                self.blood.transcribe(pcm).await
            }
            Err(TranscriptionError::Unreachable(reason)) => Err(TranscriptionError::Unreachable(
                format!("no Hex edition is running ({reason})"),
            )),
            outcome => outcome,
        }
    }
}
