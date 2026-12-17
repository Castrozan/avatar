mod banks;
mod features;
mod frames;
mod spectrum;
mod window;

pub use features::{FilterbankFeatures, kaldi_filterbank};

pub const FRAME_LENGTH: usize = 400;
pub const FRAME_SHIFT: usize = 160;
pub const PADDED_LENGTH: usize = 512;
pub const MEL_BINS: usize = 80;
pub const SPECTRUM_BINS: usize = PADDED_LENGTH / 2;
