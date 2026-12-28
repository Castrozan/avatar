use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use avatar_assets::{Asset, resolve};
use avatar_listening::listener::capture::{
    Attention, EveryVoice, Ignored, KNOWN_SIMILARITY, Kept, KnownVoices, Notice,
};
use avatar_listening::listener::diagnostics::Diagnostics;
use avatar_listening::listener::onnx::{CampPlusEmbedder, CampPlusLoader};
use avatar_listening::listener::speaker_identity::{
    EmbedderLoader, ListenedVoices, RoomHearing, VoiceProfiles, enrolled_voices,
};

use avatar_listening::speech_segmenter::{FRAME_SECONDS, SPEECH_LEVEL, SpeechSegmenter};

use super::identity::voice_profiles;
use super::notes::StandardErrorNotes;
use crate::support::configuration::Configuration;

type RoomVoices = ListenedVoices<CampPlusEmbedder>;

const FULL_SCALE: f64 = 32_768.0;
const CHOICE_REREAD_SECONDS: f64 = 1.0;

fn embedder_of(avatar: &Configuration) -> Result<CampPlusEmbedder, String> {
    let model = resolve(Asset::SpeakerModel, &avatar.asset_locations())
        .map_err(|error| error.to_string())?;
    CampPlusLoader.load(&model.to_string_lossy())
}

pub(crate) fn listened_profiles(
    profiles: &VoiceProfiles,
    names: &[String],
) -> Result<Vec<Vec<f64>>, String> {
    let voices = enrolled_voices(profiles, names).map_err(|error| error.to_string())?;
    if voices.is_empty() {
        return Err(format!("no voice of {} is enrolled", names.join(" or ")));
    }
    Ok(voices)
}

pub(crate) fn chosen_names<'names>(
    hearing: &'names RoomHearing,
    configured: &'names [String],
) -> &'names [String] {
    hearing.voices.as_deref().unwrap_or(configured)
}

fn chosen_voices(
    hearing: &RoomHearing,
    configured: &[String],
) -> Result<Option<Vec<Vec<f64>>>, String> {
    let names = chosen_names(hearing, configured);
    if names.is_empty() {
        return Ok(None);
    }
    listened_profiles(&voice_profiles(), names).map(Some)
}

fn note_hearing_everyone(reason: &str) {
    StandardErrorNotes.note(&format!("Hearing everyone in the room: {reason}"));
}

pub(super) fn note_unmet_choice(avatar: &Configuration, directory: &Path) {
    let voices = RoomHearing::chosen(directory)
        .map_err(|error| error.to_string())
        .and_then(|chosen| chosen_voices(&chosen, &avatar.voice.listen_only_to));
    if let Err(reason) = voices {
        note_hearing_everyone(&reason);
    }
}

#[derive(Clone)]
pub(super) struct RoomEars {
    voices: RoomVoices,
    directory: PathBuf,
    configured: Vec<String>,
    pub(super) marks_strangers: Arc<AtomicBool>,
}

struct RoomAttention {
    ears: RoomEars,
    known: KnownVoices<RoomVoices>,
    hears_everyone: bool,
    quietest: f64,
    seconds_until_reread: f64,
    failure: Option<String>,
}

impl RoomAttention {
    fn new(ears: RoomEars) -> Self {
        Self {
            known: KnownVoices::new(ears.voices.clone(), KNOWN_SIMILARITY),
            ears,
            hears_everyone: true,
            quietest: SPEECH_LEVEL,
            seconds_until_reread: 0.0,
            failure: None,
        }
    }

    fn note_failure(&mut self, failure: Option<String>) {
        if failure != self.failure {
            if let Some(reason) = &failure {
                note_hearing_everyone(reason);
            }
            self.failure = failure;
        }
    }

    fn follow_the_choice(&mut self) {
        self.seconds_until_reread = CHOICE_REREAD_SECONDS;
        let chosen = RoomHearing::chosen(&self.ears.directory).map_err(|error| error.to_string());
        let hearing = chosen.as_ref().cloned().unwrap_or_default();
        let voices = chosen.and_then(|chosen| chosen_voices(&chosen, &self.ears.configured));
        self.note_failure(voices.as_ref().err().cloned());
        let known = voices.ok().flatten();
        self.hears_everyone = known.is_none();
        self.ears
            .marks_strangers
            .store(self.hears_everyone, Ordering::Relaxed);
        self.known
            .need(hearing.strictness.unwrap_or(KNOWN_SIMILARITY));
        self.quietest = hearing.quietest_decibels.map_or(SPEECH_LEVEL, |decibels| {
            FULL_SCALE * 10_f64.powf(decibels / 20.0)
        });
        if let Some(voices) = known {
            self.ears.voices.match_only(voices);
        }
    }
}

impl Attention for RoomAttention {
    fn quietest_level(&mut self) -> f64 {
        self.seconds_until_reread -= FRAME_SECONDS;
        if self.seconds_until_reread <= 0.0 {
            self.follow_the_choice();
        }
        self.quietest
    }

    fn begin_segment(&mut self) {
        self.follow_the_choice();
        self.known.begin_segment();
    }

    fn hear(&mut self, segment: &SpeechSegmenter) -> Notice {
        if self.hears_everyone {
            return EveryVoice.hear(segment);
        }
        self.known.hear(segment)
    }

    fn trusts_the_voice(&self) -> bool {
        self.hears_everyone || self.known.trusts_the_voice()
    }

    fn kept(&mut self, segment: Vec<u8>) -> Result<Kept, Ignored> {
        if self.hears_everyone {
            return EveryVoice.kept(segment);
        }
        self.known.kept(segment)
    }
}

pub(super) fn room_ears(avatar: &Configuration, directory: &Path) -> Option<RoomEars> {
    let embedder = embedder_of(avatar);
    if let Err(reason) = &embedder {
        note_hearing_everyone(reason);
    }
    Some(RoomEars {
        voices: ListenedVoices::new(embedder.ok()?, Vec::new()),
        directory: directory.to_path_buf(),
        configured: avatar.voice.listen_only_to.clone(),
        marks_strangers: Arc::default(),
    })
}

pub(super) fn attention_to(ears: Option<&RoomEars>) -> Box<dyn Attention> {
    match ears {
        Some(ears) => Box::new(RoomAttention::new(ears.clone())),
        None => Box::new(EveryVoice),
    }
}
