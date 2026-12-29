use std::path::Path;

use avatar_listening::barge_in::decision;
use avatar_listening::barge_in::voice_activity::VoiceActivity;
use avatar_listening::listener::onnx::{ModelLoadError, SileroModel};
use avatar_listening::mel::SpeechFeatures;
use serde::{Deserialize, Serialize};

pub(crate) type ScoredVoice = Box<dyn decision::VoiceActivity + Send>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Language {
    #[default]
    Rust,
    #[cfg(feature = "blood")]
    Blood,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct PieceConfiguration {
    pub(crate) speech_features: Language,
    pub(crate) voice_activity: Language,
}

impl PieceConfiguration {
    pub(crate) fn speech_features(&self) -> SpeechFeatures {
        match self.speech_features {
            Language::Rust => avatar_listening::mel::log_mel_features,
            #[cfg(feature = "blood")]
            Language::Blood => avatar_blood::log_mel_features,
        }
    }

    pub(crate) fn voice_activity(&self, model: &Path) -> Result<ScoredVoice, ModelLoadError> {
        Ok(match self.voice_activity {
            Language::Rust => Box::new(VoiceActivity::new(SileroModel::load(model)?)),
            #[cfg(feature = "blood")]
            Language::Blood => Box::new(VoiceActivity::new(
                avatar_blood::VoiceActivityModel::load(model)?,
            )),
        })
    }
}
