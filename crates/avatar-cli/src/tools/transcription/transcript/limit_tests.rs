use proptest::prelude::*;

use super::tests::query_of;

fn selection_words(meeting: bool, since: bool, until: bool) -> Vec<&'static str> {
    let flags = [
        (meeting, ["--meeting", "latest"]),
        (since, ["--since", "90m"]),
        (until, ["--until", "30m"]),
    ];
    let given = flags.into_iter().filter(|(present, _)| *present);
    given.flat_map(|(_, pair)| pair).collect()
}

proptest! {
    #[test]
    fn the_resolved_limit_follows_the_selection_and_an_explicit_limit(
        meeting in any::<bool>(),
        since in any::<bool>(),
        until in any::<bool>(),
        explicit_limit in proptest::option::of(0usize..100_000),
    ) {
        let mut words = vec!["avatar"];
        words.extend(selection_words(meeting, since, until));
        let limit_text = explicit_limit.map(|limit| limit.to_string());
        words.extend(limit_text.iter().flat_map(|text| ["--limit", text.as_str()]));
        let unbounded_default = (!(meeting || since || until)).then_some(200);
        let query = query_of(&words).map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert_eq!(query.limit, explicit_limit.or(unbounded_default));
    }
}
