use std::sync::{Arc, Mutex, PoisonError};

use super::arithmetic::cosine_similarity;
use super::error::VoiceError;
use super::identifier::Embedder;
use super::storage::VoiceProfiles;
use crate::listener::capture::VoiceMatch;

struct Listened<Loaded> {
    embedder: Loaded,
    voices: Vec<Vec<f64>>,
}

pub struct ListenedVoices<Loaded>(Arc<Mutex<Listened<Loaded>>>);

impl<Loaded> Clone for ListenedVoices<Loaded> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}

pub fn enrolled_voices(
    profiles: &VoiceProfiles,
    names: &[String],
) -> Result<Vec<Vec<f64>>, VoiceError> {
    let mut voices = Vec::new();
    for name in names {
        voices.extend(profiles.load(name)?.map(|profile| profile.embedding));
    }
    Ok(voices)
}

impl<Loaded: Embedder> ListenedVoices<Loaded> {
    #[must_use]
    pub fn new(embedder: Loaded, voices: Vec<Vec<f64>>) -> Self {
        Self(Arc::new(Mutex::new(Listened { embedder, voices })))
    }

    pub fn match_only(&self, voices: Vec<Vec<f64>>) {
        let mut listened = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        listened.voices = voices;
    }
}

impl<Loaded: Embedder> VoiceMatch for ListenedVoices<Loaded> {
    fn similarity(&mut self, audio: &[u8]) -> Option<f64> {
        let mut listened = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let heard = listened.embedder.embed(audio).ok()?;
        let similarities = listened
            .voices
            .iter()
            .map(|voice| cosine_similarity(&heard, voice));
        similarities.reduce(f64::max)
    }
}
