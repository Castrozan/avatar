use avatar_floor::channel::AddressedTo;

use crate::talk::effects::report_lines::withheld_line;
use crate::talk::failure::TalkFailure;
use crate::talk::hearing::{POLL_SECONDS, read_since};
use crate::talk::ports::{Boundaries, Channel, Clock, Environment, Files, RoomClaim, RoomClaims};
use crate::talk::state::channel::last_heard;
use crate::talk::state::this_pane;
use crate::turn_taking::{WithheldReason, queued_behind_a_stopped_reply};

const STOPPED_REPLY_FILE: &str = "stopped-reply";
const SPEECH_IN_PROGRESS_MARKER: &str = "speech-in-progress";
const QUIET_WAIT_SECONDS: f64 = 3.0;

fn queued(boundary: &mut (impl Files + Clock)) -> bool {
    let modified = boundary.modified_at(STOPPED_REPLY_FILE);
    let age = modified.map(|at| boundary.wall() - at);
    queued_behind_a_stopped_reply(age)
}

fn keep_waiting(boundary: &mut (impl Files + Clock), deadline: f64) -> bool {
    let waiting = boundary.monotonic() < deadline;
    if waiting {
        boundary.sleep(POLL_SECONDS);
    }
    waiting
}

fn quiet_within(boundary: &mut (impl Files + Clock), seconds: f64) -> bool {
    let deadline = boundary.monotonic() + seconds;
    let mut present = boundary.exists(SPEECH_IN_PROGRESS_MARKER);
    while present && keep_waiting(boundary, deadline) {
        present = boundary.exists(SPEECH_IN_PROGRESS_MARKER);
    }
    !present
}

fn unheard_words(boundary: &mut impl Boundaries) -> Result<bool, TalkFailure> {
    let heard = last_heard(boundary)?;
    let mut undecided = false;
    for entry in read_since(boundary, heard)? {
        match boundary.addressed_to(entry.sequence)? {
            Some(AddressedTo::Nobody) => undecided = false,
            Some(_) => return Ok(true),
            None => undecided = true,
        }
    }
    Ok(undecided)
}

fn left_out_of_the_room(
    boundary: &mut (impl RoomClaims + Channel + Environment),
) -> Result<bool, TalkFailure> {
    let Some(pane) = this_pane(boundary).filter(|pane| !pane.is_empty()) else {
        return Ok(false);
    };
    let claim = boundary.claim_the_room(&pane)?;
    Ok(matches!(claim, RoomClaim::HeldBy(_)) && boundary.cursor(&pane)?.is_none())
}

pub(super) fn withheld_reason(
    boundary: &mut impl Boundaries,
) -> Result<Option<WithheldReason>, TalkFailure> {
    if left_out_of_the_room(boundary)? {
        return Ok(Some(WithheldReason::Floor));
    }
    if queued(boundary) {
        return Ok(Some(WithheldReason::Queued));
    }
    if !quiet_within(boundary, QUIET_WAIT_SECONDS) {
        return Ok(Some(WithheldReason::Speaking));
    }
    Ok(unheard_words(boundary)?.then_some(WithheldReason::Unheard))
}

pub(super) fn remember_stopped_reply(files: &mut impl Files) {
    files.touch(STOPPED_REPLY_FILE);
}

pub(super) fn withhold(files: &mut impl Files, reason: WithheldReason) -> String {
    if reason != WithheldReason::Floor {
        remember_stopped_reply(files);
    }
    withheld_line(reason)
}
