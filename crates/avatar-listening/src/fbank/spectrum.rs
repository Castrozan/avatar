use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};

use super::{PADDED_LENGTH, SPECTRUM_BINS};

pub(super) struct PowerSpectrum {
    transform: Arc<dyn RealToComplex<f32>>,
}

impl PowerSpectrum {
    pub(super) fn new() -> Self {
        Self {
            transform: RealFftPlanner::<f32>::new().plan_fft_forward(PADDED_LENGTH),
        }
    }

    pub(super) fn of(&self, frame: &mut [f32]) -> Option<Vec<f32>> {
        let mut spectrum = self.transform.make_output_vec();
        self.transform.process(frame, &mut spectrum).ok()?;
        Some(
            spectrum
                .iter()
                .take(SPECTRUM_BINS)
                .map(Complex::norm_sqr)
                .collect(),
        )
    }
}
