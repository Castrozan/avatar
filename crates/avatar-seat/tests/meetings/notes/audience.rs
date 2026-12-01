use avatar_seat::meetings::notes::audience::{Audience, Listener};
use proptest::prelude::*;

proptest! {
    #[test]
    fn latest_sample_at_or_before_speech_decides(
        samples in proptest::collection::vec((0.0f64..100.0, any::<bool>()), 0..10),
        speech_time in 0.0f64..100.0,
    ) {
        let mut audience = Audience::default();
        for (time, muted) in &samples {
            audience.record(*time, *muted);
        }
        let expected = samples.iter().filter(|(time, _)| *time <= speech_time)
            .max_by(|left, right| left.0.total_cmp(&right.0))
            .map(|(_, muted)| if *muted { Listener::NoteTaker } else { Listener::Call });
        prop_assert_eq!(audience.listener_at(speech_time), expected);
    }
}

#[test]
fn names_the_listeners() {
    assert_eq!(Listener::NoteTaker.name(), "note_taker");
    assert_eq!(Listener::Call.name(), "call");
}
