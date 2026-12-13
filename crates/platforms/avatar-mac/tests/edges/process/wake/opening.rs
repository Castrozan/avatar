use avatar_floor::addressee::Addressee;
use avatar_wake::mac::MacEdges;

use super::edges;
use crate::fakes::{TestResult, executable, logged};

fn woken(host: Option<&str>) -> Addressee {
    Addressee {
        pane: "block:7".to_owned(),
        servant: "Mara".to_owned(),
        heard_through: 0,
        host: host.map(str::to_owned),
    }
}

#[test]
fn the_conversation_opens_here_when_the_command_succeeds() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut edges = edges(directory.path(), 1)?;
    assert_eq!(edges.open_here(&woken(None)), Ok(true));
    edges.open_command = vec![
        executable(directory.path(), "no", "exit 1")?
            .display()
            .to_string(),
    ];
    assert_eq!(edges.open_here(&woken(None)), Ok(false));
    Ok(())
}

#[test]
fn the_conversation_opens_as_the_session_the_wake_woke() -> TestResult {
    let directory = tempfile::tempdir()?;
    let edges = edges(directory.path(), 1)?;
    assert_eq!(edges.open_here(&woken(Some("rin"))), Ok(true));
    let log = logged(&directory.path().join("open.log"));
    assert_eq!(log.trim(), "block:7 rin");
    Ok(())
}
