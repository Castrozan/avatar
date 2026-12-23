use std::sync::{Arc, OnceLock};

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};

use super::FFT_SIZE;

static TRANSFORM: OnceLock<Arc<dyn RealToComplex<f64>>> = OnceLock::new();

fn transform() -> &'static dyn RealToComplex<f64> {
    TRANSFORM
        .get_or_init(|| RealFftPlanner::new().plan_fft_forward(FFT_SIZE))
        .as_ref()
}

pub(super) fn power_spectrum(mut frame: Vec<f64>) -> Option<Vec<f64>> {
    let mut spectrum = transform().make_output_vec();
    transform().process(&mut frame, &mut spectrum).ok()?;
    Some(spectrum.iter().map(Complex::norm_sqr).collect())
}
