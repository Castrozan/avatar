use super::scripted::{ENROLLED, Failure, hear, identifier_hearing};
use proptest::prelude::*;

const LONG_SEGMENT_BYTES: usize = 320_000;
const JUST_SHORT_SEGMENT_BYTES: usize = 47_998;
const JUST_LONG_ENOUGH_SEGMENT_BYTES: usize = 48_000;

#[test]
fn voices_that_match_no_profile_are_labelled_in_order_of_appearance() -> Result<(), Failure> {
    let script = [[0.0, 1.0], [0.0, 2.0], [-1.0, 0.0], [0.0, 3.0]].map(Vec::from);
    let (mut identifier, _root) = identifier_hearing(script.to_vec())?;
    let heard = script.map(|_| hear(&mut identifier, LONG_SEGMENT_BYTES));
    let labels = heard.each_ref().map(|each| each.label.as_deref());
    let expected = ["Speaker 1", "Speaker 1", "Speaker 2", "Speaker 1"].map(Some);
    assert_eq!(labels, expected);
    Ok(())
}

#[test]
fn an_enrolled_voice_is_named_and_never_labelled() -> Result<(), Failure> {
    let script = vec![ENROLLED.to_vec(), vec![0.0, 1.0], ENROLLED.to_vec()];
    let (mut identifier, _root) = identifier_hearing(script)?;
    let heard: Vec<_> = (0..3)
        .map(|_| hear(&mut identifier, LONG_SEGMENT_BYTES))
        .collect();
    let speakers: Vec<_> = heard.iter().map(|each| each.speaker.as_deref()).collect();
    let labels: Vec<_> = heard.iter().map(|each| each.label.as_deref()).collect();
    assert_eq!(speakers, [Some("ana"), None, Some("ana")]);
    assert_eq!(labels, [None, Some("Speaker 1"), None]);
    Ok(())
}

#[test]
fn a_segment_too_short_for_a_reliable_embedding_keeps_its_embedding_but_gets_no_label()
-> Result<(), Failure> {
    let script = vec![vec![0.0, 1.0], vec![0.0, 1.0]];
    let (mut identifier, _root) = identifier_hearing(script)?;
    let short = hear(&mut identifier, JUST_SHORT_SEGMENT_BYTES);
    let long = hear(&mut identifier, JUST_LONG_ENOUGH_SEGMENT_BYTES);
    assert_eq!(short.label, None);
    assert_eq!(short.embedding, [0.0, 1.0]);
    assert_eq!(long.label.as_deref(), Some("Speaker 1"));
    Ok(())
}

#[test]
fn a_segment_with_no_embedding_gets_no_label() -> Result<(), Failure> {
    let (mut identifier, _root) = identifier_hearing(vec![Vec::new()])?;
    assert_eq!(hear(&mut identifier, LONG_SEGMENT_BYTES).label, None);
    Ok(())
}

proptest! {
    #[test]
    fn a_heard_voice_has_a_speaker_or_a_label_but_never_both(
        embeddings in prop::collection::vec(prop::collection::vec(-1.0_f64..1.0, 2), 1..20),
    ) {
        let (mut identifier, _root) = identifier_hearing(embeddings.clone())
            .map_err(|failure| TestCaseError::fail(failure.to_string()))?;
        for embedding in embeddings {
            let heard = hear(&mut identifier, LONG_SEGMENT_BYTES);
            prop_assert_eq!(heard.speaker.is_some(), heard.label.is_none());
            prop_assert_eq!(heard.embedding, embedding);
        }
    }
}
