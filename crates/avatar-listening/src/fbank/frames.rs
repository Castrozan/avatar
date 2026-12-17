use super::window::povey_window;
use super::{FRAME_LENGTH, FRAME_SHIFT, PADDED_LENGTH};
use crate::numeric::count_as_f32;

const PREEMPHASIS: f32 = 0.97;
const LEADING_CONTEXT: usize = (FRAME_LENGTH - FRAME_SHIFT) / 2;

pub(super) fn frame_count(sample_count: usize) -> usize {
    (sample_count + FRAME_SHIFT / 2) / FRAME_SHIFT
}

pub(super) fn conditioned_frame(samples: &[f32], frame: usize) -> Vec<f32> {
    let mut window = reflected_window(samples, frame);
    remove_mean(&mut window);
    let emphasized = preemphasize(&window);
    let mut padded: Vec<f32> = emphasized
        .iter()
        .zip(povey_window())
        .map(|(value, weight)| value * weight)
        .collect();
    padded.resize(PADDED_LENGTH, 0.0);
    padded
}

fn reflected_window(samples: &[f32], frame: usize) -> Vec<f32> {
    (0..FRAME_LENGTH)
        .map(|offset| samples[reflected_index(frame * FRAME_SHIFT + offset, samples.len())])
        .collect()
}

fn reflected_index(shifted: usize, length: usize) -> usize {
    let period = 2 * length;
    let phase = (shifted + period * (LEADING_CONTEXT / period + 1) - LEADING_CONTEXT) % period;
    if phase < length {
        return phase;
    }
    period - 1 - phase
}

fn remove_mean(window: &mut [f32]) {
    let mean = window.iter().sum::<f32>() / count_as_f32(window.len());
    for value in window {
        *value -= mean;
    }
}

fn preemphasize(window: &[f32]) -> Vec<f32> {
    let previous = std::iter::once(&window[0]).chain(window);
    window
        .iter()
        .zip(previous)
        .map(|(value, before)| value - PREEMPHASIS * before)
        .collect()
}
