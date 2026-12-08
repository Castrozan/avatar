use avatar_floor::channel::{cursor, join, prune};
use tempfile::tempdir;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn pruning_drops_the_members_that_are_not_live_and_counts_the_rest() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "alive", 3, None)?;
    join(directory.path(), "dead", 5, Some("elsewhere"))?;
    let remaining = prune(directory.path(), |_, host| host != Some("elsewhere"))?;
    assert_eq!(remaining, 1);
    assert_eq!(cursor(directory.path(), "alive")?, Some(3));
    assert_eq!(cursor(directory.path(), "dead")?, None);
    Ok(())
}

#[test]
fn pruning_a_channel_where_everyone_is_live_changes_nothing() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "one", 1, None)?;
    join(directory.path(), "two", 2, None)?;
    assert_eq!(prune(directory.path(), |_, _| true)?, 2);
    assert_eq!(cursor(directory.path(), "two")?, Some(2));
    Ok(())
}

#[test]
fn a_channel_nobody_joined_has_no_members_to_prune() -> TestResult {
    let directory = tempdir()?;
    assert_eq!(prune(directory.path(), |_, _| false)?, 0);
    Ok(())
}
