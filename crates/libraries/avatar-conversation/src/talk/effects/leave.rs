use avatar_floor::quiet::Seat;
use avatar_holder::default_holder::DefaultHolder;

use crate::talk::effects::close::close_conversation;
use crate::talk::effects::default_holder::{floor_returns_to, take_the_floor};
use crate::talk::effects::report_lines::{floor_returned_line, left_line};
use crate::talk::failure::TalkFailure;
use crate::talk::ports::Boundaries;
use crate::talk::state::addressee::holder_other_than;
use crate::talk::state::channel::{last_heard, leave_channel};
use crate::talk::state::discord_bots::unregister;
use crate::talk::state::seat::current as current_seat;
use crate::talk::state::this_pane;
use crate::talk::surfaces::discord;

fn hand_off_the_floor(
    boundary: &mut impl Boundaries,
    member: &str,
    heard: u64,
) -> Result<(), TalkFailure> {
    if holder_other_than(boundary, Some(member))?.is_some() {
        return Ok(());
    }
    match floor_returns_to(boundary, Some(member))? {
        Some(holder) => take_the_floor(boundary, &holder, heard),
        None => boundary.release_the_room(),
    }
}

fn leave_and_hand_off(
    boundary: &mut impl Boundaries,
    member: &str,
    heard: u64,
) -> Result<usize, TalkFailure> {
    let remaining = leave_channel(boundary)?;
    if remaining > 0 {
        hand_off_the_floor(boundary, member, heard)?;
    }
    Ok(remaining)
}

pub fn leave_the_channel(boundary: &mut impl Boundaries) -> Result<usize, TalkFailure> {
    let Some(member) = this_pane(boundary) else {
        return Ok(0);
    };
    let heard = last_heard(boundary)?;
    leave_and_hand_off(boundary, &member, heard)
}

pub(super) fn leave_the_conversation(
    boundary: &mut impl Boundaries,
    member: &str,
) -> Result<(), TalkFailure> {
    let heard = last_heard(boundary)?;
    if leave_and_hand_off(boundary, member, heard)? > 0 {
        release_the_bot(boundary)?;
        boundary.print_out(&format!("{}\n", left_line()));
        return Ok(());
    }
    match floor_returns_to(boundary, Some(member))? {
        Some(holder) => return_the_floor(boundary, &holder, heard),
        None => close_conversation(boundary),
    }
}

fn release_the_bot(boundary: &mut impl Boundaries) -> Result<(), TalkFailure> {
    if current_seat(boundary)? != Seat::Discord {
        return Ok(());
    }
    if let Some(bot) = unregister(boundary)? {
        discord::release(boundary, bot);
    }
    Ok(())
}

fn return_the_floor(
    boundary: &mut impl Boundaries,
    holder: &DefaultHolder,
    heard: u64,
) -> Result<(), TalkFailure> {
    take_the_floor(boundary, holder, heard)?;
    boundary.print_out(&format!("{}\n", floor_returned_line(&holder.servant())));
    Ok(())
}
