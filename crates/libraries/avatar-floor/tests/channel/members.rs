use avatar_floor::channel::{advance, cursor, join, leave};
use tempfile::tempdir;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn a_pane_joins_with_the_cursor_it_asks_for() -> TestResult {
    let directory = tempdir()?;
    assert_eq!(join(directory.path(), "pane-1", 4, None)?, 4);
    assert_eq!(cursor(directory.path(), "pane-1")?, Some(4));
    Ok(())
}

#[test]
fn joining_again_keeps_the_cursor_the_pane_already_has() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "pane-1", 4, None)?;
    advance(directory.path(), "pane-1", 9)?;
    assert_eq!(join(directory.path(), "pane-1", 2, None)?, 9);
    Ok(())
}

#[test]
fn every_member_keeps_its_own_cursor() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "pane-1", 0, None)?;
    join(directory.path(), "pane-2", 0, None)?;
    advance(directory.path(), "pane-1", 7)?;
    assert_eq!(cursor(directory.path(), "pane-1")?, Some(7));
    assert_eq!(cursor(directory.path(), "pane-2")?, Some(0));
    Ok(())
}

#[test]
fn a_cursor_never_moves_back() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "pane-1", 0, None)?;
    advance(directory.path(), "pane-1", 7)?;
    advance(directory.path(), "pane-1", 3)?;
    assert_eq!(cursor(directory.path(), "pane-1")?, Some(7));
    Ok(())
}

#[test]
fn leaving_reports_how_many_members_remain() -> TestResult {
    let directory = tempdir()?;
    join(directory.path(), "pane-1", 0, None)?;
    join(directory.path(), "pane-2", 0, None)?;
    assert_eq!(leave(directory.path(), "pane-1")?, 1);
    assert_eq!(cursor(directory.path(), "pane-1")?, None);
    assert_eq!(leave(directory.path(), "pane-2")?, 0);
    Ok(())
}

#[test]
fn a_pane_that_never_joined_has_no_cursor() -> TestResult {
    let directory = tempdir()?;
    assert_eq!(cursor(directory.path(), "pane-1")?, None);
    advance(directory.path(), "pane-1", 5)?;
    assert_eq!(cursor(directory.path(), "pane-1")?, None);
    Ok(())
}

fn joining(path: &std::path::Path, index: u64) -> std::thread::JoinHandle<std::io::Result<u64>> {
    let path = path.to_owned();
    std::thread::spawn(move || join(&path, &format!("pane-{index}"), index, None))
}

#[test]
fn concurrent_joins_and_advances_lose_no_member() -> TestResult {
    let directory = tempdir()?;
    let path = directory.path().to_owned();
    let workers: Vec<_> = (0..8).map(|index| joining(&path, index)).collect();
    for worker in workers {
        worker.join().map_err(|_| "a worker panicked")??;
    }
    for index in 0..8 {
        assert_eq!(cursor(&path, &format!("pane-{index}"))?, Some(index));
    }
    Ok(())
}
