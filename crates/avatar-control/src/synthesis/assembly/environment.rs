use std::path::{Path, PathBuf};

use avatar_assets::{Asset, AssetLocations};

use super::{
    CloudVoiceSettings, Configuration, LocalVoiceSettings, SpeechStack, SpeechVoiceSettings,
    assemble_speech_generator,
};
use crate::speech::spoken_language::SpokenLanguage;
use crate::synthesis::character::CharacterVoice;
use crate::synthesis::contract::SynthesisError;
use crate::synthesis::piper::prepare_output_root_directory;
use crate::synthesis::resilient::{LocalVoices, LocalVoicesByLanguage};

const MEDIA_SPEECH_PROGRAM: &str = "media-speech";
const PIPER_PROGRAM: &str = "piper";
const PORTUGUESE_KOKORO_VOICE: &str = "pf_dora";
const ENGLISH_KOKORO_VOICE: &str = "af_heart";
const ENGLISH_PIPER_VOICE: &str = "en_US-lessac-medium";

pub fn language_from_tag(tag: &str) -> Result<SpokenLanguage, SynthesisError> {
    match tag {
        "pt-br" => Ok(SpokenLanguage::PortugueseBrazil),
        "en-us" => Ok(SpokenLanguage::EnglishUs),
        other => Err(SynthesisError::Failed(format!("unknown language: {other}"))),
    }
}

pub async fn speech_generator_from_environment(
    settings: &SpeechVoiceSettings,
) -> Result<SpeechStack, SynthesisError> {
    let configuration = configuration_from_environment(settings).await?;
    prepare_output_root_directory(&configuration.local.output_root_directory).await?;
    assemble_speech_generator(&configuration)
}

async fn configuration_from_environment(
    settings: &SpeechVoiceSettings,
) -> Result<Configuration, SynthesisError> {
    let home = home_directory()?;
    Ok(Configuration {
        media_speech_program: PathBuf::from(MEDIA_SPEECH_PROGRAM),
        piper_program: PathBuf::from(PIPER_PROGRAM),
        cloud: cloud_settings(settings)?,
        local: local_settings(&home, settings),
        characters: read_characters(&settings.assets).await?,
    })
}

fn home_directory() -> Result<PathBuf, SynthesisError> {
    std::env::home_dir()
        .ok_or_else(|| SynthesisError::Failed("home directory is unknown".to_owned()))
}

fn cloud_settings(settings: &SpeechVoiceSettings) -> Result<CloudVoiceSettings, SynthesisError> {
    Ok(CloudVoiceSettings {
        api_key: settings.cloud_api_key.clone(),
        voice: settings.cloud_voice.clone(),
        language: language_from_tag(&settings.cloud_language)?,
    })
}

fn local_settings(home: &Path, settings: &SpeechVoiceSettings) -> LocalVoiceSettings {
    let voice_directory = avatar_assets::resolve(Asset::VoiceDirectory, &settings.assets);
    LocalVoiceSettings {
        output_root_directory: home.join(".cache").join("clever-avatar").join("tts"),
        voice_model_directory: voice_directory.unwrap_or_default(),
        by_language: local_voices(&settings.local_voice),
    }
}

fn local_voices(local_voice: &str) -> LocalVoicesByLanguage {
    LocalVoicesByLanguage {
        portuguese_brazil: LocalVoices {
            kokoro: PORTUGUESE_KOKORO_VOICE.to_owned(),
            piper: local_voice.to_owned(),
        },
        english_us: LocalVoices {
            kokoro: ENGLISH_KOKORO_VOICE.to_owned(),
            piper: ENGLISH_PIPER_VOICE.to_owned(),
        },
    }
}

async fn read_characters(assets: &AssetLocations) -> Result<Vec<CharacterVoice>, SynthesisError> {
    let path = avatar_assets::resolve(Asset::CharacterVoices, assets)?;
    let text = tokio::fs::read_to_string(path).await?;
    serde_json::from_str(&text).map_err(|error| SynthesisError::MalformedOutput(error.to_string()))
}
