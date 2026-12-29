use std::ops::ControlFlow;

use avatar_floor::channel::AddressedTo;

use super::finished::wait_for_finished_speech;
use super::label::addressee_of_line;
use super::transcript::wait_since;
use super::watch::ListeningWatch;
use crate::talk::effects::CLOSED_MESSAGE;
use crate::talk::failure::TalkFailure;
use crate::talk::ports::Boundaries;
use crate::talk::state::channel::{ensure_member, last_heard, remember};
use crate::utterances::{HeardEntry, consumed_utterance, still_listening};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeardLine {
    pub text: String,
    pub addressee: AddressedTo,
    pub stranger: bool,
}

fn ensure_open(
    boundary: &mut impl Boundaries,
    watch: &mut ListeningWatch,
) -> Result<(), TalkFailure> {
    let open = watch.still_open(boundary);
    still_listening(open).map_err(|_| TalkFailure::new(CLOSED_MESSAGE))
}

fn first_entries_round(
    boundary: &mut impl Boundaries,
    deadline: f64,
    watch: &mut ListeningWatch,
) -> Result<ControlFlow<Vec<HeardEntry>>, TalkFailure> {
    ensure_open(boundary, watch)?;
    ensure_member(boundary)?;
    let slice = (deadline - boundary.monotonic()).clamp(0.0, 1.0);
    let heard = last_heard(boundary)?;
    let entries = wait_since(boundary, heard, slice)?;
    let finished = !entries.is_empty() || boundary.monotonic() >= deadline;
    Ok(finished
        .then_some(entries)
        .map_or(ControlFlow::Continue(()), ControlFlow::Break))
}

fn wait_for_first_entries(
    boundary: &mut impl Boundaries,
    wait_seconds: f64,
    watch: &mut ListeningWatch,
) -> Result<Vec<HeardEntry>, TalkFailure> {
    let deadline = boundary.monotonic() + wait_seconds;
    let mut flow = first_entries_round(boundary, deadline, watch)?;
    while flow.is_continue() {
        flow = first_entries_round(boundary, deadline, watch)?;
    }
    Ok(flow.break_value().unwrap_or_default())
}

fn consume(
    boundary: &mut impl Boundaries,
    entries: &[HeardEntry],
) -> Result<Option<HeardLine>, TalkFailure> {
    let Some(consumed) = consumed_utterance(entries) else {
        return Ok(None);
    };
    let addressee = addressee_of_line(boundary, consumed.last_sequence)?;
    let delivered_by_the_wake = last_heard(boundary)? >= consumed.last_sequence;
    remember(boundary, consumed.last_sequence)?;
    let text = consumed.text;
    let stranger = consumed.stranger;
    Ok((!delivered_by_the_wake).then_some(HeardLine {
        text,
        addressee,
        stranger,
    }))
}

pub fn next_utterance(
    boundary: &mut impl Boundaries,
    wait_seconds: f64,
    watch: &mut ListeningWatch,
) -> Result<Option<HeardLine>, TalkFailure> {
    let deadline = boundary.monotonic() + wait_seconds;
    loop {
        let left = (deadline - boundary.monotonic()).max(0.0);
        let first = wait_for_first_entries(boundary, left, watch)?;
        if first.is_empty() {
            return Ok(None);
        }
        let entries = wait_for_finished_speech(boundary, first, watch)?;
        match consume(boundary, &entries)? {
            Some(line) if line.addressee == AddressedTo::Nobody => {}
            line => return Ok(line),
        }
    }
}
