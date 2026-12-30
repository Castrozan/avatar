use avatar_floor::channel::{AddressedTo, Joined};
use avatar_floor::quiet::{Entry, ListenerPurpose};
use avatar_routing::hearing::wake_phrase::WakeMatch;
use serde_json::Value;

use super::MEETING_SOURCE;
use crate::listener::boundaries::Boundaries;
use crate::listener::failure::Boundary;
use crate::listener::hearing::prompts::handed_the_prompt_at;
use crate::listener::machine::WakeListener;

pub(super) const STRANGER_DETAIL: &str = "stranger";
const UNKNOWN_SPEAKER_TAG: &str = " [unknown speaker]";
const CALLER_DETAIL: &str = "caller";
const SPEECH_ENDED: &str = "speech_ended";

#[derive(Debug)]
pub(in crate::listener) struct Untold {
    sequence: u64,
    line: String,
    to: AddressedTo,
    woken_pane: Option<String>,
    meant_pane: Option<String>,
    in_a_meeting: bool,
    spoken_until: Option<f64>,
}

impl Untold {
    pub(super) fn new(
        boundaries: Boundaries,
        turn: &Entry,
        to: AddressedTo,
        woken: Option<&WakeMatch>,
    ) -> Self {
        let woken_pane = woken.map(|found| found.session.pane.clone());
        let holder_pane = || {
            let holder = boundaries.seat.addressee().ok().flatten();
            holder.map(|held| held.pane)
        };
        let stranger = turn.details.get(STRANGER_DETAIL) == Some(&Value::Bool(true));
        let speaker = if stranger { UNKNOWN_SPEAKER_TAG } else { "" };
        let caller = turn.details.get(CALLER_DETAIL).and_then(Value::as_str);
        let caller = caller.map_or_else(String::new, |name| format!(" [from: {name}]"));
        Self {
            sequence: u64::try_from(turn.sequence).unwrap_or_default(),
            line: format!("[voice]{speaker}{caller} {} {}", to.tag(), turn.text),
            to,
            meant_pane: woken_pane.clone().or_else(holder_pane),
            woken_pane,
            in_a_meeting: turn.source.as_deref() == Some(MEETING_SOURCE),
            spoken_until: turn.details.get(SPEECH_ENDED).and_then(Value::as_f64),
        }
    }

    pub(super) fn follow(&mut self, from: &str, to: &str) {
        for pane in [&mut self.woken_pane, &mut self.meant_pane] {
            if pane.as_deref() == Some(from) {
                *pane = Some(to.to_owned());
            }
        }
    }

    fn asks_for_an_answer(&self, pane: &str) -> bool {
        match self.to {
            AddressedTo::Servant(_) => self.meant_pane.as_deref() == Some(pane),
            AddressedTo::Everyone | AddressedTo::Unknown => true,
            AddressedTo::Nobody => false,
        }
    }
}

fn host_of<'a>(boundaries: Boundaries, joined: &'a Joined) -> Option<&'a str> {
    let here = boundaries.effects.room_name();
    joined
        .host
        .as_deref()
        .filter(|host| here.as_deref() != Some(host))
}

fn tell(boundaries: Boundaries, untold: &Untold, joined: &Joined) -> Boundary<()> {
    let host = host_of(boundaries, joined);
    if untold.woken_pane.as_deref() != Some(&joined.pane) {
        if untold.asks_for_an_answer(&joined.pane) {
            let how = handed_the_prompt_at(boundaries.effects, (&joined.pane, host), &untold.line)?;
            report_told(boundaries, untold, &joined.pane, how);
        } else {
            report_left_alone(boundaries, untold, &joined.pane);
        }
    }
    boundaries.seat.note_told(&joined.pane, untold.sequence)
}

fn report_left_alone(boundaries: Boundaries, untold: &Untold, pane: &str) {
    let line = format!("Left {pane} out of line {}: {}", untold.sequence, untold.to.tag());
    boundaries.effects.report(&line);
}

fn report_told(boundaries: Boundaries, untold: &Untold, pane: &str, how: &str) {
    let since = untold.spoken_until.map_or_else(String::new, |ended| {
        let waited = boundaries.effects.wall_seconds() - ended;
        format!(", {waited:.1} s after the speech ended")
    });
    let line = format!("Told {pane} line {} by {how}{since}", untold.sequence);
    boundaries.effects.report(&line);
}

fn still_untold(boundaries: Boundaries, untold: &Untold) -> bool {
    let joined = match boundaries.seat.sessions_to_tell(untold.sequence) {
        Ok(joined) => joined,
        Err(failure) => {
            let line = format!("Could not read who joined: {}", failure.message());
            boundaries.effects.report(&line);
            return false;
        }
    };
    for session in joined.iter().filter(|session| !session.listening) {
        if let Err(failure) = tell(boundaries, untold, session) {
            let line = format!(
                "Dropped line {} for {}: {}",
                untold.sequence,
                session.pane,
                failure.message()
            );
            boundaries.effects.report(&line);
        }
    }
    joined.iter().any(|session| session.listening)
}

pub(super) fn tell_the_joined(listener: &mut WakeListener, boundaries: Boundaries) {
    let purpose = boundaries.seat.listening_purpose().ok().flatten();
    if listener.dry_run || purpose != Some(ListenerPurpose::Conversation) {
        for untold in listener.untold.drain(..) {
            let line = format!(
                "Dropped line {}: the room is no longer an open conversation",
                untold.sequence
            );
            boundaries.effects.report(&line);
        }
    }
    listener
        .untold
        .retain(|untold| !untold.in_a_meeting && still_untold(boundaries, untold));
}
