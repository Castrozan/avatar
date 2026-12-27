use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};

pub struct ForwardTransform<Sample>(Arc<dyn RealToComplex<Sample>>);

#[must_use]
pub fn plan_single_precision(length: usize) -> ForwardTransform<f32> {
    ForwardTransform(RealFftPlanner::<f32>::new().plan_fft_forward(length))
}

#[must_use]
pub fn plan_double_precision(length: usize) -> ForwardTransform<f64> {
    ForwardTransform(RealFftPlanner::<f64>::new().plan_fft_forward(length))
}

impl ForwardTransform<f32> {
    #[must_use]
    pub fn power(&self, frame: &mut [f32]) -> Option<Vec<f32>> {
        let mut spectrum = self.0.make_output_vec();
        self.0.process(frame, &mut spectrum).ok()?;
        Some(spectrum.iter().map(Complex::norm_sqr).collect())
    }
}

impl ForwardTransform<f64> {
    #[must_use]
    pub fn power(&self, frame: &mut [f64]) -> Option<Vec<f64>> {
        let mut spectrum = self.0.make_output_vec();
        self.0.process(frame, &mut spectrum).ok()?;
        Some(spectrum.iter().map(Complex::norm_sqr).collect())
    }
}
