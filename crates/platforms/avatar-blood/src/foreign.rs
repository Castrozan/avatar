use std::ffi::{CStr, c_char};

unsafe extern "C" {
    fn avatar_blood_log_mel_features(
        audio: *const f32,
        audio_length: usize,
        features: *mut f32,
        features_length: usize,
    ) -> bool;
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

fn last_trap() -> String {
    let message = unsafe { CStr::from_ptr(avatar_blood_last_trap_msg()) };
    message.to_string_lossy().into_owned()
}
