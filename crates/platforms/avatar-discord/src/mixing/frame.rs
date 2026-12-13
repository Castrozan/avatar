pub const FRAME_SAMPLES: usize = 320;

#[must_use]
pub fn mix<'voice>(voices: impl IntoIterator<Item = &'voice [i16]>) -> [i16; FRAME_SAMPLES] {
    let mut frame = [0_i16; FRAME_SAMPLES];
    for voice in voices {
        add(&mut frame, voice);
    }
    frame
}

fn add(frame: &mut [i16; FRAME_SAMPLES], voice: &[i16]) {
    for (sum, sample) in frame.iter_mut().zip(voice) {
        *sum = sum.saturating_add(*sample);
    }
}

#[must_use]
pub fn frame_bytes(frame: &[i16]) -> Vec<u8> {
    frame
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect()
}
