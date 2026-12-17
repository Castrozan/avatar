use std::error::Error;
use std::path::PathBuf;

use avatar_assets::{AssetLocations, ModelLocations, PageLocations, VoiceLocations};

use super::Configuration;

pub(super) type TestResult = Result<(), Box<dyn Error>>;

pub(super) const CONFIGURED: &str = r#"{
  "assets": {"data_directory": "/d", "renderer_root": "/r", "seat_page": "/s",
             "wake_page": "/w", "character_voices": "/cv", "servant_characters": "/sc",
             "turn_model": "/tm", "voice_activity_model": "/vm", "speaker_model": "/sm",
             "voice_directory": "/vd", "ordinary_words": ["/o1", "/o2"]},
  "voice": {"cloud_voice": "nova", "cloud_language": "en-us", "local_voice": "en_US-lessac-medium"},
  "ports": {"websocket": 9001, "http": 9002, "renderer": 9003},
  "camera": {"device": "/dev/video20"}
}"#;

fn path(text: &str) -> PathBuf {
    PathBuf::from(text)
}

#[test]
fn the_data_directory_and_the_ordinary_words_come_from_the_assets_section() -> TestResult {
    let locations = Configuration::parse(CONFIGURED)?.asset_locations();
    assert_eq!(locations.data_directory, Some(path("/d")));
    assert_eq!(locations.ordinary_words, [path("/o1"), path("/o2")]);
    Ok(())
}

#[test]
fn the_pages_come_from_the_assets_section() -> TestResult {
    let pages = Configuration::parse(CONFIGURED)?.asset_locations().pages;
    let expected = PageLocations {
        renderer_root: Some(path("/r")),
        seat_page: Some(path("/s")),
        wake_page: Some(path("/w")),
    };
    assert_eq!(pages, expected);
    Ok(())
}

#[test]
fn the_voice_assets_come_from_the_assets_section() -> TestResult {
    let voices = Configuration::parse(CONFIGURED)?.asset_locations().voices;
    let expected = VoiceLocations {
        character_voices: Some(path("/cv")),
        servant_characters: Some(path("/sc")),
        voice_directory: Some(path("/vd")),
    };
    assert_eq!(voices, expected);
    Ok(())
}

#[test]
fn the_models_come_from_the_assets_section() -> TestResult {
    let models = Configuration::parse(CONFIGURED)?.asset_locations().models;
    let expected = ModelLocations {
        turn_model: Some(path("/tm")),
        voice_activity_model: Some(path("/vm")),
        speaker_model: Some(path("/sm")),
    };
    assert_eq!(models, expected);
    Ok(())
}

#[test]
fn an_empty_configuration_leaves_every_asset_to_its_default() {
    assert_eq!(
        Configuration::default().asset_locations(),
        AssetLocations::default()
    );
}
