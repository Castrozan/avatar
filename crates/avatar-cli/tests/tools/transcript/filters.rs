use crate::TestResult;

use super::{printed, seeded_home, texts};

#[test]
fn a_meeting_selects_its_window() -> TestResult {
    let home = seeded_home()?;
    let latest = texts(home.path(), &["transcript", "--meeting", "latest"])?;
    assert_eq!(latest, ["\"budget review\""]);
    assert_eq!(
        latest,
        texts(home.path(), &["transcript", "--meeting", "1"])?
    );
    Ok(())
}

#[test]
fn search_and_source_combine_ignoring_case() -> TestResult {
    let home = seeded_home()?;
    let found = texts(
        home.path(),
        &["transcript", "--search", "CALL", "--source", "room"],
    )?;
    assert_eq!(found, ["\"after the call\""]);
    Ok(())
}

#[test]
fn a_span_ago_leaves_out_older_lines() -> TestResult {
    let home = seeded_home()?;
    assert!(printed(home.path(), &["transcript", "--since", "1h"])?.is_empty());
    assert_eq!(
        printed(home.path(), &["transcript", "--since", "20000d"])?.len(),
        2
    );
    Ok(())
}

#[test]
fn a_timestamp_and_a_speaker_name_narrow_the_lines() -> TestResult {
    let home = seeded_home()?;
    let narrowed = [
        "transcript",
        "--until",
        "2023-11-14T22:14:00Z",
        "--speaker",
        "lucas",
    ];
    assert_eq!(texts(home.path(), &narrowed)?, ["\"budget review\""]);
    Ok(())
}
