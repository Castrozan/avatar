mod audience;
mod frame;

pub use audience::{Audience, Speaker, heard, speaker};
pub use frame::{FRAME_SAMPLES, frame_bytes, mix};
