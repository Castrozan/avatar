use std::error::Error;

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use avatar_transcript::archive::query::Query;
use proptest::prelude::*;

use super::{heard, open_temp, texts};

type Kept = (i64, f64, String);

fn ascending(mut kept: Vec<Kept>) -> Vec<Kept> {
    kept.sort_by(|left, right| left.1.total_cmp(&right.1).then(left.0.cmp(&right.0)));
    kept
}

fn keep_numbered_lines(
    archive: &SqliteArchive,
    count: usize,
) -> Result<Vec<String>, Box<dyn Error>> {
    let all: Vec<String> = (0..count).map(|index| format!("line {index}")).collect();
    for (index, text) in all.iter().enumerate() {
        archive.keep(&heard(f64::from(u32::try_from(index)?), text))?;
    }
    Ok(all)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn every_kept_utterance_comes_back_from_any_window_containing_its_start(
        entries in proptest::collection::vec((0u32..1000, "\\PC{0,40}"), 1..20),
        low in 0u32..1000,
        span in 0u32..1000,
    ) {
        let (_directory, archive) = open_temp()?;
        let mut expected = Vec::new();
        for (second, text) in &entries {
            let id = archive.keep(&heard(f64::from(*second), text))?;
            expected.push((id, f64::from(*second), text.clone()));
        }
        let (since, until) = (f64::from(low), f64::from(low + span));
        expected.retain(|(_, start, _)| (since..=until).contains(start));
        let query = Query { since: Some(since), until: Some(until), ..Query::last(1000) };
        let lines = archive.lines(&query)?;
        let returned = lines.iter().map(|line| (line.id, line.started_at, line.text.clone()));
        prop_assert_eq!(returned.collect::<Vec<_>>(), ascending(expected));
    }

    #[test]
    fn limit_returns_the_last_lines_in_ascending_order(count in 0usize..30, limit in 0usize..40) {
        let (_directory, archive) = open_temp()?;
        let all = keep_numbered_lines(&archive, count).map_err(|error| TestCaseError::fail(error.to_string()))?;
        let lines = archive.lines(&Query::last(limit))?;
        let last = all.iter().skip(count.saturating_sub(limit)).map(String::as_str);
        prop_assert_eq!(texts(&lines), last.collect::<Vec<_>>());
    }
}

#[test]
fn an_unlimited_read_returns_every_stored_line_in_order() -> Result<(), Box<dyn Error>> {
    let (_directory, archive) = open_temp()?;
    let all = keep_numbered_lines(&archive, 450)?;
    let query = Query {
        limit: None,
        ..Query::last(0)
    };
    let lines = archive.lines(&query)?;
    assert_eq!(texts(&lines), all);
    Ok(())
}
