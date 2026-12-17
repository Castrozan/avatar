use crate::support::{count, lcg_samples, number, text};
use num_traits::AsPrimitive;
use serde_json::Value;

const SAMPLE_RATE: f64 = 16_000.0;
const HARMONICS: u32 = 20;
const VOICED_AMPLITUDE: f64 = 6_000.0;
const TONE_AMPLITUDE: f64 = 8_000.0;
const SYLLABLE_HERTZ: f64 = 3.0;

fn time_of(index: usize) -> f64 {
    f64::from(u32::try_from(index).unwrap_or_default()) / SAMPLE_RATE
}

fn tone_samples(hertz: f64, length: usize) -> Vec<i16> {
    (0..length)
        .map(|index| {
            let angle = std::f64::consts::TAU * hertz * time_of(index);
            (TONE_AMPLITUDE * angle.sin()).as_()
        })
        .collect()
}

fn voiced_sample(fundamental: f64, time: f64) -> f64 {
    let harmonics: f64 = (1..=HARMONICS)
        .map(|harmonic| {
            let order = f64::from(harmonic);
            (std::f64::consts::TAU * fundamental * order * time).sin() / order
        })
        .sum();
    let syllable = 0.5 + 0.5 * (std::f64::consts::TAU * SYLLABLE_HERTZ * time).sin();
    VOICED_AMPLITUDE * harmonics * syllable
}

fn voiced_samples(fundamental: f64, length: usize) -> Vec<i16> {
    (0..length)
        .map(|index| voiced_sample(fundamental, time_of(index)).as_())
        .collect()
}

pub(super) fn samples_of(spec: &Value) -> Result<Vec<i16>, Box<dyn std::error::Error>> {
    let length = count(&spec["samples"])?;
    match text(&spec["kind"])? {
        "lcg" => lcg_samples(spec["seed"].as_u64().ok_or("seed")?, length),
        "tone" => Ok(tone_samples(number(&spec["hertz"])?, length)),
        "voiced" => Ok(voiced_samples(number(&spec["hertz"])?, length)),
        _ => Ok(vec![
            i16::try_from(spec["value"].as_i64().ok_or("value")?)?;
            length
        ]),
    }
}
