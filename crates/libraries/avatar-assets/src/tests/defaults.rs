use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;

use crate::{Asset, AssetLocations, ordinary_word_paths, resolve_in};

pub(super) type TestResult = Result<(), Box<dyn std::error::Error>>;

pub(super) fn locations_over(directory: &tempfile::TempDir) -> AssetLocations {
    AssetLocations {
        data_directory: Some(directory.path().to_path_buf()),
        ..AssetLocations::default()
    }
}

pub(super) fn no_environment() -> HashMap<String, OsString> {
    HashMap::new()
}

pub(super) fn resolved(asset: Asset, locations: &AssetLocations) -> io::Result<PathBuf> {
    resolve_in(asset, locations, &no_environment())
}

#[test]
fn a_configured_location_wins_and_writes_nothing() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut locations = locations_over(&directory);
    locations.pages.renderer_root = Some(PathBuf::from("/chosen"));
    let root = resolved(Asset::RendererRoot, &locations)?;
    assert_eq!(root.to_str(), Some("/chosen"));
    assert_eq!(fs::read_dir(directory.path())?.count(), 0);
    Ok(())
}

#[test]
fn without_locations_the_renderer_comes_from_the_embedded_files() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = locations_over(&directory);
    let root = resolved(Asset::RendererRoot, &locations)?;
    assert!(root.join("index.html").is_file());
    assert!(root.join("renderer.js").is_file());
    assert!(root.join("portraits/jarvis.jpeg").is_file());
    let catalog: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(root.join("characters.json"))?)?;
    assert_eq!(catalog[0]["name"], "darkness-shibu");
    Ok(())
}

#[test]
fn without_locations_the_pages_come_from_the_embedded_files() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = locations_over(&directory);
    let seat = resolved(Asset::SeatPage, &locations)?;
    let wake = resolved(Asset::WakePage, &locations)?;
    assert!(seat.join("seat.js").is_file());
    assert!(wake.join("wake-capture.js").is_file());
    Ok(())
}

#[test]
fn without_locations_the_cast_comes_from_the_embedded_tables() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = locations_over(&directory);
    let voices = resolved(Asset::CharacterVoices, &locations)?;
    let servants = resolved(Asset::ServantCharacters, &locations)?;
    let table: Vec<serde_json::Value> = serde_json::from_str(&fs::read_to_string(voices)?)?;
    assert!(table.iter().all(|entry| entry["cloudVoice"].is_string()));
    assert!(fs::read_to_string(servants)?.contains("Achilles | sakurada-fumiriya"));
    Ok(())
}

#[test]
fn the_voice_directory_defaults_under_the_data_directory() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = locations_over(&directory);
    let voices = resolved(Asset::VoiceDirectory, &locations)?;
    assert_eq!(voices, directory.path().join("voices"));
    Ok(())
}

#[test]
fn ordinary_words_default_to_the_downloaded_frequency_lists() -> TestResult {
    let directory = tempfile::tempdir()?;
    let paths = ordinary_word_paths(&locations_over(&directory), &no_environment());
    assert_eq!(paths.split(':').count(), 2);
    assert!(paths.contains(&*directory.path().to_string_lossy()));
    Ok(())
}

#[test]
fn configured_ordinary_words_win() -> TestResult {
    let directory = tempfile::tempdir()?;
    let locations = AssetLocations {
        ordinary_words: vec![PathBuf::from("/a"), PathBuf::from("/b")],
        ..locations_over(&directory)
    };
    assert_eq!(ordinary_word_paths(&locations, &no_environment()), "/a:/b");
    Ok(())
}
