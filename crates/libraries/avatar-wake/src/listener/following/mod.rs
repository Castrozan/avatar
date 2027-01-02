use avatar_floor::channel::AddressedTo;
use avatar_floor::quiet::{
    ARM_CHECK_SECONDS, AVATAR_SPEAKER, Entry, SEGMENT_OPENED, TRANSCRIPT_POLL_SECONDS,
    close_when_the_call_ended, close_when_the_holder_left,
};
use closing::{QuietView, holder_gone_seconds};
use serde_json::Value;

use super::boundaries::Boundaries;
use super::bridge::with_addressing;
use super::failure::Boundary;
use super::machine::{Phase, WakeListener};
use super::records::report_conversation;
use crate::addressing;
use crate::addressing::{Heard, HeldKeys, Signals};
use crate::arbitration::holder_presence::HolderAbsence;

mod closing;
mod delivery;
mod label;
mod lull;
mod moving;
mod telling;

use delivery::{conversation_entry, hand_and_deliver};
use label::note_the_addressee;
pub(super) use lull::Lull;
use moving::follow_moved_sessions;
pub(super) use telling::Untold;
use telling::{STRANGER_DETAIL, tell_the_joined};

pub(super) const MEETING_SOURCE: &str = "meeting";
const SPEECH_ENDED: &str = "speech_ended";

pub(super) fn begin(listener: &mut WakeListener, boundaries: Boundaries) -> Phase {
    resume_the_conversation(listener, boundaries);
    listener.untold.clear();
    listener.addressing.recent_turns.clear();
    listener.addressing.holder_words.clear();
    listener.addressing.last_recognized = None;
    listener.holder_absence = HolderAbsence::default();
    listener.lull.begin(boundaries.effects.monotonic());
    Phase::Following {
        check_at: boundaries.effects.monotonic() + ARM_CHECK_SECONDS,
    }
}

fn resume_the_conversation(listener: &mut WakeListener, boundaries: Boundaries) {
    match boundaries.seat.judged_through() {
        Ok(sequence) => {
            let through = i64::try_from(sequence).unwrap_or(i64::MAX);
            listener.conversation.resume_after(through);
        }
        Err(failure) => {
            let line = format!("Could not read which lines were judged: {}", failure.message());
            boundaries.effects.report(&line);
            let entries = boundaries.seat.transcript_entries().unwrap_or_default();
            listener.conversation.start(&entries);
        }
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
    if !listener.dry_run && !boundaries.seat.speech_in_progress() {
        listener.lull.invite(boundaries);
    }
    next_check(boundaries)
}

fn next_check(boundaries: Boundaries) -> Phase {
    Phase::Following {
        check_at: boundaries.effects.monotonic() + ARM_CHECK_SECONDS,
    }
}

fn poll(listener: &mut WakeListener, boundaries: Boundaries) {
    if boundaries.seat.speech_in_progress() {
        boundaries
            .effects
            .prepare_to_decide(addressing::Phase::Conversation);
    }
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
        report_conversation(boundaries.effects, entry);
        listener.lull.heard(entry, boundaries.effects.monotonic());
        if entry.speaker.as_deref() == Some(AVATAR_SPEAKER) {
            listener.addressing.holder_words.clone_from(&entry.text);
        }
        let heard_at = boundaries.effects.now();
        let turn = listener.conversation.completed_turn(entry, heard_at);
        decide_whom_it_addresses(listener, boundaries, turn)?;
    }
    let quiet_turn = quiet_turn(listener, boundaries);
    decide_whom_it_addresses(listener, boundaries, quiet_turn)
}

fn signals_of(boundaries: Boundaries, turn: &Entry) -> Signals {
    let moment = |name| turn.details.get(name).and_then(Value::as_f64);
    let stranger = turn.details.get(STRANGER_DETAIL) == Some(&Value::Bool(true));
    match (moment(SEGMENT_OPENED), moment(SPEECH_ENDED)) {
        (Some(from), Some(to)) => {
            Signals::of(&boundaries.effects.held_keys(from, to), to - from, stranger)
        }
        _ => Signals::of(&HeldKeys::default(), 0.0, stranger),
    }
}

fn meant_for_nobody(boundaries: Boundaries, turn: &Entry) -> Boundary<()> {
    let sequence = u64::try_from(turn.sequence).unwrap_or_default();
    boundaries
        .seat
        .note_addressee(sequence, &AddressedTo::Nobody)?;
    boundaries
        .effects
        .report("Dropped a conversation line: the decision model judged it meant for nobody");
    Ok(())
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
    let entry = conversation_entry(&turn, signals_of(boundaries, &turn));
    let heard = with_addressing(listener, boundaries, |addressing, _| {
        addressing.conversation_match(&entry)
    });
    let found = match heard {
        Heard::Nobody => return meant_for_nobody(boundaries, &turn),
        Heard::Turned(matched) => Some(matched),
        Heard::Kept => None,
    };
    let to = note_the_addressee(boundaries, &turn, found.as_ref())?;
    let untold = Untold::new(boundaries, &turn, to, found.as_ref());
    listener.untold.push(untold);
    match found {
        Some(matched) => hand_and_deliver(listener.dry_run, boundaries, (&matched, &turn)),
        None => Ok(()),
    }
}
