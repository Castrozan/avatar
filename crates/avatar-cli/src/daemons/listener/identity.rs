use std::path::PathBuf;

use avatar_assets::{Asset, AssetLocations};
use avatar_listening::listener::onnx::CampPlusLoader;
use avatar_listening::listener::speaker_identity::{
    SpeakerIdentification, VoiceProfiles, configured_identifier, voices_directory,
};

pub(crate) fn voice_profiles() -> VoiceProfiles {
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
    let state_home = std::env::var("XDG_STATE_HOME").ok();
    VoiceProfiles::new(voices_directory(state_home.as_deref(), &home))
}

pub(super) fn identifier_for(
    enabled: bool,
    locations: &AssetLocations,
) -> Box<dyn SpeakerIdentification> {
    let model = avatar_assets::resolve(Asset::SpeakerModel, locations)
        .ok()
        .map(|path| path.to_string_lossy().into_owned());
    configured_identifier(enabled, voice_profiles(), model, CampPlusLoader)
}
