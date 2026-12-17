use avatar_listening::conversation_state::ConversationPhase;

use super::ending::{after_cleanup, end};
use super::ports::MeetingRoom;
use super::steps::{begin_listening, refuse_while_a_conversation_is_open, wait_for_the_seat};
use crate::failure::Failure;

fn listen_silently(room: &mut impl MeetingRoom, language: Option<&str>) -> Result<(), Failure> {
    room.restore_defaults()?;
    begin_listening(room, language)?;
    wait_for_the_seat(room)?;
    room.route_defaults_to_the_call()
}

pub fn begin_hearing_the_call(
    room: &mut impl MeetingRoom,
    language: Option<&str>,
) -> Result<(), Failure> {
    refuse_while_a_conversation_is_open(room)?;
    listen_silently(room, language).map_err(|failure| after_cleanup(room, failure))
}

pub fn end_hearing_the_call(room: &mut impl MeetingRoom) -> Result<(), Failure> {
    end(room)
}

pub fn hears_the_call(room: &mut impl MeetingRoom) -> bool {
    room.phase() == ConversationPhase::Meeting
}
