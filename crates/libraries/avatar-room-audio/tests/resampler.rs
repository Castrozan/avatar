use std::num::NonZeroUsize;

use avatar_room_audio::resampler::{BandLimitedResampler, ResamplingFailure};

fn seat_to_voice() -> Result<BandLimitedResampler, ResamplingFailure> {
    let rate = |value| NonZeroUsize::new(value).unwrap_or(NonZeroUsize::MIN);
    BandLimitedResampler::new(rate(16000), rate(24000))
}

#[test]
fn an_odd_byte_count_is_refused_instead_of_truncated() -> Result<(), ResamplingFailure> {
    assert!(seat_to_voice()?.resample_pcm(&[1, 2, 3]).is_err());
    Ok(())
}

#[test]
fn a_tenth_of_a_second_from_the_seat_becomes_a_tenth_of_a_second_of_voice()
-> Result<(), ResamplingFailure> {
    let voice = seat_to_voice()?.resample_pcm(&[0; 3200])?;
    assert_eq!(voice.len(), 4800);
    Ok(())
}
