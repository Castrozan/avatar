use avatar_seat::meetings::recording::attribution::{CaptionMatcher, Sighting};
use proptest::prelude::*;

const SPEAKERS: [&str; 3] = ["Ada", "Grace", "Linus"];

fn sightings() -> impl Strategy<Value = Vec<(f64, usize, String)>> {
    proptest::collection::vec(
        (0.0f64..200.0, 0usize..3, "[a-z]{1,6}( [a-z]{1,6}){0,4}"),
        0..8,
    )
}

fn history(entries: &[(f64, usize, String)]) -> CaptionMatcher {
    let mut matcher = CaptionMatcher::default();
    for (time, speaker, text) in entries {
        matcher.record(Sighting {
            time: *time,
            speaker: SPEAKERS[*speaker].to_owned(),
            text: text.clone(),
        });
    }
    matcher
}

fn in_window(time: f64, speech_time: f64) -> bool {
    (speech_time - 30.0..=speech_time + 10.0).contains(&time)
}

proptest! {
    #[test]
    fn only_returns_a_speaker_sighted_in_the_window(entries in sightings(), text in "[a-z ]{0,30}", time in 0.0f64..200.0) {
        let sighted: Vec<&str> = entries.iter().filter(|entry| in_window(entry.0, time)).map(|entry| SPEAKERS[entry.1]).collect();
        let speaker = history(&entries).speaker_of(&text, time);
        prop_assert!(!sighted.is_empty() || speaker.is_none());
        prop_assert!(speaker.is_none_or(|name| sighted.contains(&name.as_str())));
    }

    #[test]
    fn invariant_to_case_and_punctuation(entries in sightings(), text in "[a-z ]{0,30}", time in 0.0f64..200.0) {
        let matcher = history(&entries);
        let shouted = format!("{}!?", text.to_uppercase().replace(' ', ", "));
        prop_assert_eq!(matcher.speaker_of(&text, time), matcher.speaker_of(&shouted, time));
    }

    #[test]
    fn exact_caption_match_wins(words in "[a-m]{2,6}( [a-m]{2,6}){0,4}", other in "[n-z]{2,6}( [n-z]{2,6}){0,4}", offset in -30.0f64..10.0) {
        let matcher = history(&[(100.0 + offset, 1, words.clone()), (100.0, 0, other)]);
        prop_assert_eq!(matcher.speaker_of(&words, 100.0), Some("Grace".to_owned()));
    }

    #[test]
    fn without_a_word_match_the_latest_sighting_before_speech_wins(earlier in -30.0f64..-1.0, later in -1.0f64..0.0) {
        let matcher = history(&[(100.0 + earlier, 0, "aaa".to_owned()), (100.0 + later, 1, "bbb".to_owned())]);
        prop_assert_eq!(matcher.speaker_of("zzz", 100.0), Some("Grace".to_owned()));
    }
}
