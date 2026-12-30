use avatar_floor::quiet::ListenerPurpose;
use avatar_routing::names::session::Session;

use super::boundaries::{Boundaries, WakeEffects};
use super::bridge::with_addressing;
use super::failure::Boundary;
use super::machine::WakeListener;
use super::records::audio_seconds;
use keeping::recorded_nonempty;
use prompts::{Dispatch, deliver};
use setting::Setting;
use speaking::holds_speech;
use transcribing::transcribed;

mod keeping;
pub(super) mod opening;
pub(super) mod prompts;
pub(super) mod setting;
mod speaking;
mod texts;
mod transcribing;
use crate::addressing;
use crate::addressing::HeardLine;
use crate::arbitration::room_holding::{HeardSegment, holds_the_room};
use avatar_floor::addressee::Addressee;
use avatar_routing::hearing::wake_phrase::WakeMatch;

pub(super) fn addressee_of(session: &Session, heard_through: i64) -> Addressee {
    Addressee {
        pane: session.pane.clone(),
        servant: session.servant.clone(),
        heard_through,
        host: session.host.clone(),
    }
}

fn byte_count(segment: &[u8]) -> u32 {
    u32::try_from(segment.len()).unwrap_or(u32::MAX)
}

pub(super) fn hear(listener: &mut WakeListener, boundaries: Boundaries, segment: &[u8]) {
    if let Err(failure) = answer(listener, boundaries, segment) {
        let line = format!("Dropped an utterance: {}", failure.message());
        boundaries.effects.report(&line);
    }
}

fn received(effects: &dyn WakeEffects, segment: &[u8]) -> (HeardSegment, f64) {
    let received_at = effects.wall_seconds();
    let audio = HeardSegment {
        audio_byte_count: byte_count(segment),
        heard_at: effects.now(),
    };
    (audio, received_at)
}

fn heard_line(
    effects: &dyn WakeEffects,
    heard: &str,
    audio: &HeardSegment,
    received_at: f64,
) -> HeardLine {
    let started_at = received_at - audio_seconds(audio.audio_byte_count);
    HeardLine {
        text: heard.to_owned(),
        started_at,
        ended_at: received_at,
        held_keys: effects.held_keys(started_at, received_at),
    }
}

fn answer(listener: &mut WakeListener, boundaries: Boundaries, segment: &[u8]) -> Boundary<()> {
    let (audio, received_at) = received(boundaries.effects, segment);
    boundaries
        .effects
        .prepare_to_decide(addressing::Phase::Wake);
    let heard = if holds_speech(&mut *listener.voice_activity, segment) {
        transcribed(
            &mut listener.transcriber_is_silent,
            boundaries.effects,
            segment,
        )?
    } else {
        String::new()
    };
    let dry_run = listener.dry_run;
    if !recorded_nonempty(dry_run, boundaries.effects, (&heard, &audio, received_at)) {
        return Ok(());
    }
    let line = heard_line(boundaries.effects, &heard, &audio, received_at);
    wake(listener, boundaries, (&line, &audio))
}

fn wake(
    listener: &mut WakeListener,
    boundaries: Boundaries,
    (heard, audio): (&HeardLine, &HeardSegment),
) -> Boundary<()> {
    match held_match(listener, boundaries, (heard, audio)) {
        Some(matched) => open_for(listener.dry_run, boundaries, &matched),
        None => Ok(()),
    }
}

fn open_for(dry_run: bool, boundaries: Boundaries, matched: &WakeMatch) -> Boundary<()> {
    let ordinary = room_open_for(boundaries, &matched.session)?;
    let dispatch = Dispatch {
        dry_run,
        matched,
        setting: Setting::Opening,
        sequence: None,
        ordinary,
    };
    if dry_run {
        return deliver(boundaries.effects, &dispatch).map(drop);
    }
    boundaries.effects.begin_opening()?;
    let opened = deliver_and_open(boundaries, &dispatch);
    boundaries.effects.end_opening();
    opened
}

fn deliver_and_open(boundaries: Boundaries, dispatch: &Dispatch) -> Boundary<()> {
    if !deliver(boundaries.effects, dispatch)? || dispatch.ordinary {
        return Ok(());
    }
    open_and_hand(boundaries, dispatch.matched)
}

pub(super) fn room_open_for(boundaries: Boundaries, session: &Session) -> Boundary<bool> {
    let conversation = boundaries.seat.listening_purpose()? == Some(ListenerPurpose::Conversation);
    let held = boundaries.seat.addressee()?;
    Ok(conversation
        && held.is_some_and(|held| held.pane == session.pane && held.host == session.host))
}

fn open_and_hand(boundaries: Boundaries, matched: &WakeMatch) -> Boundary<()> {
    let woken = addressee_of(&matched.session, 0);
    boundaries.seat.open_conversation(&woken)?;
    boundaries.seat.hand_to(&woken)
}

fn held_match(
    listener: &mut WakeListener,
    boundaries: Boundaries,
    (heard, audio): (&HeardLine, &HeardSegment),
) -> Option<WakeMatch> {
    let dry_run = listener.dry_run;
    with_addressing(listener, boundaries, |addressing, view| {
        let matched = addressing.wake_match(heard)?;
        holds_the_room(view, dry_run, &matched.session, audio).then_some(matched)
    })
}
