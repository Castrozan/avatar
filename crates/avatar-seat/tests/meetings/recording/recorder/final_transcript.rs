use avatar_seat::meetings::recording::recorder::Ending;
use avatar_transcript::archive::line::SpeakerSource;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice, VoiceKind};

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

fn voiced(text: &str, label: &str, kind: VoiceKind) -> HeardUtterance {
    let voice = Voice {
        label: label.to_owned(),
        kind,
    };
    HeardUtterance {
        voice: Some(voice),
        ..utterance(0, (100.0, 104.0), "meeting", text).heard
    }
}

fn name_of_last(heard: Vec<HeardUtterance>) -> (Option<String>, Option<SpeakerSource>) {
    let outcome = run(Script {
        final_transcript: Ok(heard),
        ..call_for(3)
    });
    let lines = outcome.archive.final_lines.borrow();
    let last = lines.last().cloned().unwrap_or_default();
    (last.speaker, last.speaker_source)
}

#[test]
fn a_voice_named_once_by_captions_keeps_that_name_without_them() {
    let named = name_of_last(vec![
        voiced("zibble wobber", "Speaker 1", VoiceKind::Cluster),
        voiced("nothing alike", "Speaker 1", VoiceKind::Cluster),
    ]);
    let by_voice = SpeakerSource::CaptionsByVoice;
    assert_eq!(named, (Some("Ada".to_owned()), Some(by_voice)));
}

#[test]
fn a_voice_no_caption_ever_named_keeps_its_label() {
    let named = name_of_last(vec![
        voiced("zibble wobber", "Speaker 1", VoiceKind::Cluster),
        voiced("nothing alike", "Speaker 2", VoiceKind::Cluster),
    ]);
    let label = SpeakerSource::VoiceLabel;
    assert_eq!(named, (Some("Speaker 2".to_owned()), Some(label)));
}

#[test]
fn an_enrolled_voice_outranks_the_caption_words_of_a_final_line() {
    let named = name_of_last(vec![voiced("zibble wobber", "Linus", VoiceKind::Enrolled)]);
    assert_eq!(
        named,
        (Some("Linus".to_owned()), Some(SpeakerSource::Voice))
    );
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
