use avatar_seat::meetings::recording::recorder::Ending;
use avatar_transcript::archive::line::{Line, SpeakerSource};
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

fn live(span: (f64, f64), speaker: &str, speaker_source: SpeakerSource) -> Line {
    Line {
        started_at: span.0,
        ended_at: span.1,
        source: "meeting".to_owned(),
        speaker: Some(speaker.to_owned()),
        speaker_source: Some(speaker_source),
        ..Line::default()
    }
}

fn final_name(text: &str, source: SpeakerSource) -> (Option<String>, Option<SpeakerSource>) {
    let outcome = run(Script {
        named: vec![
            live((99.0, 100.2), "Ada", SpeakerSource::Captions),
            live((100.2, 104.0), "Linus", source),
        ],
        final_transcript: Ok(vec![utterance(0, (100.0, 104.0), "meeting", text).heard]),
        ..call_for(3)
    });
    let lines = outcome.archive.final_lines.borrow();
    (lines[0].speaker.clone(), lines[0].speaker_source)
}

#[test]
fn a_final_line_without_caption_words_takes_the_name_of_the_voice_heard_then() {
    let by_voice = SpeakerSource::CaptionsByVoice;
    let named = final_name("nothing alike", by_voice);
    assert_eq!(named, (Some("Linus".to_owned()), Some(by_voice)));
}

#[test]
fn an_enrolled_voice_outranks_the_caption_words_of_a_final_line() {
    let enrolled = SpeakerSource::Voice;
    let named = final_name("zibble wobber", enrolled);
    assert_eq!(named, (Some("Linus".to_owned()), Some(enrolled)));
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
