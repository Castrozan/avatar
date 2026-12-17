use crate::fbank::{FilterbankFeatures, MEL_BINS, kaldi_filterbank};
use crate::numeric::count_as_f32;
use crate::pcm::samples_of;

const SAMPLE_SCALE: f32 = 32_768.0;

pub(super) fn embedding_features(segment: &[u8]) -> Option<FilterbankFeatures> {
    let audio: Vec<f32> = samples_of(segment)
        .into_iter()
        .map(|sample| f32::from(sample) / SAMPLE_SCALE)
        .collect();
    let mut features = kaldi_filterbank(&audio)?;
    subtract_band_means(&mut features);
    Some(features)
}

fn subtract_band_means(features: &mut FilterbankFeatures) {
    let means = band_means(features);
    for row in features.values.chunks_exact_mut(MEL_BINS) {
        row.iter_mut()
            .zip(&means)
            .for_each(|(value, mean)| *value -= mean);
    }
}

fn band_means(features: &FilterbankFeatures) -> Vec<f32> {
    let frames = count_as_f32(features.frames);
    (0..MEL_BINS)
        .map(|band| column_sum(features, band) / frames)
        .collect()
}

fn column_sum(features: &FilterbankFeatures, band: usize) -> f32 {
    features.values.iter().skip(band).step_by(MEL_BINS).sum()
}
