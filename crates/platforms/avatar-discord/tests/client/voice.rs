use std::io::Write;
use std::time::{Duration, Instant};

use avatar_discord::client::{LEAD, Pace, speak};
use avatar_discord::control::{Outcome, Refusal};
use proptest::prelude::*;

use super::support::{Checked, Scratch, recorded, recording_bridge};

const RATE: u32 = 24000;
const STREAMED: &[u8] = b"{\"command\":\"stream\",\"rate\":24000}\n\x01\x00\x02\x00";

fn steps() -> impl Strategy<Value = Vec<(u64, u64)>> {
    prop::collection::vec((0_u64..500, 1_u64..300), 1..40)
}

fn spoken(reply: &'static [u8]) -> Result<(Outcome, Vec<u8>), Box<dyn std::error::Error>> {
    let scratch = Scratch::new()?;
    let running = recording_bridge(&scratch.socket(), reply)?;
    let mut voice = speak(&scratch.socket(), RATE)?;
    voice.write_all(&[1, 0, 2, 0])?;
    Ok((voice.finish(), recorded(running)?))
}

#[test]
fn a_voice_follows_its_request_and_the_bridge_answers_when_it_ends() -> Checked {
    assert_eq!(
        spoken(b"{\"error\":null}\n")?,
        (Outcome::DONE, STREAMED.to_vec())
    );
    Ok(())
}

#[test]
fn a_refused_or_unanswered_voice_is_reported() -> Checked {
    let refused = Outcome::refused(Refusal::NotInACall);
    assert_eq!(spoken(b"{\"error\":\"not_in_a_call\"}\n")?.0, refused);
    let closed = Outcome::refused(Refusal::BridgeClosedTheConnection);
    assert_eq!(spoken(b"")?.0, closed);
    Ok(())
}

#[test]
fn there_is_no_voice_without_a_bridge() -> Checked {
    assert!(speak(&Scratch::new()?.socket(), RATE).is_err());
    Ok(())
}

proptest! {
    #[test]
    fn a_voice_is_never_written_further_ahead_than_its_lead(steps in steps()) {
        let mut pace = Pace::default();
        let mut now = Instant::now();
        let mut due = now;
        for (gap, length) in steps {
            now += Duration::from_millis(gap);
            now += pace.admit(now, Duration::from_millis(length));
            prop_assert!(due.saturating_duration_since(now) <= LEAD);
            due = due.max(now) + Duration::from_millis(length);
        }
    }

    #[test]
    fn a_voice_that_arrives_no_faster_than_it_plays_never_waits(lengths in prop::collection::vec(1_u64..300, 1..40)) {
        let mut pace = Pace::default();
        let mut now = Instant::now();
        for length in lengths {
            prop_assert_eq!(pace.admit(now, Duration::from_millis(length)), Duration::ZERO);
            now += Duration::from_millis(length);
        }
    }
}
