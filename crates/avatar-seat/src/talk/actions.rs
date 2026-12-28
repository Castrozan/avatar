use super::REMOTE_SEAT;
use super::arguments::{
    asks_for_the_remote_seat, opens_a_seated_conversation, reported_seat, with_the_remote_seat,
};
use super::carry::RemoteTalk;
use super::closing::close_everywhere;
use super::forward::{forward, forward_command};
use super::presence::user_is_here;
use crate::edges::EdgeFailure;
use crate::local::{LocalSeat, SeatFailure, hide_window, show_window};

const OPEN_TIMEOUT_SECONDS: u64 = 120;
const CONVERSATION_PAGE: &str = "";

fn verb_is(arguments: &[String], verb: &str) -> bool {
    arguments.first().is_some_and(|first| first == verb)
}

pub(crate) fn carry_out(
    talk: &RemoteTalk<'_>,
    arguments: &[String],
    stdout: &mut String,
) -> Result<i32, SeatFailure> {
    if opens_here(&talk.local, arguments)? {
        return open_here(talk, arguments, stdout);
    }
    if verb_is(arguments, "close") {
        return close_everywhere(talk, arguments, stdout);
    }
    if moves_the_window_of_a_seat_held_here(&talk.local, arguments) {
        return move_window_here(talk, arguments);
    }
    Ok(forward(talk, arguments)?)
}

fn opens_here(local: &LocalSeat<'_>, arguments: &[String]) -> Result<bool, EdgeFailure> {
    if !verb_is(arguments, "open") {
        return Ok(false);
    }
    if asks_for_the_remote_seat(arguments) {
        return Ok(true);
    }
    Ok(opens_a_seated_conversation(arguments) && user_is_here(local)?)
}

fn moves_the_window_of_a_seat_held_here(local: &LocalSeat<'_>, arguments: &[String]) -> bool {
    let is_window_verb = matches!(arguments, [verb] if verb == "show" || verb == "hide");
    is_window_verb && local.attached()
}

fn open_here(
    talk: &RemoteTalk<'_>,
    arguments: &[String],
    stdout: &mut String,
) -> Result<i32, SeatFailure> {
    let local = &talk.local;
    let command = forward_command(talk, &with_the_remote_seat(arguments));
    let held = seat_held_here(local)?;
    if !held {
        local.reach(CONVERSATION_PAGE)?;
    }
    let opened = local.processes.run(&command, OPEN_TIMEOUT_SECONDS, true)?;
    stdout.push_str(&opened.stdout);
    let seated = opened.code == 0 && reports_the_remote_seat(&opened.stdout);
    if !held && !seated {
        local.leave()?;
    }
    if !held && seated {
        local.sit(CONVERSATION_PAGE)?;
    }
    if seated {
        local.wait_until_listening();
    }
    Ok(opened.code)
}

fn reports_the_remote_seat(status_output: &str) -> bool {
    reported_seat(status_output).is_some_and(|seat| seat == REMOTE_SEAT)
}

fn seat_held_here(local: &LocalSeat<'_>) -> Result<bool, EdgeFailure> {
    Ok(local.attached() || local.meeting_seat_kept_here()?)
}

fn move_window_here(talk: &RemoteTalk<'_>, arguments: &[String]) -> Result<i32, SeatFailure> {
    let code = forward(talk, arguments)?;
    if code == 0 {
        move_window(&talk.local, verb_is(arguments, "show"))?;
    }
    Ok(code)
}

fn move_window(local: &LocalSeat<'_>, showing: bool) -> Result<(), EdgeFailure> {
    if showing {
        show_window(local)
    } else {
        hide_window(local)
    }
}
