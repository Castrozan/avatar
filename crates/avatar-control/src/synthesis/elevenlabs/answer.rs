use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;

use crate::speech::spoken_vowels::{AlignedCharacter, SpokenVowel, spoken_vowels};
use crate::synthesis::contract::SynthesisError;

#[derive(Debug, Deserialize)]
struct Piece {
    audio_base64: Option<String>,
    alignment: Option<Alignment>,
}

#[derive(Debug, Default, Deserialize)]
struct Alignment {
    characters: Vec<String>,
    character_start_times_seconds: Vec<f64>,
    character_end_times_seconds: Vec<f64>,
}

#[derive(Debug, Default)]
pub(super) struct Answer {
    pub samples: Vec<u8>,
    alignment: Alignment,
}

impl Answer {
    pub fn parse(spoken: &[u8]) -> Result<Self, SynthesisError> {
        let mut answer = Self::default();
        for piece in serde_json::Deserializer::from_slice(spoken).into_iter::<Piece>() {
            answer.add(piece.map_err(|error| malformed(&error))?)?;
        }
        if answer.samples.is_empty() {
            return Err(SynthesisError::MalformedOutput(
                "ElevenLabs sent no sound".to_owned(),
            ));
        }
        Ok(answer)
    }

    fn add(&mut self, piece: Piece) -> Result<(), SynthesisError> {
        let sound = piece.audio_base64.unwrap_or_default();
        STANDARD
            .decode_vec(sound, &mut self.samples)
            .map_err(|error| malformed(&error))?;
        let timed = piece.alignment.unwrap_or_default();
        let whole = &mut self.alignment;
        whole.characters.extend(timed.characters);
        whole
            .character_start_times_seconds
            .extend(timed.character_start_times_seconds);
        whole
            .character_end_times_seconds
            .extend(timed.character_end_times_seconds);
        Ok(())
    }

    pub fn vowels(&self) -> Vec<SpokenVowel> {
        let Alignment {
            characters,
            character_start_times_seconds: starts,
            character_end_times_seconds: ends,
        } = &self.alignment;
        let characters: Vec<_> = characters
            .iter()
            .zip(starts.iter().zip(ends))
            .map(|(text, (start, end))| AlignedCharacter {
                text,
                start: *start,
                end: *end,
            })
            .collect();
        spoken_vowels(&characters)
    }
}

fn malformed(error: &impl ToString) -> SynthesisError {
    SynthesisError::MalformedOutput(error.to_string())
}
