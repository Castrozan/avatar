use super::addressee::current;
use crate::talk::failure::TalkFailure;
use crate::talk::hearing::read_since;
use crate::talk::ports::{Channel, Environment, Files};
use crate::talk::state::this_pane;
use crate::utterances;

const LEFT_MESSAGE: &str = "This session left the conversation";

#[must_use]
pub fn member_of(environment: &impl Environment) -> String {
    this_pane(environment).unwrap_or_default()
}

fn named_through(boundary: &mut (impl Files + Environment)) -> Result<Option<u64>, TalkFailure> {
    let member = member_of(boundary);
    let named = current(boundary)?.filter(|addressee| addressee.pane == member);
    Ok(named.and_then(|addressee| u64::try_from(addressee.heard_through).ok()))
}

pub fn ensure_member(boundary: &mut (impl Channel + Environment)) -> Result<(), TalkFailure> {
    let member = member_of(boundary);
    let present = boundary.cursor(&member)?.is_some();
    present
        .then_some(())
        .ok_or_else(|| TalkFailure::new(LEFT_MESSAGE))
}

pub fn last_heard(boundary: &mut (impl Channel + Files + Environment)) -> Result<u64, TalkFailure> {
    let member = member_of(boundary);
    let cursor = boundary.cursor(&member)?.unwrap_or(0);
    Ok(utterances::last_heard(cursor, named_through(boundary)?))
}

pub fn remember(
    boundary: &mut (impl Channel + Environment),
    sequence: u64,
) -> Result<(), TalkFailure> {
    let member = member_of(boundary);
    boundary.advance(&member, sequence)
}

fn latest_sequence(files: &mut impl Files) -> Result<u64, TalkFailure> {
    Ok(read_since(files, 0)?
        .last()
        .map_or(0, |entry| entry.sequence))
}

pub fn join_channel(
    boundary: &mut (impl Channel + Files + Environment),
) -> Result<(), TalkFailure> {
    let member = member_of(boundary);
    if boundary.cursor(&member)?.is_some() {
        return Ok(());
    }
    let start = match named_through(boundary)? {
        Some(through) => through,
        None => latest_sequence(boundary)?,
    };
    boundary.join(&member, start).map(|_| ())
}

pub fn leave_channel(boundary: &mut (impl Channel + Environment)) -> Result<usize, TalkFailure> {
    let member = member_of(boundary);
    boundary.leave(&member)
}
