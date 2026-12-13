use std::f64::consts::TAU;
use std::num::NonZeroUsize;

use avatar_room_audio::resampler::{BandLimitedResampler, ResamplingFailure};
use num_traits::AsPrimitive;
use proptest::prelude::*;

const RATES: [u32; 6] = [8000, 16000, 22050, 24000, 44100, 48000];
const AMPLITUDE: f64 = 12000.0;
const TOLERANCE: f64 = 0.01 * AMPLITUDE;

struct Measured {
    level: f64,
    residue: f64,
}

fn rate() -> impl Strategy<Value = u32> {
    proptest::sample::select(RATES.to_vec())
}

fn span(count: u32) -> usize {
    usize::try_from(count).unwrap_or_default()
}

fn rate_of(rate: u32) -> NonZeroUsize {
    NonZeroUsize::new(span(rate)).unwrap_or(NonZeroUsize::MIN)
}

fn angle(frequency: u32, rate: u32, index: u32) -> f64 {
    TAU * f64::from(frequency) * f64::from(index) / f64::from(rate)
}

fn one_second_tone(frequency: u32, rate: u32) -> Vec<i16> {
    let level = |index| (AMPLITUDE * angle(frequency, rate, index).sin()).round();
    (0..rate).map(|index| level(index).as_()).collect()
}

fn resampled(source: u32, target: u32, input: &[i16]) -> Result<Vec<i16>, ResamplingFailure> {
    BandLimitedResampler::new(rate_of(source), rate_of(target))?.resample(input)
}

fn settled_half_second(output: &[i16], rate: u32) -> &[i16] {
    let (skipped, kept) = (span(rate / 4), span(rate / 2));
    output.get(skipped..skipped + kept).unwrap_or_default()
}

fn projection(window: &[i16], frequency: u32, rate: u32, wave: fn(f64) -> f64) -> f64 {
    let indexed = (0u32..).zip(window);
    let products =
        indexed.map(|(index, sample)| f64::from(*sample) * wave(angle(frequency, rate, index)));
    2.0 * products.sum::<f64>() / f64::from(rate / 2)
}

fn power(window: &[i16], rate: u32) -> f64 {
    let squares = window.iter().map(|sample| f64::from(*sample).powi(2));
    squares.sum::<f64>() / f64::from(rate / 2)
}

fn measured(window: &[i16], frequency: u32, rate: u32) -> Measured {
    let cosine = projection(window, frequency, rate, f64::cos);
    let sine = projection(window, frequency, rate, f64::sin);
    let level = cosine.hypot(sine);
    let residue = (power(window, rate) - level * level / 2.0).max(0.0).sqrt();
    Measured { level, residue }
}

fn even_frequency_in_the_passband(source: u32, target: u32, permille: u32) -> u32 {
    let lower_nyquist = source.min(target) / 2;
    lower_nyquist * permille / 1000 / 2 * 2
}

proptest! {
    #[test]
    fn a_tone_keeps_its_level_and_gains_no_other_frequency(
        source in rate(), target in rate(), permille in 20u32..700
    ) {
        let frequency = even_frequency_in_the_passband(source, target, permille);
        let output = resampled(source, target, &one_second_tone(frequency, source))?;
        let window = settled_half_second(&output, target);
        prop_assert_eq!(window.len(), span(target / 2));
        let heard = measured(window, frequency, target);
        prop_assert!((heard.level - AMPLITUDE).abs() <= TOLERANCE, "level {}", heard.level);
        prop_assert!(heard.residue <= TOLERANCE, "residue {}", heard.residue);
    }
}
