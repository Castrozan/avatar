use super::fake::Fake;
use super::room_with;
use crate::fakes::TestResult;
use avatar_mac::talk::RoomCommands;

#[test]
fn leaving_the_channel_reports_how_many_members_remain() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut fake = Fake::default();
    fake.environment
        .insert("HERDR_PANE_ID".to_owned(), "p1".to_owned());
    fake.members.insert("p1".to_owned(), 0);
    fake.members.insert("p2".to_owned(), 0);
    let mut room = room_with(directory.path(), fake)?;
    assert_eq!(room.leave_the_channel()?, 1);
    Ok(())
}

#[test]
fn joining_the_channel_adds_this_pane_once() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut fake = Fake::default();
    fake.environment
        .insert("HERDR_PANE_ID".to_owned(), "p1".to_owned());
    let mut room = room_with(directory.path(), fake)?;
    room.join_the_channel()?;
    room.join_the_channel()?;
    assert_eq!(room.leave_the_channel()?, 0);
    Ok(())
}

#[test]
fn a_session_outside_any_pane_leaves_nobody_behind_so_its_close_ends_the_conversation() -> TestResult
{
    let directory = tempfile::tempdir()?;
    let mut fake = Fake::default();
    fake.members.insert("p1".to_owned(), 0);
    fake.members.insert("p2".to_owned(), 0);
    let mut room = room_with(directory.path(), fake)?;
    assert_eq!(room.leave_the_channel()?, 0);
    Ok(())
}
