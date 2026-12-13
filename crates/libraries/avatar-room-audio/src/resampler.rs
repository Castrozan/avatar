use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::num::NonZeroUsize;

use num_traits::AsPrimitive;
use rubato::{FftFixedIn, Resampler};

use crate::pcm::{decode_whole_samples, encode_samples};

const SHORTEST_BLOCK_FRAMES: usize = 160;
const BLOCK_PARTS: usize = 1;
const CHANNELS: usize = 1;

#[derive(Debug)]
pub struct ResamplingFailure(String);

impl Display for ResamplingFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for ResamplingFailure {}

fn failure(cause: impl Display) -> ResamplingFailure {
    ResamplingFailure(cause.to_string())
}

pub struct BandLimitedResampler {
    engine: FftFixedIn<f32>,
    pending: Vec<f32>,
}

impl BandLimitedResampler {
    pub fn new(
        source_rate: NonZeroUsize,
        target_rate: NonZeroUsize,
    ) -> Result<Self, ResamplingFailure> {
        let (source, target) = (source_rate.get(), target_rate.get());
        let block = SHORTEST_BLOCK_FRAMES * source.div_ceil(target);
        let engine = FftFixedIn::new(source, target, block, BLOCK_PARTS, CHANNELS);
        Ok(Self {
            engine: engine.map_err(failure)?,
            pending: Vec::new(),
        })
    }

    pub fn resample_pcm(&mut self, pcm: &[u8]) -> Result<Vec<u8>, ResamplingFailure> {
        let samples = decode_whole_samples(pcm).map_err(failure)?;
        Ok(encode_samples(&self.resample(&samples)?))
    }

    pub fn resample(&mut self, incoming: &[i16]) -> Result<Vec<i16>, ResamplingFailure> {
        let levels = incoming.iter().map(|sample| f32::from(*sample));
        self.pending.extend(levels);
        let whole_blocks = self.pending.len() / self.engine.input_frames_next();
        let blocks = (0..whole_blocks).map(|_| self.next_block_resampled());
        Ok(blocks.collect::<Result<Vec<_>, _>>()?.concat())
    }

    fn next_block_resampled(&mut self) -> Result<Vec<i16>, ResamplingFailure> {
        let frames = self.engine.input_frames_next();
        let block: Vec<f32> = self.pending.drain(..frames).collect();
        let channels = self.engine.process(&[block], None).map_err(failure)?;
        let levels = channels.into_iter().flatten();
        Ok(levels.map(|level| level.round().as_()).collect())
    }
}
