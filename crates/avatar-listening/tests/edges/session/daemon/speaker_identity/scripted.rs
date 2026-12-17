use std::collections::VecDeque;

use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_listening::listener::speaker_identity::{
    Embedder, EmbedderLoader, Heard, SpeakerIdentification, SpeakerIdentifier, VoiceProfiles,
};

pub(super) const ENROLLED: [f64; 2] = [1.0, 0.0];

struct Silent;

impl Diagnostics for Silent {
    fn note(&mut self, _line: &str) {}
}

pub(super) struct Scripted(VecDeque<Vec<f64>>);

impl Embedder for Scripted {
    fn embed(&mut self, _segment: &[u8]) -> Result<Vec<f64>, String> {
        self.0
            .pop_front()
            .ok_or_else(|| "script ran out".to_owned())
    }
}

pub(super) struct ScriptedLoader(Vec<Vec<f64>>);

impl EmbedderLoader for ScriptedLoader {
    type Loaded = Scripted;

    fn load(&mut self, _model_path: &str) -> Result<Scripted, String> {
        Ok(Scripted(std::mem::take(&mut self.0).into()))
    }
}

pub(super) type Failure = Box<dyn std::error::Error>;

pub(super) fn identifier_hearing(
    embeddings: Vec<Vec<f64>>,
) -> Result<(SpeakerIdentifier<ScriptedLoader>, tempfile::TempDir), Failure> {
    let root = tempfile::tempdir()?;
    let profiles = VoiceProfiles::new(root.path());
    profiles.save("ana", &ENROLLED, 3)?;
    let loader = ScriptedLoader(embeddings);
    let identifier = SpeakerIdentifier::new(Some("model.onnx".to_owned()), profiles, loader);
    Ok((identifier, root))
}

pub(super) fn hear(
    identifier: &mut SpeakerIdentifier<ScriptedLoader>,
    segment_bytes: usize,
) -> Heard {
    identifier.identify(&vec![0; segment_bytes], &mut Silent)
}
