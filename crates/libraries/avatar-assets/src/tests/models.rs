use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use super::defaults::{TestResult, locations_over, resolved};
use crate::Asset;

const MODELS: [(Asset, &str); 3] = [
    (Asset::TurnModel, "models/smart-turn-v3.2-cpu.onnx"),
    (Asset::VoiceActivityModel, "models/silero_vad.onnx"),
    (Asset::SpeakerModel, "models/speaker-embedding.onnx"),
];

#[test]
fn a_missing_model_points_at_the_setup_command() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = locations_over(&directory);
    for (asset, _) in MODELS {
        let error = resolved(asset, &locations).err().ok_or("found")?;
        assert_eq!(error.kind(), ErrorKind::NotFound);
        assert!(error.to_string().contains("avatar setup"));
        assert!(error.to_string().contains(asset.setting()));
    }
    Ok(())
}

#[test]
fn a_model_in_the_data_directory_is_found_without_locations() -> TestResult {
    let directory = tempfile::tempdir()?;
    fs::create_dir_all(directory.path().join("models"))?;
    let locations = locations_over(&directory);
    for (asset, relative) in MODELS {
        let expected = directory.path().join(relative);
        fs::write(&expected, b"model")?;
        assert_eq!(resolved(asset, &locations)?, expected);
    }
    Ok(())
}

#[test]
fn a_configured_model_wins_over_the_data_directory() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut locations = locations_over(&directory);
    locations.models.turn_model = Some(PathBuf::from("/store/turn.onnx"));
    let path = resolved(Asset::TurnModel, &locations)?;
    assert_eq!(path.to_str(), Some("/store/turn.onnx"));
    Ok(())
}

const ASSETS: [Asset; 9] = [
    Asset::RendererRoot,
    Asset::SeatPage,
    Asset::WakePage,
    Asset::CharacterVoices,
    Asset::ServantCharacters,
    Asset::TurnModel,
    Asset::VoiceActivityModel,
    Asset::SpeakerModel,
    Asset::VoiceDirectory,
];

#[test]
fn every_asset_setting_is_distinct_and_in_the_assets_section() {
    let mut names: Vec<_> = ASSETS.iter().map(|asset| asset.setting()).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), ASSETS.len());
    assert!(names.iter().all(|name| name.starts_with("assets.")));
}
