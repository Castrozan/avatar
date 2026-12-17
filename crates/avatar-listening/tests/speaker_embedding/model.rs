use std::path::PathBuf;

use super::signals::samples_of;
use crate::support::{Outcome, fixture, number, pcm_of, rows};
use avatar_listening::listener::onnx::{CampPlusEmbedder, CampPlusLoader};
use avatar_listening::listener::speaker_identity::{Embedder, EmbedderLoader, cosine_similarity};

const VARIABLE: &str = "AVATAR_TEST_SPEAKER_MODEL";
const STORE_PATH: &str = "/nix/store/d5mgd14k475jqn0lwrvqly8fmmwfhyfq-3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx";
const MINIMUM_SIMILARITY: f64 = 0.99;

fn model_path() -> Option<PathBuf> {
    let path = std::env::var_os(VARIABLE).map_or_else(|| PathBuf::from(STORE_PATH), PathBuf::from);
    path.is_file().then_some(path)
}

fn reference_of(case: &serde_json::Value) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    rows(&case["embedding"])?.iter().map(number).collect()
}

fn assert_matches_reference(embedder: &mut CampPlusEmbedder, case: &serde_json::Value) -> Outcome {
    let pcm = pcm_of(&samples_of(&case["spec"])?);
    let similarity = cosine_similarity(&embedder.embed(&pcm)?, &reference_of(case)?);
    assert!(
        similarity >= MINIMUM_SIMILARITY,
        "{:?}: {similarity}",
        case["spec"]
    );
    Ok(())
}

fn loaded_embedder() -> Result<Option<CampPlusEmbedder>, Box<dyn std::error::Error>> {
    let Some(path) = model_path() else {
        return Ok(None);
    };
    Ok(Some(CampPlusLoader.load(path.to_str().ok_or("path")?)?))
}

#[test]
fn embeddings_match_the_sherpa_onnx_reference_on_synthetic_voices() -> Outcome {
    let Some(mut embedder) = loaded_embedder()? else {
        return Ok(());
    };
    for case in rows(&fixture("speaker_embedding/fixtures/sherpa_embeddings.json")?["cases"])? {
        assert_matches_reference(&mut embedder, case)?;
    }
    Ok(())
}
