use crate::fbank::FilterbankFeatures;

pub(super) const SHORT_WINDOW_FRAMES: usize = 150;
pub(super) const LONG_WINDOW_FRAMES: usize = 200;
const MAXIMUM_WINDOWS: usize = 4;
const FRAMES_PER_WINDOW: usize = 250;

pub(super) fn window_starts(frames: usize, length: usize) -> Vec<usize> {
    let count = frames.div_ceil(FRAMES_PER_WINDOW).min(MAXIMUM_WINDOWS);
    if frames <= length {
        return vec![0];
    }
    if count == 1 {
        return vec![(frames - length) / 2];
    }
    (0..count)
        .map(|index| index * (frames - length) / (count - 1))
        .collect()
}

pub(super) fn window_values(
    features: &FilterbankFeatures,
    start: usize,
    length: usize,
) -> Vec<f32> {
    (start..start + length)
        .flat_map(|index| features.frame(reflected(index, features.frames)))
        .copied()
        .collect()
}

fn reflected(index: usize, frames: usize) -> usize {
    let position = index % (2 * frames);
    if position < frames {
        position
    } else {
        2 * frames - 1 - position
    }
}
