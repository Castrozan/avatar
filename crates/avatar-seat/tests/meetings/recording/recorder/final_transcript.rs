use avatar_seat::meetings::recording::recorder::Ending;
use avatar_transcript::archive::line::SpeakerSource;
use avatar_transcript::archive::utterance::HeardUtterance;

use super::script::{Script, call_for, utterance};
use super::world::run;

fn heard_again() -> Vec<HeardUtterance> {
    vec![
        utterance(0, (100.0, 100.5), "meeting", "Zibble, wobber").heard,
        utterance(0, (103.0, 103.5), "human", "quix").heard,
    ]
}

#[test]
fn final_lines_carry_the_caption_name_and_who_the_user_spoke_to() {
    let outcome = run(Script {
        final_transcript: Ok(heard_again()),
        ..call_for(3)
    });
    let lines = outcome.archive.final_lines.borrow();
    let named = (lines[0].speaker.as_deref(), lines[0].speaker_source);
    assert_eq!(named, (Some("Ada"), Some(SpeakerSource::Captions)));
    let own = (lines[1].speaker.as_deref(), lines[1].audience.as_deref());
    assert_eq!(own, (None, Some("call")));
    assert_eq!(outcome.announced("final_transcript"), 1);
}

#[test]
fn a_failed_final_transcript_is_announced_and_leaves_the_meeting_ended() {
    let outcome = run(Script {
        final_transcript: Err("Hex is closed".to_owned()),
        ..call_for(3)
    });
    assert_eq!(outcome.ending, Ok(Ending::CallEnded));
    assert_eq!(outcome.announced("final_transcript_failed"), 1);
    assert!(outcome.archive.final_lines.borrow().is_empty());
}
