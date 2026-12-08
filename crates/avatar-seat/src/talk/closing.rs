use super::LONGEST_SEAT_SECONDS;
use super::arguments::reports_still_open;
use super::carry::RemoteTalk;
use super::forward::forward_command;
use crate::edges::EdgeFailure;
use crate::local::{LocalSeat, SeatFailure};

pub(super) fn close_everywhere(
    talk: &RemoteTalk<'_>,
    arguments: &[String],
    stdout: &mut String,
) -> Result<i32, SeatFailure> {
    let local = &talk.local;
    let command = forward_command(talk, arguments);
    let closed = local.processes.run(&command, LONGEST_SEAT_SECONDS, true)?;
    stdout.push_str(&closed.stdout);
    if !(reports_still_open(&closed.stdout) || seat_kept_for_a_meeting(local)?) {
        local.leave()?;
    }
    Ok(closed.code)
}

fn seat_kept_for_a_meeting(local: &LocalSeat<'_>) -> Result<bool, EdgeFailure> {
    Ok(local.meeting_held() || local.meeting_seat_kept_here()?)
}
