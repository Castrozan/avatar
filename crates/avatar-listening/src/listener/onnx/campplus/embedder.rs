use std::path::Path;
use std::thread;

use tract_onnx::prelude::{
    Datum, Framework, InferenceFact, InferenceModelExt, IntoRunnable, IntoTValue, RunnableModel,
    Tensor, TractResult, TypedFact, TypedOp, onnx, tvec,
};

use super::input::embedding_features;
use super::windows::{LONG_WINDOW_FRAMES, SHORT_WINDOW_FRAMES, window_starts, window_values};
use crate::fbank::{FilterbankFeatures, MEL_BINS};
use crate::listener::speaker_identity::{Embedder, EmbedderLoader, mean_vector, unit_vector};

type Runnable = std::sync::Arc<RunnableModel<TypedFact, Box<dyn TypedOp>>>;

struct WindowNetwork {
    length: usize,
    runnable: Runnable,
}

pub struct CampPlusEmbedder {
    short: WindowNetwork,
    long: WindowNetwork,
}

pub struct CampPlusLoader;

fn compile(path: &Path, length: usize) -> TractResult<Runnable> {
    let mut model = onnx().model_for_path(path)?;
    let fact = InferenceFact::dt_shape(f32::datum_type(), [1, length, MEL_BINS]);
    model.set_input_fact(0, fact)?;
    model.into_optimized()?.into_runnable()
}

impl WindowNetwork {
    fn load(path: &Path, length: usize) -> Result<Self, String> {
        compile(path, length)
            .map(|runnable| Self { length, runnable })
            .map_err(|error| format!("cannot load the speaker model: {error:?}"))
    }

    fn infer(&self, values: &[f32]) -> TractResult<Vec<f64>> {
        let input = Tensor::from_shape(&[1, self.length, MEL_BINS], values)?;
        let outputs = self.runnable.run(tvec!(input.into_tvalue()))?;
        let embedding = outputs[0].try_as_plain_ram()?.as_slice::<f32>()?;
        Ok(embedding.iter().map(|value| f64::from(*value)).collect())
    }

    fn unit_embeddings(&self, features: &FilterbankFeatures) -> Result<Vec<Vec<f64>>, String> {
        window_starts(features.frames, self.length)
            .into_iter()
            .map(|start| self.infer(&window_values(features, start, self.length)))
            .map(|embedding| embedding.map(|vector| unit_vector(&vector)))
            .collect::<TractResult<_>>()
            .map_err(|error| format!("cannot embed the segment: {error:?}"))
    }
}

impl EmbedderLoader for CampPlusLoader {
    type Loaded = CampPlusEmbedder;

    fn load(&mut self, model_path: &str) -> Result<CampPlusEmbedder, String> {
        let path = Path::new(model_path);
        let (short, long) = thread::scope(|scope| {
            let short = scope.spawn(|| WindowNetwork::load(path, SHORT_WINDOW_FRAMES));
            let long = WindowNetwork::load(path, LONG_WINDOW_FRAMES);
            (short.join(), long)
        });
        Ok(CampPlusEmbedder {
            short: short.map_err(|_| "loading the speaker model panicked".to_owned())??,
            long: long?,
        })
    }
}

impl CampPlusEmbedder {
    fn window_for(&self, frames: usize) -> &WindowNetwork {
        [&self.short, &self.long]
            .into_iter()
            .find(|window| window.length >= frames)
            .unwrap_or(&self.long)
    }
}

impl Embedder for CampPlusEmbedder {
    fn embed(&mut self, segment: &[u8]) -> Result<Vec<f64>, String> {
        let features =
            embedding_features(segment).ok_or("the segment is too short to embed".to_owned())?;
        let embeddings = self
            .window_for(features.frames)
            .unit_embeddings(&features)?;
        Ok(mean_vector(&embeddings))
    }
}
