use avatar_listening::conversation_state::decide;

use super::live::LiveOpening;
use super::perform::perform;
use super::ports::MacTalkRoom;
use crate::failure::Failure;

pub fn carry_out(
    room: &mut impl MacTalkRoom,
    live: &mut impl LiveOpening,
    arguments: &[String],
) -> Result<i32, Failure> {
    let request = room.parse_request(arguments)?;
    let action = decide(room.phase(), request.command, None, None);
    Ok(perform(room, live, action, &request)?.unwrap_or(0))
}

pub fn run<Room: MacTalkRoom>(
    room: &mut Room,
    live: &mut impl LiveOpening,
    arguments: &[String],
) -> i32 {
    carry_out(room, live, arguments).unwrap_or_else(|failure| {
        room.print_error(&failure.message);
        1
    })
}
