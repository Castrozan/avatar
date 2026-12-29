mod foreign;
mod voice_activity;

use avatar_listening::mel::{HOP_LENGTH, MEL_BANDS, MelFeatures};

pub use voice_activity::VoiceActivityModel;

#[must_use]
pub fn log_mel_features(audio: &[f32]) -> Option<MelFeatures> {
    let frames = audio.len() / HOP_LENGTH;
    if frames == 0 {
        return None;
    }
    let mut values = vec![0.0; MEL_BANDS * frames];
    foreign::fill_log_mel_features(audio, &mut values);
    Some(MelFeatures { frames, values })
}
