use std::io;

use proptest::prelude::*;

use super::harness::{record_all, recorder_in, run};
use super::spoken::{SOURCES, Spoken, spoken};
use crate::edges::session::daemon::fakes::Archive;
use avatar_listening::listener::speaker_identity::Heard;
use avatar_transcript::archive::utterance::HeardUtterance;

const BYTES_PER_SECOND: f64 = 32_000.0;
const TOLERANCE: f64 = 1e-6;

fn check_kept(
    utterance: &HeardUtterance,
    (index, item): (usize, &Spoken),
) -> Result<(), TestCaseError> {
    let segment = item.segment(index);
    let audio_seconds = f64::from(u32::try_from(item.audio_bytes).unwrap_or(0)) / BYTES_PER_SECOND;
    prop_assert_eq!(&utterance.text, &item.text(index));
    prop_assert_eq!(utterance.source.as_str(), SOURCES[item.source]);
    prop_assert_eq!(&utterance.voice, &item.voice());
    prop_assert!((utterance.ended_at - segment.heard.speech_ended).abs() < TOLERANCE);
    let started = segment.heard.segment_closed - audio_seconds;
    prop_assert!((utterance.started_at - started).abs() < TOLERANCE);
    Ok(())
}

proptest! {
    #[test]
    fn every_recorded_utterance_is_kept_once_with_its_source_voice_and_times(
        sequence in prop::collection::vec(spoken(), 1..8),
    ) {
        let kept = run(&sequence, false)?.kept;
        let nonempty: Vec<(usize, &Spoken)> = sequence.iter().enumerate()
            .filter(|(_, item)| item.repeats > 0).collect();
        prop_assert_eq!(kept.len(), nonempty.len());
        for (utterance, entry) in kept.iter().zip(nonempty) {
            check_kept(utterance, entry)?;
        }
    }

    #[test]
    fn a_failing_archive_leaves_the_transcript_and_the_result_untouched(
        sequence in prop::collection::vec(spoken(), 1..8),
    ) {
        let (working, failing) = (run(&sequence, false)?, run(&sequence, true)?);
        let nonempty = sequence.iter().filter(|item| item.repeats > 0).count();
        prop_assert_eq!(&failing.transcript, &working.transcript);
        prop_assert_eq!(failing.notes.len(), nonempty);
        prop_assert!(failing.notes.iter().all(|note| note.contains("disk full")));
        prop_assert!(working.notes.is_empty());
    }
}

#[test]
fn an_echo_of_another_source_is_not_kept() -> io::Result<()> {
    let phrase = "hello there everyone".to_owned();
    let (root, archive) = (tempfile::tempdir()?, Archive::default());
    let heard = vec![
        (phrase.clone(), Heard::default()),
        (phrase, Heard::default()),
    ];
    let mut recorder = recorder_in(root.path(), &heard, archive.clone());
    record_all(&mut recorder, &[Spoken::in_source(1), Spoken::in_source(0)]);
    assert_eq!(archive.kept.borrow().len(), 1);
    Ok(())
}
