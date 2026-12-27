use avatar_fourier::{ForwardTransform, plan_single_precision};

use super::{PADDED_LENGTH, SPECTRUM_BINS};

pub(super) struct PowerSpectrum {
    transform: ForwardTransform<f32>,
}

impl PowerSpectrum {
    pub(super) fn new() -> Self {
        Self {
            transform: plan_single_precision(PADDED_LENGTH),
        }
    }

    pub(super) fn of(&self, frame: &mut [f32]) -> Option<Vec<f32>> {
        let mut power = self.transform.power(frame)?;
        power.truncate(SPECTRUM_BINS);
        Some(power)
    }
}
