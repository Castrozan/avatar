use std::path::{Path, PathBuf};

use crate::resolve::Asset;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageLocations {
    pub renderer_root: Option<PathBuf>,
    pub seat_page: Option<PathBuf>,
    pub wake_page: Option<PathBuf>,
}

impl PageLocations {
    pub(crate) fn chosen(&self, asset: Asset) -> Option<&Path> {
        match asset {
            Asset::RendererRoot => self.renderer_root.as_deref(),
            Asset::SeatPage => self.seat_page.as_deref(),
            Asset::WakePage => self.wake_page.as_deref(),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VoiceLocations {
    pub character_voices: Option<PathBuf>,
    pub servant_characters: Option<PathBuf>,
    pub voice_directory: Option<PathBuf>,
}

impl VoiceLocations {
    pub(crate) fn chosen(&self, asset: Asset) -> Option<&Path> {
        match asset {
            Asset::CharacterVoices => self.character_voices.as_deref(),
            Asset::ServantCharacters => self.servant_characters.as_deref(),
            Asset::VoiceDirectory => self.voice_directory.as_deref(),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelLocations {
    pub turn_model: Option<PathBuf>,
    pub voice_activity_model: Option<PathBuf>,
    pub speaker_model: Option<PathBuf>,
}

impl ModelLocations {
    pub(crate) fn chosen(&self, asset: Asset) -> Option<&Path> {
        match asset {
            Asset::TurnModel => self.turn_model.as_deref(),
            Asset::VoiceActivityModel => self.voice_activity_model.as_deref(),
            Asset::SpeakerModel => self.speaker_model.as_deref(),
            _ => None,
        }
    }
}
