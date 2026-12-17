use std::error::Error;

use clap::Parser;
use jiff::Timestamp;
use proptest::prelude::*;

use super::moment::Moment;
use super::{TranscriptOptions, parse_meeting};
use avatar_transcript::archive::query::{MeetingChoice, Query};

fn now() -> Timestamp {
    Timestamp::from_second(1_800_000_000).unwrap_or_default()
}

fn resolved_seconds_ago(text: &str) -> Result<i64, String> {
    let moment: Moment = text.parse()?;
    let resolved = moment.resolve(now()).map_err(|error| error.to_string())?;
    Ok(now().as_second() - resolved.as_second())
}

proptest! {
    #[test]
    fn a_span_ago_resolves_to_that_many_seconds_before_now(count in 0i64..10_000) {
        prop_assert_eq!(resolved_seconds_ago(&format!("{count}m")), Ok(count * 60));
        prop_assert_eq!(resolved_seconds_ago(&format!("{count}h")), Ok(count * 3600));
        prop_assert_eq!(resolved_seconds_ago(&format!("{count}d")), Ok(count * 86_400));
    }

    #[test]
    fn an_rfc_3339_timestamp_resolves_to_itself(second in 0i64..4_000_000_000) {
        let timestamp = Timestamp::from_second(second)?;
        let moment: Moment = timestamp.to_string().parse().map_err(TestCaseError::fail)?;
        prop_assert_eq!(moment, Moment::At(timestamp));
        prop_assert_eq!(moment.resolve(now())?, timestamp);
    }
}

#[test]
fn compound_spans_and_surrounding_space_are_accepted() {
    assert_eq!(resolved_seconds_ago(" 1h30m "), Ok(5400));
    assert_eq!(resolved_seconds_ago("90 minutes"), Ok(5400));
}

#[test]
fn anything_else_is_refused_with_the_accepted_forms() {
    for text in ["", "soon", "90", "-5m", "yesterday"] {
        let refused = text.parse::<Moment>().err().unwrap_or_default();
        assert!(refused.contains("RFC 3339"), "{text:?} gave {refused:?}");
    }
}

#[test]
fn a_meeting_is_an_id_or_latest() {
    assert_eq!(parse_meeting("latest"), Ok(MeetingChoice::Latest));
    assert_eq!(parse_meeting("12"), Ok(MeetingChoice::Id(12)));
    assert!(parse_meeting("last").is_err());
}

#[derive(Parser)]
struct Invocation {
    #[command(flatten)]
    options: TranscriptOptions,
}

fn query_of(words: &[&str]) -> Result<Query, Box<dyn Error>> {
    let invocation = Invocation::try_parse_from(words)?;
    Ok(invocation.options.query(now())?)
}

const FLAGS: [&str; 7] = [
    "avatar",
    "--since",
    "90m",
    "--meeting",
    "latest",
    "--limit",
    "5",
];

#[test]
fn the_flags_become_a_query_that_resolves_spans_against_now() -> Result<(), Box<dyn Error>> {
    let query = query_of(&FLAGS)?;
    assert_eq!(query.since, Some(1_799_994_600.0));
    assert_eq!(query.meeting, Some(MeetingChoice::Latest));
    assert_eq!(query.limit, 5);
    Ok(())
}

#[test]
fn the_default_limit_is_two_hundred_lines() -> Result<(), Box<dyn Error>> {
    assert_eq!(Invocation::try_parse_from(["avatar"])?.options.limit, 200);
    Ok(())
}
