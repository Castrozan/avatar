use std::num::NonZeroUsize;

use avatar_room_audio::resampler::{BandLimitedResampler, ResamplingFailure};
use proptest::prelude::*;

const RATES: [usize; 6] = [8000, 16000, 22050, 24000, 44100, 48000];
const LONGEST_LAG_DIVISOR: usize = 10;

fn rate() -> impl Strategy<Value = usize> {
    proptest::sample::select(RATES.to_vec())
}

fn samples() -> impl Strategy<Value = Vec<i16>> {
    prop::collection::vec(any::<i16>(), 1..4000)
}

fn resampler(source: usize, target: usize) -> Result<BandLimitedResampler, ResamplingFailure> {
    let to_rate = |value: usize| NonZeroUsize::new(value).unwrap_or(NonZeroUsize::MIN);
    BandLimitedResampler::new(to_rate(source), to_rate(target))
}

proptest! {
    #[test]
    fn the_output_never_runs_ahead_of_the_rate_ratio_and_lags_under_a_tenth_of_a_second(
        source in rate(), target in rate(), input in samples()
    ) {
        let produced = resampler(source, target)?.resample(&input)?.len();
        let due = input.len() * target / source;
        prop_assert!(produced <= due);
        prop_assert!(due - produced <= target / LONGEST_LAG_DIVISOR);
    }

    #[test]
    fn cutting_the_stream_in_two_changes_nothing(
        source in rate(), target in rate(), input in samples(), cut in any::<usize>()
    ) {
        let whole = resampler(source, target)?.resample(&input)?;
        let (head, tail) = input.split_at(cut % (input.len() + 1));
        let mut streaming = resampler(source, target)?;
        let mut pieces = streaming.resample(head)?;
        pieces.extend(streaming.resample(tail)?);
        prop_assert_eq!(pieces, whole);
    }

    #[test]
    fn silence_stays_silent(source in rate(), target in rate(), length in 1usize..4000) {
        let produced = resampler(source, target)?.resample(&vec![0; length])?;
        prop_assert!(produced.iter().all(|sample| *sample == 0));
    }
}
