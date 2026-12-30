use crate::synthesis::contract::SynthesisError;

const SAMPLE_RATE: u32 = 24_000;
const BYTES_PER_SAMPLE: u16 = 2;
const BYTE_RATE: u32 = 48_000;
const HEADER_AFTER_SIZE: u32 = 36;

pub(super) fn duration_seconds(samples: &[u8]) -> Result<f64, SynthesisError> {
    Ok(f64::from(length_of(samples)?) / f64::from(BYTE_RATE))
}

pub(super) fn file_of(samples: &[u8]) -> Result<Vec<u8>, SynthesisError> {
    let length = length_of(samples)?;
    let mut file = b"RIFF".to_vec();
    file.extend((length + HEADER_AFTER_SIZE).to_le_bytes());
    file.extend(b"WAVEfmt ");
    file.extend(16_u32.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(1_u16.to_le_bytes());
    file.extend(SAMPLE_RATE.to_le_bytes());
    file.extend(BYTE_RATE.to_le_bytes());
    file.extend(BYTES_PER_SAMPLE.to_le_bytes());
    file.extend((BYTES_PER_SAMPLE * 8).to_le_bytes());
    file.extend(b"data");
    file.extend(length.to_le_bytes());
    file.extend(samples);
    Ok(file)
}

fn length_of(samples: &[u8]) -> Result<u32, SynthesisError> {
    u32::try_from(samples.len())
        .ok()
        .filter(|length| length.is_multiple_of(u32::from(BYTES_PER_SAMPLE)))
        .filter(|length| *length <= u32::MAX - HEADER_AFTER_SIZE)
        .ok_or_else(|| SynthesisError::MalformedOutput("ElevenLabs sent broken sound".to_owned()))
}
