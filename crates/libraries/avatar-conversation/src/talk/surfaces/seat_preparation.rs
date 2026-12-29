use avatar_floor::quiet::Seat;

use crate::talk::failure::TalkFailure;
use crate::talk::ports::{Clock, Subprocess};
use crate::talk::surfaces::discord;

pub fn prepare(
    boundary: &mut (impl Subprocess + Clock),
    seat: Seat,
    bot: Option<&str>,
) -> Result<(), TalkFailure> {
    match seat {
        Seat::Discord => discord::join(boundary, bot),
        Seat::Room => Ok(()),
    }
}
