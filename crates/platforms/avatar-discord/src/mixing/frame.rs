pub const FRAME_SAMPLES: usize = 320;
pub const PCM_SAMPLE_BYTES: usize = 2;
pub const FLOAT_SAMPLE_BYTES: usize = 4;
const FULL_SCALE: f32 = 32768.0;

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

#[must_use]
pub fn float_bytes(pcm: &[u8]) -> Vec<u8> {
    let samples = pcm.chunks_exact(PCM_SAMPLE_BYTES);
    let levels = samples.map(|sample| f32::from(i16::from_le_bytes([sample[0], sample[1]])));
    levels
        .flat_map(|level| (level / FULL_SCALE).to_le_bytes())
        .collect()
}
