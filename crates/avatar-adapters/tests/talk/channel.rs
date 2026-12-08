use std::path::Path;

use avatar_adapters::commands::{AgentDirectory, FlockConsumerLock, RoomChannel};
use avatar_conversation::talk::ports::{Channel, ConsumerLock};
use avatar_floor::channel::{cursor, join};

use crate::tools::{TestResult, Tools};

const LISTING: &str = r#"echo '{"peer": {"paneId": "p2", "servant": "Ada"}}'"#;

fn seeded(directory: &Path, members: &[&str]) -> std::io::Result<()> {
    members
        .iter()
        .try_for_each(|member| join(directory, member, 0).map(|_| ()))
}

fn channel(tools: &Tools, directory: &Path) -> RoomChannel {
    RoomChannel::new(directory, AgentDirectory::new(tools.programs()))
}

#[test]
fn leaving_counts_only_the_members_still_alive() -> TestResult {
    let tools = Tools::with(&[("a2a", LISTING)])?;
    let directory = tempfile::tempdir()?;
    seeded(directory.path(), &["p1", "p2", "p3"])?;
    assert_eq!(channel(&tools, directory.path()).leave("p1")?, 1);
    assert_eq!(cursor(directory.path(), "p3")?, None);
    Ok(())
}

#[test]
fn a_member_whose_follow_runs_is_alive_without_a_listed_pane() -> TestResult {
    let tools = Tools::with(&[("a2a", LISTING)])?;
    let directory = tempfile::tempdir()?;
    seeded(directory.path(), &["p1", "p3"])?;
    let mut following = FlockConsumerLock::new(directory.path());
    following.acquire("p3")?;
    assert_eq!(channel(&tools, directory.path()).leave("p1")?, 1);
    assert_eq!(cursor(directory.path(), "p3")?, Some(0));
    Ok(())
}

#[test]
fn nobody_is_pruned_when_a2a_cannot_list_the_agents() -> TestResult {
    let tools = Tools::with(&[])?;
    let directory = tempfile::tempdir()?;
    seeded(directory.path(), &["p1", "p2", "p3"])?;
    assert_eq!(channel(&tools, directory.path()).leave("p1")?, 2);
    Ok(())
}

#[test]
fn a_session_outside_any_pane_is_never_pruned() -> TestResult {
    let tools = Tools::with(&[("a2a", LISTING)])?;
    let directory = tempfile::tempdir()?;
    seeded(directory.path(), &["", "p1"])?;
    assert_eq!(channel(&tools, directory.path()).leave("p1")?, 1);
    Ok(())
}

#[test]
fn joining_drops_the_dead_but_keeps_the_joiner_and_the_live() -> TestResult {
    let tools = Tools::with(&[("a2a", LISTING)])?;
    let directory = tempfile::tempdir()?;
    seeded(directory.path(), &["p2", "p3"])?;
    channel(&tools, directory.path()).join("p4", 0)?;
    assert_eq!(cursor(directory.path(), "p3")?, None);
    assert_eq!(cursor(directory.path(), "p2")?, Some(0));
    assert_eq!(cursor(directory.path(), "p4")?, Some(0));
    Ok(())
}
