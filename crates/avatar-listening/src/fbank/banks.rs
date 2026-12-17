use std::sync::OnceLock;

use super::{MEL_BINS, PADDED_LENGTH, SPECTRUM_BINS};
use crate::numeric::count_as_f32;

const SAMPLE_RATE_HERTZ: f32 = 16_000.0;
const LOW_FREQUENCY_HERTZ: f32 = 20.0;
const HIGH_FREQUENCY_HERTZ: f32 = 7_600.0;

static BANKS: OnceLock<Vec<Vec<f32>>> = OnceLock::new();

pub(super) fn mel_energies(spectrum: &[f32]) -> Vec<f32> {
    BANKS
        .get_or_init(build_banks)
        .iter()
        .map(|bank| {
            bank.iter()
                .zip(spectrum)
                .map(|(weight, power)| weight * power)
                .sum()
        })
        .collect()
}

fn mel_scale(frequency: f32) -> f32 {
    1127.0 * (1.0 + frequency / 700.0).ln()
}

fn build_banks() -> Vec<Vec<f32>> {
    let low = mel_scale(LOW_FREQUENCY_HERTZ);
    let delta = (mel_scale(HIGH_FREQUENCY_HERTZ) - low) / count_as_f32(MEL_BINS + 1);
    (0..MEL_BINS)
        .map(|bin| triangle(|step| low + count_as_f32(bin + step) * delta))
        .collect()
}

fn triangle(edge: impl Fn(usize) -> f32) -> Vec<f32> {
    let (left, center, right) = (edge(0), edge(1), edge(2));
    let bin_width = SAMPLE_RATE_HERTZ / count_as_f32(PADDED_LENGTH);
    (0..SPECTRUM_BINS)
        .map(|index| {
            weight(
                mel_scale(bin_width * count_as_f32(index)),
                [left, center, right],
            )
        })
        .collect()
}

fn weight(mel: f32, [left, center, right]: [f32; 3]) -> f32 {
    if mel <= left || mel >= right {
        return 0.0;
    }
    if mel <= center {
        return (mel - left) / (center - left);
    }
    (right - mel) / (right - center)
}
