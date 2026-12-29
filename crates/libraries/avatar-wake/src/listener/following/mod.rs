use avatar_floor::quiet::{
    ARM_CHECK_SECONDS, Entry, TRANSCRIPT_POLL_SECONDS, close_when_the_call_ended,
    close_when_the_holder_left,
};
use closing::{QuietView, holder_gone_seconds};
use serde_json::Value;

use super::boundaries::Boundaries;
use super::bridge::with_addressing;
use super::failure::Boundary;
use super::machine::{Phase, WakeListener};
use super::records::report_conversation;
use crate::arbitration::holder_presence::HolderAbsence;

mod closing;
mod delivery;
mod label;
mod moving;
mod telling;

use delivery::{conversation_entry, hand_and_deliver};
use label::note_the_addressee;
use moving::follow_moved_sessions;
pub(super) use telling::Untold;
use telling::tell_the_joined;

pub(super) const MEETING_SOURCE: &str = "meeting";

pub(super) fn begin(listener: &mut WakeListener, boundaries: Boundaries) -> Phase {
    let entries = boundaries.seat.transcript_entries().unwrap_or_default();
    listener.conversation.start(&entries);
    listener.untold.clear();
    listener.addressing.recent_turns.clear();
    listener.holder_absence = HolderAbsence::default();
    Phase::Following {
        check_at: boundaries.effects.monotonic() + ARM_CHECK_SECONDS,
    }
}

pub(super) fn follow(listener: &mut WakeListener, boundaries: Boundaries, check_at: f64) -> Phase {
    if boundaries.effects.monotonic() < check_at {
        poll(listener, boundaries);
        return Phase::Following { check_at };
    }
    check(listener, boundaries)
}

fn check(listener: &mut WakeListener, boundaries: Boundaries) -> Phase {
    if !boundaries.seat.conversation_listening() {
        return Phase::Choosing;
    }
    let panes = boundaries.effects.agent_panes();
    if let Some(panes) = &panes {
        follow_moved_sessions(listener, boundaries, panes);
    }
    let holder_gone_seconds =
        holder_gone_seconds(&mut listener.holder_absence, boundaries, panes.as_deref());
    let quiet = QuietView {
        boundaries,
        holder_gone_seconds,
    };
    close_for_the_quiet_turn(listener.dry_run, &quiet);
    next_check(boundaries)
}

fn next_check(boundaries: Boundaries) -> Phase {
    Phase::Following {
        check_at: boundaries.effects.monotonic() + ARM_CHECK_SECONDS,
    }
}

fn poll(listener: &mut WakeListener, boundaries: Boundaries) {
    read_conversation(listener, boundaries);
    tell_the_joined(listener, boundaries);
    boundaries.effects.sleep(TRANSCRIPT_POLL_SECONDS);
}

fn close_for_the_quiet_turn(dry_run: bool, quiet: &QuietView) {
    if !close_when_the_call_ended(quiet, dry_run) {
        let _closed = close_when_the_holder_left(quiet, dry_run);
    }
}

pub(super) fn read_conversation(listener: &mut WakeListener, boundaries: Boundaries) {
    if let Err(failure) = turn_on_new_entries(listener, boundaries) {
        let line = format!("Dropped a conversation turn: {}", failure.message());
        boundaries.effects.report(&line);
    }
}

fn turn_on_new_entries(listener: &mut WakeListener, boundaries: Boundaries) -> Boundary<()> {
    let entries = boundaries.seat.transcript_entries()?;
    for entry in listener.conversation.new_entries(&entries) {
        if dictated(boundaries, entry) {
            boundaries
                .effects
                .report("Dropped a conversation line: Hex was dictating while it was spoken");
            continue;
        }
        report_conversation(boundaries.effects, entry);
        let heard_at = boundaries.effects.now();
        let turn = listener.conversation.completed_turn(entry, heard_at);
        decide_whom_it_addresses(listener, boundaries, turn)?;
    }
    let quiet_turn = quiet_turn(listener, boundaries);
    decide_whom_it_addresses(listener, boundaries, quiet_turn)
}

fn dictated(boundaries: Boundaries, entry: &Entry) -> bool {
    let moment = |name| entry.details.get(name).and_then(Value::as_f64);
    match (moment("segment_opened"), moment("segment_closed")) {
        (Some(from), Some(to)) => boundaries.effects.dictated_between(from, to),
        _ => false,
    }
}

fn quiet_turn(listener: &mut WakeListener, boundaries: Boundaries) -> Option<Entry> {
    let now = boundaries.effects.now();
    let speaking = || boundaries.seat.speech_in_progress();
    listener.conversation.turn_ended_in_quiet(now, speaking)
}

fn decide_whom_it_addresses(
    listener: &mut WakeListener,
    boundaries: Boundaries,
    turn: Option<Entry>,
) -> Boundary<()> {
    let Some(turn) = turn else { return Ok(()) };
    let entry = conversation_entry(&turn);
    let found = with_addressing(listener, boundaries, |addressing, _| {
        addressing.conversation_match(&entry)
    });
    let to = note_the_addressee(boundaries, &turn, found.as_ref())?;
    listener.untold.push(Untold::new(&turn, to, found.as_ref()));
    match found {
        Some(matched) => hand_and_deliver(listener.dry_run, boundaries, (&matched, &turn)),
        None => Ok(()),
    }
}
