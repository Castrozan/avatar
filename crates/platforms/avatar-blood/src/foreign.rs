use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn avatar_blood_log_mel_features(
        audio: *const f32,
        audio_length: usize,
        features: *mut f32,
        features_length: usize,
    ) -> bool;
    fn avatar_blood_score_voice(
        weights: *const f32,
        weights_length: usize,
        stream: *mut f32,
        stream_length: usize,
        samples: *const f32,
        samples_length: usize,
        chances: *mut f32,
        chances_length: usize,
    ) -> u32;
    fn avatar_blood_last_trap_msg() -> *const c_char;
}

pub(crate) fn fill_log_mel_features(audio: &[f32], features: &mut [f32]) {
    let completed = unsafe {
        avatar_blood_log_mel_features(
            audio.as_ptr(),
            audio.len(),
            features.as_mut_ptr(),
            features.len(),
        )
    };
    assert!(completed, "Blood stopped: {}", last_trap());
}

pub(crate) fn score_voice(weights: &[f32], stream: &mut [f32], frame: &[f32]) -> f32 {
    let mut chance = [f32::NAN];
    let status = unsafe {
        avatar_blood_score_voice(
            weights.as_ptr(),
            weights.len(),
            stream.as_mut_ptr(),
            stream.len(),
            frame.as_ptr(),
            frame.len(),
            chance.as_mut_ptr(),
            chance.len(),
        )
    };
    assert!(
        status == 0 && !chance[0].is_nan(),
        "Blood could not score a voice frame: status {status}, {}",
        last_trap()
    );
    chance[0]
}

fn last_trap() -> String {
    let message = unsafe { CStr::from_ptr(avatar_blood_last_trap_msg()) };
    message.to_string_lossy().into_owned()
}
