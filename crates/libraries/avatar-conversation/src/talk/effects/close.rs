use avatar_floor::addressee::Addressee;
use avatar_floor::quiet::Seat;
use avatar_listening::conversation_state::ConversationPhase;

use super::COMMAND_TIMEOUT_SECONDS;
use crate::talk::effects::leave::leave_the_conversation;
use crate::talk::effects::report_lines::{closed_line, room_held_by_line};
use crate::talk::effects::voice_lines::drop_queued_voice_lines;
use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::{run_checked, run_unchecked};
use crate::talk::ports::{Boundaries, Console, Files};
use crate::talk::state::addressee::holder_other_than;
use crate::talk::state::phase::phase;
use crate::talk::state::seat::current as current_seat;
use crate::talk::state::{CONVERSATION_TARGET, MEETING_TARGET, this_pane};
use crate::talk::surfaces::discord;
use crate::talk::surfaces::window::hide_everywhere;

fn silence_and_leave(boundary: &mut impl Boundaries, seat: Seat) -> Result<(), TalkFailure> {
    let argv = ["avatar", "command", "stop-speaking"];
    run_unchecked(boundary, &argv, Some(COMMAND_TIMEOUT_SECONDS))?;
    if seat == Seat::Discord {
        discord::leave_all(boundary, None);
    }
    Ok(())
}

pub fn close_conversation(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    let seat = current_seat(boundary)?;
    silence_and_leave(boundary, seat)?;
    boundary.stop(CONVERSATION_TARGET)?;
    drop_queued_voice_lines(boundary);
    boundary.erase_session_records()?;
    stop_the_avatar(boundary)?;
    boundary.print_out(&format!("{}\n", closed_line()));
    Ok(())
}

fn stop_the_avatar(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    if boundary.unit_active(MEETING_TARGET) {
        return hide_everywhere(boundary);
    }
    run_checked(boundary, &["avatar", "stop"], Some(COMMAND_TIMEOUT_SECONDS)).map(|_| ())
}

pub fn leave_meeting(console: &mut impl Console) -> Result<(), TalkFailure> {
    console.print_out(&format!("{}\n", closed_line()));
    Ok(())
}

pub fn close_or_return_the_floor(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    let pane = this_pane(boundary);
    let phase = phase(boundary);
    if let Some(holder) = live_holder_other_than(boundary, phase, pane.as_deref())? {
        boundary.print_out(&format!("{}\n", room_held_by_line(&holder.servant)));
        return Ok(());
    }
    match pane.filter(|_| phase == ConversationPhase::Open) {
        Some(member) => leave_the_conversation(boundary, &member),
        None => close_conversation(boundary),
    }
}

fn live_holder_other_than(
    files: &mut impl Files,
    phase: ConversationPhase,
    pane: Option<&str>,
) -> Result<Option<Addressee>, TalkFailure> {
    if phase == ConversationPhase::Live {
        return holder_other_than(files, pane);
    }
    Ok(None)
}
