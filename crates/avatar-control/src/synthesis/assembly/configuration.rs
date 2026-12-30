use std::path::PathBuf;

use avatar_assets::AssetLocations;

use crate::speech::spoken_language::SpokenLanguage;
use crate::synthesis::character::CharacterVoice;
use crate::synthesis::resilient::LocalVoicesByLanguage;

#[derive(Debug, Clone)]
pub struct Configuration {
    pub media_speech_program: PathBuf,
    pub piper_program: PathBuf,
    pub cloud: CloudVoiceSettings,
    pub local: LocalVoiceSettings,
    pub characters: Vec<CharacterVoice>,
}

#[derive(Debug, Clone)]
pub struct CloudVoiceSettings {
    pub api_key: String,
    pub voice: String,
    pub language: SpokenLanguage,
}

#[derive(Debug, Clone)]
pub struct LocalVoiceSettings {
    pub output_root_directory: PathBuf,
    pub voice_model_directory: PathBuf,
    pub by_language: LocalVoicesByLanguage,
}

#[derive(Debug, Clone)]
pub struct SpeechVoiceSettings {
    pub assets: AssetLocations,
    pub cloud_api_key: String,
    pub cloud_voice: String,
    pub cloud_language: String,
    pub local_voice: String,
}
