use avatar_transcript::archive::line::{Line, SpeakerSource};
use jiff::Timestamp;
use proptest::prelude::*;

use super::record::{render, utc};

fn bare_line() -> Line {
    Line {
        id: 7,
        started_at: 1_700_000_000.5,
        ended_at: 1_700_000_002.0,
        source: "room".to_owned(),
        text: "hello \"there\"".to_owned(),
        ..Line::default()
    }
}

proptest! {
    #[test]
    fn unix_seconds_render_as_utc_milliseconds_that_parse_back(second in 0u32..4_000_000_000, milli in 0u32..1000) {
        let rendered = utc(f64::from(second) + f64::from(milli) / 1000.0)?;
        let parsed: Timestamp = rendered.parse()?;
        prop_assert_eq!(parsed.as_second(), i64::from(second));
        prop_assert!(rendered.ends_with('Z'));
    }
}

#[test]
fn a_line_without_a_speaker_carries_only_its_base_fields() {
    let expected = r#"{"id":7,"started_at":"2023-11-14T22:13:20.500Z","ended_at":"2023-11-14T22:13:22.000Z","source":"room","text":"hello \"there\""}"#;
    assert_eq!(render(&bare_line()).ok().as_deref(), Some(expected));
}

#[test]
fn a_named_line_in_a_meeting_carries_every_field() {
    let line = Line {
        speaker: Some("Ana".to_owned()),
        speaker_source: Some(SpeakerSource::CaptionsByVoice),
        audience: Some("everyone".to_owned()),
        meeting: Some(3),
        ..bare_line()
    };
    let expected = r#","speaker":"Ana","speaker_source":"captions_by_voice","audience":"everyone","meeting":3}"#;
    assert!(render(&line).is_ok_and(|json| json.ends_with(expected)));
}
