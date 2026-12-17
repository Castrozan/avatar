use super::energy::energies_close;
use super::signals::samples_of;
use crate::mel::to_audio;
use crate::support::{Outcome, count, number, replay_cases, rows};
use avatar_listening::fbank::{FilterbankFeatures, kaldi_filterbank};
use serde_json::Value;

const RELATIVE_ENERGY_TOLERANCE: f64 = 1e-3;
const ABSOLUTE_ENERGY_TOLERANCE: f64 = 1e-6;

fn matches_in_energy(actual: f32, expected: &Value) -> Result<bool, Box<dyn std::error::Error>> {
    Ok(energies_close(
        f64::from(actual),
        number(expected)?,
        RELATIVE_ENERGY_TOLERANCE,
        ABSOLUTE_ENERGY_TOLERANCE,
    ))
}

fn close(actual: &[f32], expected: &Value, name: &str) -> Outcome {
    let expected = rows(expected)?;
    assert_eq!(actual.len(), expected.len(), "{name} length");
    for (index, (left, right)) in actual.iter().zip(expected).enumerate() {
        let matches = matches_in_energy(*left, right)?;
        assert!(matches, "{name} value {index}: {left} vs {right}");
    }
    Ok(())
}

fn check_rows(case: &Value, features: &FilterbankFeatures, name: &str) -> Outcome {
    if let Some(expected) = case.get("all") {
        return close(&features.values, expected, name);
    }
    close(features.frame(0), &case["first"], name)?;
    close(features.frame(features.frames - 1), &case["last"], name)
}

fn replay(case: &Value) -> Outcome {
    let name = format!("{:?}", case["spec"]);
    let features = kaldi_filterbank(&to_audio(&samples_of(&case["spec"])?)).ok_or("no features")?;
    assert_eq!(features.frames, count(&case["frames"])?, "{name} frames");
    check_rows(case, &features, &name)
}

#[test]
fn every_oracle_case_matches_kaldi_native_fbank_with_sherpa_options() -> Outcome {
    replay_cases(
        "speaker_embedding/fixtures/kaldi_fbank.json",
        "cases",
        7,
        replay,
    )
}

#[test]
fn inputs_shorter_than_half_a_hop_have_no_features() {
    assert!(kaldi_filterbank(&[0.0; 79]).is_none());
    assert!(kaldi_filterbank(&[0.0; 80]).is_some());
}
