use avatar_live::conversation::{Admission, FOLLOW_UP_SECONDS};
use avatar_live::events::LiveEvent;
use proptest::prelude::*;

use super::super::fakes::Recorder;
use super::{Subject, named, said, speech, subject, words};

const QUESTION: &str = "how much is seven times eight";
const FOLLOW_UP: &str = "and times two";
const CHATTER: &str = "so anyway";

fn inside_the_window() -> impl Strategy<Value = f64> {
    0.0..FOLLOW_UP_SECONDS - 0.1
}

fn past_the_window() -> impl Strategy<Value = f64> {
    FOLLOW_UP_SECONDS + 0.1..300.0
}

fn either_side_of_the_window() -> impl Strategy<Value = f64> {
    prop_oneof![inside_the_window(), past_the_window()]
}

fn answered_for(seconds: u16, start: f64) -> Subject {
    let mut subject = subject(&Recorder::default());
    subject.admit(named(QUESTION), start);
    subject.admit(speech(seconds), start);
    subject
}

fn hears_a_reply_to(subject: &mut Subject, line: &str, now: f64) -> bool {
    subject.admit(said(line), now);
    subject.admit(words(), now) != Admission::Withheld
}

fn cut(spoken_over: bool) -> LiveEvent {
    if spoken_over {
        return said(CHATTER);
    }
    LiveEvent::Interrupted
}

proptest! {
    #[test]
    fn an_unnamed_line_is_answered_only_within_the_follow_up_window_after_the_answer_ends(
        start in 0.0..3600.0f64, seconds in 0u16..30, gap in either_side_of_the_window()
    ) {
        let mut subject = answered_for(seconds, start);
        let later = start + f64::from(seconds) + gap;
        let answered = hears_a_reply_to(&mut subject, FOLLOW_UP, later);
        prop_assert_eq!(answered, gap < FOLLOW_UP_SECONDS);
    }

    #[test]
    fn the_reply_to_a_follow_up_does_not_keep_the_window_open(
        start in 0.0..3600.0f64,
        seconds in 1u16..60,
        (first, later) in (inside_the_window(), past_the_window())
    ) {
        let mut subject = answered_for(0, start);
        prop_assert!(hears_a_reply_to(&mut subject, FOLLOW_UP, start + first));
        prop_assert_ne!(subject.admit(speech(seconds), start + first), Admission::Withheld);
        prop_assert!(!hears_a_reply_to(&mut subject, CHATTER, start + later));
    }

    #[test]
    fn an_answer_cut_short_counts_its_window_from_the_cut(
        start in 0.0..3600.0f64,
        seconds in 60u16..120,
        (heard, gap) in (0.0..5.0f64, FOLLOW_UP_SECONDS + 0.1..30.0),
        spoken_over in any::<bool>()
    ) {
        let mut subject = answered_for(seconds, start);
        subject.admit(cut(spoken_over), start + heard);
        prop_assert!(!hears_a_reply_to(&mut subject, CHATTER, start + heard + gap));
    }
}
