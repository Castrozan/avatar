mod doubles;
mod drivers;

use doubles::{expected_events, names_of};
use drivers::{Scenario, drain_with, drain_with_late_capture};
use proptest::prelude::*;

const SLOW_RECORDING: Scenario = Scenario {
    length: 10,
    seconds_each: 2.0,
    drain_seconds: 5.0,
    runs_before_stop: -1,
};

proptest! {
    #[test]
    fn every_queued_segment_is_recorded_once_in_order_after_stop(
        length in 0_usize..40,
        runs_before_stop in 0_i64..45,
    ) {
        let scenario = Scenario { length, seconds_each: 0.0, drain_seconds: 7.0, runs_before_stop };
        let drained = drain_with(&scenario);
        prop_assert_eq!(drained.sources, names_of(length));
        prop_assert_eq!(drained.events, expected_events(length));
        prop_assert!(drained.notes.is_empty());
    }
}

#[test]
fn slow_recording_stops_at_the_bound_and_notes_what_was_dropped() {
    let drained = drain_with(&SLOW_RECORDING);
    assert_eq!(drained.sources, names_of(3));
    assert_eq!(drained.events, expected_events(3));
    assert_eq!(
        drained.notes,
        ["Stopped recording after 5 seconds; dropped 7 queued segments"]
    );
}

#[test]
fn a_segment_a_capture_hands_over_while_stopping_is_still_recorded() {
    let drained = drain_with_late_capture();
    assert_eq!(drained.sources, ["source-late"]);
    assert!(drained.notes.is_empty());
}
