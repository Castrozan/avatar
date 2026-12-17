use avatar_wake::addressing::AddressingState;
use avatar_wake::listener::{Boundaries, WakeListener};
use proptest::prelude::*;
use serde_json::{Value, json};

use super::super::world::{WALL_CLOCK_ORIGIN, World};

const BYTES_PER_SECOND: f64 = 32_000.0;
const TOLERANCE: f64 = 1e-6;

fn failing_archive() -> Value {
    json!({"error": {"kind": "unavailable", "message": "disk full"}})
}

pub(super) fn nobody_listed(texts: &[String], keeper: &Value) -> Value {
    json!({
        "room": "kira",
        "script": {
            "transcribe": texts, "sessions": [[]], "keep": [keeper],
            "conversation_listening": [false],
        },
    })
}

fn clock_at(index: usize) -> f64 {
    f64::from(u32::try_from(index).unwrap_or(0)) * 10.0
}

fn hear_at(world: &World, listener: &mut WakeListener, (index, length): (usize, usize)) {
    world.clock.set(clock_at(index));
    let boundaries = Boundaries {
        effects: world,
        seat: world,
    };
    listener.hear(boundaries, &vec![1; length]);
}

pub(super) fn hear_all(world: &World, dry_run: bool, audio_lengths: &[usize]) {
    let mut listener = WakeListener::new(dry_run, AddressingState::default());
    for entry in audio_lengths.iter().copied().enumerate() {
        hear_at(world, &mut listener, entry);
    }
}

pub(super) fn transcription_and_length() -> impl Strategy<Value = (String, usize)> {
    ("[a-z]{0,6}( [a-z]{1,6}){0,3}", 2usize..400_000)
}

fn count_reports(world: &World, needle: &str) -> usize {
    let log = world.log.borrow();
    let reports = log.iter().filter(|event| event[0] == "report");
    reports
        .filter(|event| event[1].to_string().contains(needle))
        .count()
}

proptest! {
    #[test]
    fn exactly_the_non_empty_transcriptions_are_kept_once_each_in_order(
        heard in prop::collection::vec(transcription_and_length(), 1..8),
    ) {
        let (texts, lengths): (Vec<String>, Vec<usize>) = heard.into_iter().unzip();
        let world = World::new(&nobody_listed(&texts, &Value::Null), &json!({}));
        hear_all(&world, false, &lengths);
        let expected: Vec<(usize, &String)> = texts.iter().enumerate()
            .filter(|(_, text)| !text.is_empty()).collect();
        let kept = world.kept.borrow();
        prop_assert_eq!(kept.len(), expected.len());
        for (utterance, (index, text)) in kept.iter().zip(expected) {
            let audio_seconds = f64::from(u32::try_from(lengths[index]).unwrap_or(0)) / BYTES_PER_SECOND;
            prop_assert_eq!(&utterance.text, text);
            prop_assert_eq!(utterance.source.as_str(), "room");
            prop_assert!(utterance.voice.is_none());
            prop_assert!((utterance.ended_at - (WALL_CLOCK_ORIGIN + clock_at(index))).abs() < TOLERANCE);
            prop_assert!((utterance.ended_at - utterance.started_at - audio_seconds).abs() < TOLERANCE);
        }
    }

    #[test]
    fn a_failing_keeper_reports_once_per_failure_and_changes_nothing_else(
        heard in prop::collection::vec(transcription_and_length(), 1..8),
    ) {
        let (texts, lengths): (Vec<String>, Vec<usize>) = heard.into_iter().unzip();
        let working = World::new(&nobody_listed(&texts, &Value::Null), &json!({}));
        let failing = World::new(&nobody_listed(&texts, &failing_archive()), &json!({}));
        hear_all(&working, false, &lengths);
        hear_all(&failing, false, &lengths);
        let nonempty = texts.iter().filter(|text| !text.is_empty()).count();
        prop_assert_eq!(count_reports(&failing, "disk full"), nonempty);
        prop_assert_eq!(count_reports(&working, "disk full"), 0);
        prop_assert_eq!(failing.log.borrow().len(), working.log.borrow().len() + nonempty);
    }
}

#[test]
fn a_failing_keeper_does_not_stop_a_named_session_being_prompted() {
    let overrides = json!({"script": {"keep": [failing_archive()]}});
    let world = World::new(&super::defaults(0), &overrides);
    let mut listener = WakeListener::new(false, AddressingState::default());
    hear_at(&world, &mut listener, (0, 64_000));
    assert_eq!(super::count(&world, "prompt_now"), 1);
    assert_eq!(count_reports(&world, "disk full"), 1);
}
