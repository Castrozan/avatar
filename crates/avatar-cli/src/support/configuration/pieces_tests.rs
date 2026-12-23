use std::error::Error;

use avatar_listening::mel::SpeechFeatures;

use super::Configuration;

type TestResult = Result<(), Box<dyn Error>>;

const BLOOD_FEATURES: &str = r#"{"pieces": {"speech_features": "blood"}}"#;

fn is_the_same_piece(chosen: SpeechFeatures, expected: SpeechFeatures) -> bool {
    std::ptr::fn_addr_eq(chosen, expected)
}

#[test]
fn rust_fills_every_piece_until_the_file_names_another_language() {
    let chosen = Configuration::default().pieces.speech_features();
    assert!(is_the_same_piece(
        chosen,
        avatar_listening::mel::log_mel_features
    ));
}

#[cfg(feature = "blood")]
#[test]
fn the_pieces_section_hands_the_speech_features_to_blood() -> TestResult {
    let configuration = Configuration::parse(BLOOD_FEATURES)?;
    assert!(is_the_same_piece(
        configuration.pieces.speech_features(),
        avatar_blood::log_mel_features
    ));
    assert_eq!(
        Configuration::parse(&configuration.render()?)?,
        configuration
    );
    Ok(())
}

#[cfg(not(feature = "blood"))]
#[test]
fn a_build_without_blood_refuses_a_blood_piece() -> TestResult {
    let refusal = Configuration::parse(BLOOD_FEATURES).err();
    let message = refusal.ok_or("a missing piece was accepted")?.to_string();
    assert!(message.contains("unknown variant `blood`"), "{message}");
    Ok(())
}
