use avatar_seat::meetings::notes::attribution::{Attribution, Sighting, speech_time};
use avatar_seat::meetings::notes::audience::Audience;
use avatar_seat::meetings::notes::digest::{Capture, Digest};
use proptest::prelude::*;
use serde_json::{Value, json};

fn segment(sequence: i64, time: f64, speech_ended: Option<f64>) -> Value {
    let mut entry =
        json!({"sequence": sequence, "time": time, "source": "meeting", "text": "zibble"});
    if let Some(ended) = speech_ended {
        entry["speech_ended"] = json!(ended);
    }
    entry
}

proptest! {
    #[test]
    fn lines_are_ordered_by_speech_time(
        segments in proptest::collection::vec((0.0f64..100.0, proptest::option::of(0.0f64..100.0)), 0..8),
        captures in proptest::collection::vec(0.0f64..100.0, 0..4),
    ) {
        let digest = Digest {
            segments: segments.iter().zip(0..).map(|((time, ended), sequence)| segment(sequence, *time, *ended)).collect(),
            captures: captures.iter().map(|time| Capture { time: *time, file: "capture.jpg".into(), presenter: None }).collect(),
        };
        let lines = digest.lines(&Attribution::default(), &Audience::default());
        let times: Vec<f64> = lines.iter().filter_map(speech_time).collect();
        prop_assert_eq!(lines.len(), segments.len() + captures.len());
        prop_assert!(times.windows(2).all(|pair| pair[0] <= pair[1]));
    }
}

fn heard_from_ada() -> Attribution {
    let mut attribution = Attribution::default();
    let (speaker, text) = ("Ada".into(), "Zibble!".into());
    let time = 10.0;
    attribution.record(Sighting {
        time,
        speaker,
        text,
    });
    attribution
}

fn muted_from_the_start() -> Audience {
    let mut audience = Audience::default();
    audience.record(5.0, true);
    audience
}

fn dictated(sequence: i64, time: f64) -> Value {
    let mut human = segment(sequence, time, None);
    human["source"] = json!("human");
    human
}

fn attributed_lines() -> Vec<Value> {
    let segments = vec![segment(1, 12.0, Some(10.5)), dictated(2, 11.0)];
    let captures = vec![];
    let digest = Digest { segments, captures };
    digest.lines(&heard_from_ada(), &muted_from_the_start())
}

fn capture_of_a_presented_screen() -> Capture {
    Capture {
        time: 3.0,
        file: "captures/3.jpg".into(),
        presenter: Some("Grace".into()),
    }
}

#[test]
fn meeting_segments_keep_their_fields_and_gain_a_speaker() {
    let expected = json!({"sequence": 1, "time": 12.0, "speech_ended": 10.5, "source": "meeting",
        "text": "zibble", "kind": "segment", "speaker": "Ada", "speaker_source": "captions"});
    assert_eq!(attributed_lines().first(), Some(&expected));
}

#[test]
fn only_dictated_segments_gain_an_audience() {
    let lines = attributed_lines();
    let audiences: Vec<Option<&Value>> = lines.iter().map(|line| line.get("audience")).collect();
    assert_eq!(audiences, [None, Some(&json!("note_taker"))]);
}

#[test]
fn captures_become_screen_lines() {
    let (segments, captures) = (vec![], vec![capture_of_a_presented_screen()]);
    let digest = Digest { segments, captures };
    let lines = digest.lines(&Attribution::default(), &Audience::default());
    let expected =
        json!({"kind": "screen", "time": 3.0, "file": "captures/3.jpg", "presenter": "Grace"});
    assert_eq!(lines, vec![expected]);
}
