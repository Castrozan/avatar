use super::script::{Script, in_call, script, utterance};
use super::world::{Outcome, run};
use avatar_transcript::archive::utterance::KeptUtterance;
use proptest::prelude::*;
use std::collections::BTreeSet;

const STARTED: f64 = 100.0;

fn utterance_of(entry: (f64, f64, bool), id: i64) -> KeptUtterance {
    let (offset, length, human) = entry;
    let source = if human { "human" } else { "meeting" };
    let started = STARTED + offset;
    utterance(id, (started, started + length), source, "zibble wobber")
}

fn in_insertion_order(entries: Vec<(f64, f64, bool)>) -> Vec<KeptUtterance> {
    let mut inserted: Vec<KeptUtterance> = entries
        .into_iter()
        .map(|entry| utterance_of(entry, 0))
        .collect();
    inserted.sort_by(|left, right| left.heard.ended_at.total_cmp(&right.heard.ended_at));
    let numbered = inserted.into_iter().zip(1..);
    numbered
        .map(|(kept, id)| KeptUtterance { id, ..kept })
        .collect()
}

fn heard() -> impl Strategy<Value = Vec<KeptUtterance>> {
    let each = (0.0f64..40.0, 0.0f64..4.0, any::<bool>());
    proptest::collection::vec(each, 0..12).prop_map(in_insertion_order)
}

fn recorded(utterances: Vec<KeptUtterance>) -> Outcome {
    let observations = (0..30).map(|_| Some(in_call(None))).collect();
    run(Script {
        observations,
        utterances,
        ..script(STARTED)
    })
}

fn seen_by(outcome: &Outcome, utterances: &[KeptUtterance]) -> Vec<KeptUtterance> {
    let seen = utterances.iter();
    seen.filter(|kept| kept.heard.ended_at <= outcome.finished_at)
        .cloned()
        .collect()
}

proptest! {
    #[test]
    fn every_utterance_is_attributed_at_most_once_and_only_after_its_window_closed_or_at_the_end(utterances in heard()) {
        let outcome = recorded(utterances.clone());
        let written = outcome.archive.attributions.borrow();
        let ids: BTreeSet<i64> = written.iter().map(|(attribution, _)| attribution.utterance_id).collect();
        prop_assert_eq!(ids.len(), written.len());
        for (attribution, at) in written.iter() {
            let ended = utterances.iter().find(|kept| kept.id == attribution.utterance_id).map(|kept| kept.heard.ended_at);
            prop_assert!(ended.is_some_and(|ended| *at >= ended + 10.0 || at.total_cmp(&outcome.finished_at).is_eq()));
        }
    }

    #[test]
    fn the_caption_speaker_is_never_written_for_human_lines(utterances in heard()) {
        let outcome = recorded(utterances.clone());
        for (attribution, _) in outcome.archive.attributions.borrow().iter() {
            let human = utterances.iter().any(|kept| kept.id == attribution.utterance_id && kept.heard.source == "human");
            prop_assert_eq!(human, attribution.speaker.is_none() && attribution.audience.is_some());
        }
    }

    #[test]
    fn heard_until_never_decreases_and_ends_at_or_after_the_last_utterance(utterances in heard()) {
        let outcome = recorded(utterances.clone());
        let moved = outcome.archive.heard_until.borrow();
        let last_end = seen_by(&outcome, &utterances).iter().map(|kept| kept.heard.ended_at).fold(STARTED, f64::max);
        prop_assert!(moved.windows(2).all(|pair| pair[0] <= pair[1]));
        prop_assert!(moved.last().is_some_and(|last| *last >= last_end && *last >= outcome.finished_at));
    }

    #[test]
    fn the_ended_event_counts_every_utterance_seen(utterances in heard()) {
        let outcome = recorded(utterances.clone());
        let lines = outcome.announcer.events.last().map(|event| event["lines"].clone());
        prop_assert_eq!(lines, Some(seen_by(&outcome, &utterances).len().into()));
    }
}
