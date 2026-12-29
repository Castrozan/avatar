mod fourier_tables;
mod tensors;
mod weights;

use std::path::Path;

use avatar_listening::barge_in::voice_activity::{CONTEXT_SAMPLES, VoiceModel};
use avatar_listening::listener::onnx::ModelLoadError;

use crate::foreign;
use weights::Weights;

const RECURRENT_VALUES: usize = 256;

pub struct VoiceActivityModel {
    weights: Weights,
    stream: [f32; CONTEXT_SAMPLES + RECURRENT_VALUES],
}

impl VoiceActivityModel {
    pub fn load(path: &Path) -> Result<Self, ModelLoadError> {
        let tensors = tensors::sixteen_kilohertz(path)
            .map_err(|error| ModelLoadError(format!("{error:?}")))?;
        Ok(Self {
            weights: Weights::pack(&tensors)?,
            stream: [0.0; CONTEXT_SAMPLES + RECURRENT_VALUES],
        })
    }
}

impl VoiceModel for VoiceActivityModel {
    fn reset(&mut self) {
        self.stream.fill(0.0);
    }

    fn speech_probability(&mut self, model_input: &[f32]) -> f32 {
        let (context, frame) = model_input.split_at(CONTEXT_SAMPLES);
        self.stream[..CONTEXT_SAMPLES].copy_from_slice(context);
        foreign::score_voice(self.weights.as_slice(), &mut self.stream, frame)
    }
}
