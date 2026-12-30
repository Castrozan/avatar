use avatar_floor::quiet::Entry;
use avatar_routing::hearing::wake_phrase::WakeMatch;
use serde_json::Value;

use super::{MEETING_SOURCE, SEGMENT_OPENED, SPEECH_ENDED};
use crate::addressing::{ConversationEntry, Signals};
use crate::listener::boundaries::Boundaries;
use crate::listener::failure::Boundary;
use crate::listener::hearing::{addressee_of, room_open_for};
use crate::listener::hearing::prompts::{Dispatch, deliver};
use crate::listener::hearing::setting::Setting;

pub(super) fn hand_and_deliver(
    dry_run: bool,
    boundaries: Boundaries,
    (matched, turn): (&WakeMatch, &Entry),
) -> Boundary<()> {
    let ordinary = already_holding(boundaries, matched, turn)?;
    if !dry_run && !ordinary {
        let addressee = addressee_of(&matched.session, turn.sequence);
        boundaries.seat.hand_to(&addressee)?;
    }
    deliver_to_the_purpose(dry_run, boundaries, (matched, turn), ordinary)
}

fn already_holding(
    boundaries: Boundaries,
    matched: &WakeMatch,
    turn: &Entry,
) -> Boundary<bool> {
    if from_the_meeting(turn) {
        return Ok(false);
    }
    room_open_for(boundaries, &matched.session)
}

fn deliver_to_the_purpose(
    dry_run: bool,
    boundaries: Boundaries,
    (matched, turn): (&WakeMatch, &Entry),
    ordinary: bool,
) -> Boundary<()> {
    let Some(setting) = setting_of(boundaries, turn)? else {
        return Ok(());
    };
    let dispatch = Dispatch {
        dry_run,
        matched,
        setting,
        sequence: Some(turn.sequence),
        ordinary,
    };
    deliver(boundaries.effects, &dispatch).map(|_| ())
}

fn setting_of(boundaries: Boundaries, turn: &Entry) -> Boundary<Option<Setting>> {
    let purpose = boundaries.seat.listening_purpose()?;
    Ok(Setting::of(purpose).filter(|_| !from_the_meeting(turn)))
}

fn from_the_meeting(turn: &Entry) -> bool {
    turn.source.as_deref() == Some(MEETING_SOURCE)
}

pub(super) fn conversation_entry(turn: &Entry, signals: Signals) -> ConversationEntry {
    let moment = |name| turn.details.get(name).and_then(Value::as_f64);
    ConversationEntry {
        started_at: moment(SEGMENT_OPENED),
        ended_at: moment(SPEECH_ENDED),
        source: turn.source.clone(),
        speaker: turn.speaker.clone(),
        text: turn.text.clone(),
        sequence: Some(turn.sequence),
        signals,
    }
}
