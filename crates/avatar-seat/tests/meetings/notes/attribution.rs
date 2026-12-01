use avatar_seat::meetings::notes::SpeakerSource;
use avatar_seat::meetings::notes::attribution::{Attribution, Sighting};
use proptest::prelude::*;
use serde_json::{Value, json};

const SPEAKERS: [&str; 3] = ["Ada", "Grace", "Linus"];

fn sightings() -> impl Strategy<Value = Vec<(f64, usize, String)>> {
    proptest::collection::vec(
        (0.0f64..200.0, 0usize..3, "[a-z]{1,6}( [a-z]{1,6}){0,4}"),
        0..8,
    )
}

fn history(entries: &[(f64, usize, String)]) -> Attribution {
    let mut attribution = Attribution::default();
    for (time, speaker, text) in entries {
        attribution.record(Sighting {
            time: *time,
            speaker: SPEAKERS[*speaker].to_owned(),
            text: text.clone(),
        });
    }
    attribution
}

fn segment(text: &str, speech_time: f64) -> Value {
    json!({"text": text, "speech_ended": speech_time, "speaker": null})
}

fn in_window(time: f64, speech_time: f64) -> bool {
    (speech_time - 30.0..=speech_time + 10.0).contains(&time)
}

proptest! {
    #[test]
    fn never_overrides_a_listener_speaker(entries in sightings(), time in 0.0f64..200.0) {
        let attributed = history(&entries).attribute(&json!({"text": "x", "time": time, "speaker": "Hopper"}));
        prop_assert_eq!(attributed, Some(("Hopper".to_owned(), SpeakerSource::Voice)));
    }

    #[test]
    fn dictation_is_never_attributed_from_the_captions(entries in sightings(), text in "[a-z ]{0,30}", time in 0.0f64..200.0) {
        let mut dictated = segment(&text, time);
        dictated["source"] = json!("human");
        prop_assert_eq!(history(&entries).attribute(&dictated), None);
    }

    #[test]
    fn only_returns_a_speaker_sighted_in_the_window(entries in sightings(), text in "[a-z ]{0,30}", time in 0.0f64..200.0) {
        let sighted: Vec<&str> = entries.iter().filter(|entry| in_window(entry.0, time)).map(|entry| SPEAKERS[entry.1]).collect();
        let attributed = history(&entries).attribute(&segment(&text, time));
        prop_assert!(!sighted.is_empty() || attributed.is_none());
        prop_assert!(attributed.is_none_or(|(speaker, source)| sighted.contains(&speaker.as_str()) && source == SpeakerSource::Captions));
    }

    #[test]
    fn invariant_to_case_and_punctuation(entries in sightings(), text in "[a-z ]{0,30}", time in 0.0f64..200.0) {
        let attribution = history(&entries);
        let shouted = format!("{}!?", text.to_uppercase().replace(' ', ", "));
        prop_assert_eq!(attribution.attribute(&segment(&text, time)), attribution.attribute(&segment(&shouted, time)));
    }

    #[test]
    fn exact_caption_match_wins(words in "[a-m]{2,6}( [a-m]{2,6}){0,4}", other in "[n-z]{2,6}( [n-z]{2,6}){0,4}", offset in -30.0f64..10.0) {
        let attribution = history(&[(100.0 + offset, 1, words.clone()), (100.0, 0, other)]);
        let attributed = attribution.attribute(&segment(&words, 100.0));
        prop_assert_eq!(attributed, Some(("Grace".to_owned(), SpeakerSource::Captions)));
    }
}
