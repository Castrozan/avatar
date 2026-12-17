use super::MEL_BINS;
use super::banks::mel_energies;
use super::frames::{conditioned_frame, frame_count};
use super::spectrum::PowerSpectrum;

#[derive(Debug, Clone, PartialEq)]
pub struct FilterbankFeatures {
    pub frames: usize,
    pub values: Vec<f32>,
}

impl FilterbankFeatures {
    #[must_use]
    pub fn frame(&self, frame: usize) -> &[f32] {
        &self.values[frame * MEL_BINS..(frame + 1) * MEL_BINS]
    }
}

#[must_use]
pub fn kaldi_filterbank(samples: &[f32]) -> Option<FilterbankFeatures> {
    let frames = frame_count(samples.len());
    let spectrum = PowerSpectrum::new();
    let rows: Option<Vec<Vec<f32>>> = (0..frames)
        .map(|frame| log_mel_row(&spectrum, samples, frame))
        .collect();
    let values = rows?.concat();
    (frames > 0).then_some(FilterbankFeatures { frames, values })
}

fn log_mel_row(spectrum: &PowerSpectrum, samples: &[f32], frame: usize) -> Option<Vec<f32>> {
    let power = spectrum.of(&mut conditioned_frame(samples, frame))?;
    Some(
        mel_energies(&power)
            .into_iter()
            .map(|energy| energy.max(f32::EPSILON).ln())
            .collect(),
    )
}
