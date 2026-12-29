use super::request::TalkRequest;
use crate::failure::Failure;
use crate::session::{Console, RoomSession, SeatControl};
use crate::stage::Stage;
use crate::turns::RoomTurns;

pub trait SeatProbe {
    fn seat_did_not_attach_message(&self) -> String;
}

pub trait Reports {
    fn print_status(&mut self, is_open: bool, live: bool, seat: Option<&str>);
    fn print_left(&mut self);
    fn print_closed(&mut self);
}

pub trait RoomCommands {
    fn parse_request(&mut self, arguments: &[String]) -> Result<TalkRequest, Failure>;
    fn hear(&mut self, request: &TalkRequest) -> Result<(), Failure>;
    fn follow(&mut self, request: &TalkRequest) -> Result<(), Failure>;
    fn join_the_channel(&mut self) -> Result<(), Failure>;
    fn leave_the_channel(&mut self) -> Result<usize, Failure>;
    fn drop_queued_voice_lines(&mut self);
}

pub trait MacTalkRoom:
    Stage + RoomSession + SeatControl + SeatProbe + Reports + RoomCommands + RoomTurns + Console
{
}

impl<Candidate> MacTalkRoom for Candidate where
    Candidate: Stage
        + RoomSession
        + SeatControl
        + SeatProbe
        + Reports
        + RoomCommands
        + RoomTurns
        + Console
{
}
