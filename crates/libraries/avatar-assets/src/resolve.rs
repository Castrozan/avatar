use std::io;
use std::path::PathBuf;

use crate::platform::environment::{Environment, ProcessEnvironment};
use crate::platform::locations::AssetLocations;
use crate::prepare;

const SETTINGS: [&str; 9] = [
    "assets.renderer_root",
    "assets.seat_page",
    "assets.wake_page",
    "assets.character_voices",
    "assets.servant_characters",
    "assets.turn_model",
    "assets.voice_activity_model",
    "assets.speaker_model",
    "assets.voice_directory",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asset {
    RendererRoot,
    SeatPage,
    WakePage,
    CharacterVoices,
    ServantCharacters,
    TurnModel,
    VoiceActivityModel,
    SpeakerModel,
    VoiceDirectory,
}

impl Asset {
    #[must_use]
    pub fn setting(self) -> &'static str {
        SETTINGS[self as usize]
    }

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::TurnModel => "turn model",
            Self::VoiceActivityModel => "voice activity model",
            Self::SpeakerModel => "speaker model",
            _ => "asset",
        }
    }
}

pub fn resolve(asset: Asset, locations: &AssetLocations) -> io::Result<PathBuf> {
    resolve_in(asset, locations, &ProcessEnvironment)
}

pub fn resolve_in(
    asset: Asset,
    locations: &AssetLocations,
    environment: &impl Environment,
) -> io::Result<PathBuf> {
    match locations.chosen(asset) {
        Some(chosen) => Ok(chosen.to_path_buf()),
        None => prepare::default_for(asset, &locations.data(environment)),
    }
}

#[must_use]
pub fn ordinary_word_paths(locations: &AssetLocations, environment: &impl Environment) -> String {
    if locations.ordinary_words.is_empty() {
        return prepare::word_paths(&locations.data(environment));
    }
    let chosen = locations
        .ordinary_words
        .iter()
        .map(|path| path.to_string_lossy());
    chosen.collect::<Vec<_>>().join(":")
}
