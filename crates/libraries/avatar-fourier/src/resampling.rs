use rubato::{FftFixedIn, ResampleError, Resampler, ResamplerConstructionError};

const BLOCK_PARTS: usize = 1;
const CHANNELS: usize = 1;

pub struct BlockResampler(FftFixedIn<f32>);

impl BlockResampler {
    pub fn new(
        source_rate: usize,
        target_rate: usize,
        block_frames: usize,
    ) -> Result<Self, ResamplerConstructionError> {
        FftFixedIn::new(
            source_rate,
            target_rate,
            block_frames,
            BLOCK_PARTS,
            CHANNELS,
        )
        .map(Self)
    }

    #[must_use]
    pub fn block_frames(&self) -> usize {
        self.0.input_frames_next()
    }

    pub fn resample(&mut self, block: &[f32]) -> Result<Vec<f32>, ResampleError> {
        let channels = self.0.process(&[block], None)?;
        Ok(channels.into_iter().flatten().collect())
    }
}
