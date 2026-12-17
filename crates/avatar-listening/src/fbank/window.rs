use std::sync::OnceLock;

use num_traits::AsPrimitive;

use super::FRAME_LENGTH;
use crate::numeric::count_as_f64;

const POVEY_EXPONENT: f64 = 0.85;

static POVEY: OnceLock<Vec<f32>> = OnceLock::new();

pub(super) fn povey_window() -> &'static [f32] {
    POVEY.get_or_init(build_povey)
}

fn build_povey() -> Vec<f32> {
    let step = std::f64::consts::TAU / count_as_f64(FRAME_LENGTH - 1);
    (0..FRAME_LENGTH)
        .map(|index| povey_weight(step * count_as_f64(index)))
        .collect()
}

fn povey_weight(angle: f64) -> f32 {
    (0.5 - 0.5 * angle.cos()).powf(POVEY_EXPONENT).as_()
}
