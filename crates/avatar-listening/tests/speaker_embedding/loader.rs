use crate::support::Outcome;
use avatar_listening::listener::onnx::CampPlusLoader;
use avatar_listening::listener::speaker_identity::EmbedderLoader;

#[test]
fn a_missing_model_file_is_a_load_error() {
    assert!(CampPlusLoader.load("/nonexistent/speaker.onnx").is_err());
}

#[test]
fn a_file_that_is_not_an_onnx_model_is_a_load_error() -> Outcome {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("speaker.onnx");
    std::fs::write(&path, b"not a model")?;
    assert!(CampPlusLoader.load(path.to_str().ok_or("path")?).is_err());
    Ok(())
}
