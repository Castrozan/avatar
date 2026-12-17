use super::energy::{energies_close, energy};
use crate::mel::to_audio;
use avatar_listening::fbank::{FilterbankFeatures, MEL_BINS, kaldi_filterbank};
use proptest::prelude::*;

const OFFSET_RELATIVE_TOLERANCE: f64 = 0.05;
const NOISE_ENERGY: f64 = 1e-6;
const CONDITIONED_ENERGY: f64 = 1e-3;
const GAIN_TOLERANCE: f32 = 1e-2;

fn energies_unchanged(left: f32, right: f32) -> bool {
    let (left, right) = (f64::from(left), f64::from(right));
    energies_close(left, right, OFFSET_RELATIVE_TOLERANCE, NOISE_ENERGY)
}

fn offsets_leave_energies_unchanged(
    first: &FilterbankFeatures,
    second: &FilterbankFeatures,
) -> bool {
    let pairs = first.values.iter().zip(&second.values);
    pairs
        .into_iter()
        .all(|(left, right)| energies_unchanged(*left, *right))
}

fn gain_adds_log_four_where_clear_of_noise(
    quiet: &FilterbankFeatures,
    loud: &FilterbankFeatures,
) -> bool {
    let clear = |pair: &(&f32, &f32)| {
        energy(f64::from(*pair.0)).min(energy(f64::from(*pair.1))) > CONDITIONED_ENERGY
    };
    let pairs = quiet.values.iter().zip(&loud.values);
    pairs
        .filter(clear)
        .all(|(left, right)| (right - left - 2.0 * std::f32::consts::LN_2).abs() < GAIN_TOLERANCE)
}

fn features_of(audio: &[f32]) -> Result<FilterbankFeatures, TestCaseError> {
    kaldi_filterbank(audio).ok_or_else(|| TestCaseError::fail("no features"))
}

proptest! {
    #[test]
    fn frame_count_rounds_the_length_to_the_nearest_hop(
        samples in proptest::collection::vec(-10_000_i16..=10_000, 80..4000),
    ) {
        let features = features_of(&to_audio(&samples))?;
        prop_assert_eq!(features.frames, (samples.len() + 80) / 160);
        prop_assert_eq!(features.values.len(), MEL_BINS * features.frames);
    }

    #[test]
    fn every_value_is_finite_and_above_the_floor(
        samples in proptest::collection::vec(-32_768_i16..=32_767, 80..2400),
    ) {
        let features = features_of(&to_audio(&samples))?;
        let floor = f32::EPSILON.ln();
        prop_assert!(features.values.iter().all(|value| value.is_finite() && *value >= floor));
    }

    #[test]
    fn constant_offsets_do_not_change_the_features(
        samples in proptest::collection::vec(-8_000_i16..=8_000, 800..1600),
        offset in -0.05_f32..0.05,
    ) {
        let audio = to_audio(&samples);
        let shifted: Vec<f32> = audio.iter().map(|value| value + offset).collect();
        let original = features_of(&audio)?;
        let offsetted = features_of(&shifted)?;
        prop_assert!(offsets_leave_energies_unchanged(&original, &offsetted));
    }

    #[test]
    fn doubling_the_gain_adds_the_natural_log_of_four_to_every_value(
        samples in proptest::collection::vec(-8_000_i16..=8_000, 800..1600),
    ) {
        let audio = to_audio(&samples);
        let doubled: Vec<f32> = audio.iter().map(|value| value * 2.0).collect();
        let original = features_of(&audio)?;
        let louder = features_of(&doubled)?;
        prop_assert!(gain_adds_log_four_where_clear_of_noise(&original, &louder));
    }

    #[test]
    fn silence_sits_at_the_floor(length in 80_usize..3000) {
        let features = features_of(&vec![0.0; length])?;
        let floor = f32::EPSILON.ln();
        prop_assert!(features.values.iter().all(|value| (value - floor).abs() < f32::EPSILON));
    }
}
