mod final_lines;
mod recordings;

use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::{ArchiveReader, MeetingRecorder, UtteranceKeeper};
use avatar_transcript::archive::query::{MeetingChoice, Query};
use proptest::prelude::*;

use super::{Outcome, cover, everything, heard, keep_at, open_temp};

fn in_meeting(choice: MeetingChoice) -> Query {
    Query {
        meeting: Some(choice),
        ..everything()
    }
}

fn started(lines: &[Line]) -> Vec<f64> {
    lines.iter().map(|line| line.started_at).collect()
}

fn expected_meeting(start: f64, first: i64, second: i64) -> Option<i64> {
    match start {
        start if (100.0..=200.0).contains(&start) => Some(first),
        start if (300.0..=400.0).contains(&start) => Some(second),
        _ => None,
    }
}

fn inside(lines: &[Line], window: std::ops::RangeInclusive<f64>) -> Vec<Line> {
    let within = lines
        .iter()
        .filter(|line| window.contains(&line.started_at));
    within.cloned().collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn meetings_isolate_the_lines_inside_their_windows(
        seconds in proptest::collection::vec(0u32..500, 1..25),
    ) {
        let (_directory, archive) = open_temp()?;
        let first = cover(&archive, 100.0, 200.0)?;
        let second = cover(&archive, 300.0, 400.0)?;
        keep_at(&archive, &seconds.iter().map(|second| f64::from(*second)).collect::<Vec<_>>())?;
        let lines = archive.lines(&everything())?;
        for line in &lines {
            prop_assert_eq!(line.meeting, expected_meeting(line.started_at, first, second));
        }
        let only_first = archive.lines(&in_meeting(MeetingChoice::Id(first)))?;
        let only_latest = archive.lines(&in_meeting(MeetingChoice::Latest))?;
        prop_assert_eq!(only_first, inside(&lines, 100.0..=200.0));
        prop_assert_eq!(only_latest, inside(&lines, 300.0..=400.0));
    }
}

#[test]
fn the_latest_started_meeting_wins_where_windows_overlap() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let early = cover(&archive, 100.0, 300.0)?;
    cover(&archive, 200.0, 400.0)?;
    keep_at(&archive, &[150.0, 250.0, 350.0])?;
    let early_lines = archive.lines(&in_meeting(MeetingChoice::Id(early)))?;
    let late_lines = archive.lines(&in_meeting(MeetingChoice::Latest))?;
    assert_eq!(started(&early_lines), [150.0]);
    assert_eq!(started(&late_lines), [250.0, 350.0]);
    Ok(())
}

#[test]
fn an_unknown_meeting_or_no_meeting_at_all_selects_nothing() -> Outcome {
    let (_directory, archive) = open_temp()?;
    archive.keep(&heard(1.0, "words"))?;
    let latest = archive.lines(&in_meeting(MeetingChoice::Latest))?;
    let unknown = archive.lines(&in_meeting(MeetingChoice::Id(7)))?;
    assert!(latest.is_empty() && unknown.is_empty());
    Ok(())
}

#[test]
fn an_application_recorded_after_opening_is_listed() -> Outcome {
    let (_directory, archive) = open_temp()?;
    let meeting = archive.open_meeting(10.0, None)?;
    assert_eq!(archive.meetings(10)?[0].application, None);
    archive.record_application(meeting, "meet")?;
    assert_eq!(
        archive.meetings(10)?[0].application.as_deref(),
        Some("meet")
    );
    Ok(())
}
