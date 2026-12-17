use std::path::PathBuf;

use super::defaults::{TestResult, resolved};
use crate::{Asset, AssetLocations, ModelLocations, PageLocations, VoiceLocations};

const PAGES: [Asset; 3] = [Asset::RendererRoot, Asset::SeatPage, Asset::WakePage];
const VOICES: [Asset; 3] = [
    Asset::CharacterVoices,
    Asset::ServantCharacters,
    Asset::VoiceDirectory,
];
const MODELS: [Asset; 3] = [
    Asset::TurnModel,
    Asset::VoiceActivityModel,
    Asset::SpeakerModel,
];

fn named_after_setting(asset: Asset) -> PathBuf {
    PathBuf::from(format!("/{}", asset.setting()))
}

fn resolve_to_their_configured_locations(
    locations: &AssetLocations,
    assets: [Asset; 3],
) -> TestResult {
    for asset in assets {
        assert_eq!(resolved(asset, locations)?, named_after_setting(asset));
    }
    Ok(())
}

#[test]
fn every_page_resolves_to_the_location_configured_for_it() -> TestResult {
    let locations = AssetLocations {
        pages: PageLocations {
            renderer_root: Some(named_after_setting(Asset::RendererRoot)),
            seat_page: Some(named_after_setting(Asset::SeatPage)),
            wake_page: Some(named_after_setting(Asset::WakePage)),
        },
        ..AssetLocations::default()
    };
    resolve_to_their_configured_locations(&locations, PAGES)
}

#[test]
fn every_voice_asset_resolves_to_the_location_configured_for_it() -> TestResult {
    let locations = AssetLocations {
        voices: VoiceLocations {
            character_voices: Some(named_after_setting(Asset::CharacterVoices)),
            servant_characters: Some(named_after_setting(Asset::ServantCharacters)),
            voice_directory: Some(named_after_setting(Asset::VoiceDirectory)),
        },
        ..AssetLocations::default()
    };
    resolve_to_their_configured_locations(&locations, VOICES)
}

#[test]
fn every_model_resolves_to_the_location_configured_for_it() -> TestResult {
    let locations = AssetLocations {
        models: ModelLocations {
            turn_model: Some(named_after_setting(Asset::TurnModel)),
            voice_activity_model: Some(named_after_setting(Asset::VoiceActivityModel)),
            speaker_model: Some(named_after_setting(Asset::SpeakerModel)),
        },
        ..AssetLocations::default()
    };
    resolve_to_their_configured_locations(&locations, MODELS)
}
