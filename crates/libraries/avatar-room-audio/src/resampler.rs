use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::num::NonZeroUsize;

use avatar_fourier::BlockResampler;
use num_traits::AsPrimitive;

use crate::pcm::{decode_whole_samples, encode_samples};

const SHORTEST_BLOCK_FRAMES: usize = 160;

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
    engine: BlockResampler,
    pending: Vec<f32>,
}

impl BandLimitedResampler {
    pub fn new(
        source_rate: NonZeroUsize,
        target_rate: NonZeroUsize,
    ) -> Result<Self, ResamplingFailure> {
        let (source, target) = (source_rate.get(), target_rate.get());
        let block = SHORTEST_BLOCK_FRAMES * source.div_ceil(target);
        let engine = BlockResampler::new(source, target, block);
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
        let whole_blocks = self.pending.len() / self.engine.block_frames();
        let blocks = (0..whole_blocks).map(|_| self.next_block_resampled());
        Ok(blocks.collect::<Result<Vec<_>, _>>()?.concat())
    }

    fn next_block_resampled(&mut self) -> Result<Vec<i16>, ResamplingFailure> {
        let frames = self.engine.block_frames();
        let block: Vec<f32> = self.pending.drain(..frames).collect();
        let levels = self.engine.resample(&block).map_err(failure)?;
        Ok(levels.iter().map(|level| level.round().as_()).collect())
    }
}
