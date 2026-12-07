use avatar_floor::channel::AddressedTo;

use crate::talk::failure::TalkFailure;
use crate::talk::ports::{Channel, Clock, Units};

const WAKE_UNIT: &str = "avatar-wake.service";
const WAKE_VERDICT_SECONDS: f64 = 2.0;
const POLL_SECONDS: f64 = 0.1;

fn verdict_due(boundary: &mut impl Clock, deadline: f64) -> bool {
    let waiting = boundary.monotonic() < deadline;
    if waiting {
        boundary.sleep(POLL_SECONDS);
    }
    waiting
}

pub(super) fn addressee_of_line(
    boundary: &mut (impl Channel + Units + Clock),
    sequence: u64,
) -> Result<AddressedTo, TalkFailure> {
    let deadline = boundary.monotonic() + WAKE_VERDICT_SECONDS;
    let mut judged = boundary.addressed_to(sequence)?;
    while judged.is_none() && boundary.unit_active(WAKE_UNIT) && verdict_due(boundary, deadline) {
        judged = boundary.addressed_to(sequence)?;
    }
    Ok(judged.unwrap_or(AddressedTo::Unknown))
}

#[must_use]
pub(super) fn tag_of(addressee: &AddressedTo) -> String {
    match addressee {
        AddressedTo::Servant(servant) => format!("[to: {servant}]"),
        AddressedTo::Everyone => "[to: everyone]".to_owned(),
        AddressedTo::Unknown => "[to: unknown]".to_owned(),
    }
}
