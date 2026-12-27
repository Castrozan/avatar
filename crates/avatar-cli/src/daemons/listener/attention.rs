use avatar_assets::{Asset, resolve};
use avatar_listening::listener::capture::{Attention, EveryVoice, KnownVoices};
use avatar_listening::listener::daemon::ListenerConfiguration;
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_listening::listener::onnx::{CampPlusEmbedder, CampPlusLoader};
use avatar_listening::listener::speaker_identity::{
    EmbedderLoader, ListenedVoices, VoiceProfiles, enrolled_voices,
};

use super::identity::voice_profiles;
use super::notes::StandardErrorNotes;
use crate::support::configuration::Configuration;

pub(super) type RoomVoices = ListenedVoices<CampPlusEmbedder>;

fn embedder_of(avatar: &Configuration) -> Result<CampPlusEmbedder, String> {
    let model = resolve(Asset::SpeakerModel, &avatar.asset_locations())
        .map_err(|error| error.to_string())?;
    CampPlusLoader.load(&model.to_string_lossy())
}

pub(crate) fn listened_profiles(
    profiles: &VoiceProfiles,
    names: &[String],
) -> Result<Vec<Vec<f64>>, String> {
    let voices = enrolled_voices(profiles, names).map_err(|error| error.to_string())?;
    if voices.is_empty() {
        return Err(format!("no voice of {} is enrolled", names.join(" or ")));
    }
    Ok(voices)
}

fn listened(avatar: &Configuration) -> Result<RoomVoices, String> {
    let voices = listened_profiles(&voice_profiles(), &avatar.voice.listen_only_to)?;
    Ok(ListenedVoices::new(embedder_of(avatar)?, voices))
}

pub(super) fn listened_voices(
    configuration: &ListenerConfiguration,
    avatar: &Configuration,
) -> Option<RoomVoices> {
    if avatar.voice.listen_only_to.is_empty() || !configuration.hears_a_room_conversation() {
        return None;
    }
    let voices = listened(avatar);
    if let Err(reason) = &voices {
        StandardErrorNotes.note(&format!("Hearing everyone in the room: {reason}"));
    }
    voices.ok()
}

pub(super) fn attention_to(voices: Option<&RoomVoices>) -> Box<dyn Attention> {
    match voices {
        Some(voices) => Box::new(KnownVoices::new(voices.clone())),
        None => Box::new(EveryVoice),
    }
}
