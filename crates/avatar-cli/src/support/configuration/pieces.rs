use avatar_listening::mel::SpeechFeatures;
use serde::{Deserialize, Serialize};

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
}

impl PieceConfiguration {
    pub(crate) fn speech_features(&self) -> SpeechFeatures {
        match self.speech_features {
            Language::Rust => avatar_listening::mel::log_mel_features,
            #[cfg(feature = "blood")]
            Language::Blood => avatar_blood::log_mel_features,
        }
    }
}
