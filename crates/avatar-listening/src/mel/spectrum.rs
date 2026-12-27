use std::sync::OnceLock;

use avatar_fourier::{ForwardTransform, plan_double_precision};

use super::FFT_SIZE;

static TRANSFORM: OnceLock<ForwardTransform<f64>> = OnceLock::new();

pub(super) fn power_spectrum(mut frame: Vec<f64>) -> Option<Vec<f64>> {
    TRANSFORM
        .get_or_init(|| plan_double_precision(FFT_SIZE))
        .power(&mut frame)
}
