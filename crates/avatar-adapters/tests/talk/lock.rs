use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use avatar_adapters::commands::FlockConsumerLock;
use avatar_conversation::talk::ports::ConsumerLock;
use proptest::prelude::*;

use crate::failure::message_of;
use crate::tools::TestResult;

const BUSY: &str = "Another avatar hear, ask or follow is already listening";

fn mode(path: &Path) -> Result<u32, std::io::Error> {
    Ok(fs::metadata(path)?.permissions().mode() & 0o777)
}

#[test]
fn a_second_consumer_is_refused_until_the_first_releases() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut first = FlockConsumerLock::new(directory.path());
    let mut second = FlockConsumerLock::new(directory.path());
    assert!(first.acquire("wW:pPT").is_ok());
    assert_eq!(message_of(second.acquire("wW:pPT").err()), BUSY);
    first.release();
    assert!(second.acquire("wW:pPT").is_ok());
    Ok(())
}

#[test]
fn two_members_listen_at_the_same_time() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut first = FlockConsumerLock::new(directory.path());
    let mut second = FlockConsumerLock::new(directory.path());
    assert!(first.acquire("wW:pPT").is_ok());
    assert!(second.acquire("wW:pQZ").is_ok());
    Ok(())
}

#[test]
fn the_lock_file_is_private_and_created_on_demand() -> TestResult {
    let directory = tempfile::tempdir()?;
    let state = directory.path().join("runtime");
    assert!(FlockConsumerLock::new(&state).acquire("wW:pPT").is_ok());
    assert_eq!(mode(&state.join("heard-wW_3apPT.lock"))?, 0o600);
    assert_eq!(mode(&state)?, 0o700);
    Ok(())
}

#[test]
fn members_whose_names_differ_only_by_a_symbol_hold_separate_locks() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut first = FlockConsumerLock::new(directory.path());
    let mut second = FlockConsumerLock::new(directory.path());
    assert!(first.acquire("w1:p2").is_ok());
    assert!(second.acquire("w1_p2").is_ok());
    Ok(())
}

#[test]
fn a_session_outside_any_pane_locks_apart_from_every_pane() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut unpaned = FlockConsumerLock::new(directory.path());
    let mut paned = FlockConsumerLock::new(directory.path());
    assert!(unpaned.acquire("").is_ok());
    assert!(paned.acquire("_").is_ok());
    Ok(())
}

proptest! {
    #[test]
    fn distinct_members_never_share_a_lock(first in "[a-z0-9:_ /-]{0,5}", second in "[a-z0-9:_ /-]{0,5}") {
        prop_assume!(first != second);
        let directory = tempfile::tempdir()?;
        let mut holder = FlockConsumerLock::new(directory.path());
        let mut other = FlockConsumerLock::new(directory.path());
        prop_assert!(holder.acquire(&first).is_ok());
        prop_assert!(other.acquire(&second).is_ok());
    }
}
