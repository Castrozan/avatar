use avatar_floor::addressee::Addressee;
use avatar_routing::addressing::decision::{ConfidenceFloors, Verdict};
use avatar_routing::hearing::wake_listener::CallPosition;
use avatar_routing::hearing::wake_phrase::{
    WakeMatch, addressed_session, called_session, opens_with_greeting, sessions_heard_anywhere,
};
use avatar_routing::names::session::Session;

use super::context::note_other_language_call;
use super::decide::{chosen, decided};
use super::room::HeardLine;
use super::utterance::{Utterance, answers_as_the_holder, by_called_name};
use super::voice::VoiceAddressing;

pub(super) fn wake_match(addressing: &mut VoiceAddressing, line: &HeardLine) -> Option<WakeMatch> {
    let found = called_at_the_wake(addressing, line);
    if found.is_some() {
        note_other_language_call(addressing, &line.text, line.ended_at);
    }
    addressing.room.remember(line);
    found
}

fn called_at_the_wake(addressing: &VoiceAddressing, line: &HeardLine) -> Option<WakeMatch> {
    let heard = line.text.as_str();
    let named = by_called_name(&live_sessions_named(addressing, heard));
    if named.is_empty() {
        return ignored(addressing, "Ignored wake: no unique live servant named");
    }
    let sessions: Vec<Session> = named.iter().map(|(_, session)| session.clone()).collect();
    let Some(call) = called_session(heard, &sessions, addressing.vocabulary.as_ref()) else {
        return ignored(addressing, "Ignored wake: a servant was named but not called");
    };
    let called: Vec<(String, Session)> = named
        .into_iter()
        .filter(|(_, session)| *session == call.session)
        .collect();
    let pushed = line.held_keys.pushed_to_talk(line.spoke_for());
    if call.position == CallPosition::Greeted && !pushed {
        return greeted_at_the_wake(addressing, heard);
    }
    let utterance = Utterance::wake(
        heard,
        addressing.room.turns(line),
        wake_observations(addressing, line, call.position),
        wake_floor(addressing.boundaries.confidence_floors(), call.position),
    );
    match decided(addressing, &utterance, &called) {
        None if pushed => ignored(
            addressing,
            "Ignored wake: spoken with a key held down and no decision came",
        ),
        None => greeted_at_the_wake(addressing, heard),
        Some(verdict) => chosen_at_the_wake(addressing, &verdict, &called, heard),
    }
}

fn wake_floor(floors: ConfidenceFloors, position: CallPosition) -> f64 {
    match position {
        CallPosition::LaterSentence => floors.greeted_call,
        _ => floors.wake,
    }
}

fn wake_observations(
    addressing: &VoiceAddressing,
    line: &HeardLine,
    position: CallPosition,
) -> Vec<String> {
    addressing
        .room
        .observations(line)
        .into_iter()
        .chain(std::iter::once(call_observation(position)))
        .chain(line.held_keys.push_to_talk_observation(line.spoke_for()))
        .collect()
}

fn call_observation(position: CallPosition) -> String {
    let observation = match position {
        CallPosition::Greeted => "The line opens with a greeting and the name.",
        CallPosition::Opening => "The name opens the line.",
        CallPosition::Closing => "The name ends the line, after a comma.",
        CallPosition::LaterSentence => "A later sentence opens with a greeting and the name.",
    };
    observation.to_owned()
}

fn chosen_at_the_wake(
    addressing: &VoiceAddressing,
    verdict: &Verdict,
    named: &[(String, Session)],
    heard: &str,
) -> Option<WakeMatch> {
    chosen(addressing, verdict, named, heard)
        .or_else(|| ignored(addressing, "Ignored wake: no live servant addressed"))
}

fn greeted_at_the_wake(addressing: &VoiceAddressing, heard: &str) -> Option<WakeMatch> {
    if !opens_with_greeting(heard) {
        return ignored(addressing, "Ignored wake: no opening greeting");
    }
    addressed(addressing, heard)
        .or_else(|| ignored(addressing, "Ignored wake: no unique live servant"))
}

pub(super) fn greeted_in_conversation(
    addressing: &VoiceAddressing,
    text: &str,
    holder_of: &dyn Fn() -> Option<Addressee>,
) -> Option<WakeMatch> {
    if !opens_with_greeting(text) {
        return None;
    }
    let found = addressed(addressing, text)?;
    if answers_as_the_holder(holder_of().as_ref(), &found.session) {
        return None;
    }
    Some(found)
}

pub(super) fn live_sessions_named(addressing: &VoiceAddressing, text: &str) -> Vec<Session> {
    if opens_with_greeting(text) || known_heard(addressing, text) {
        let refreshed = addressing.sessions.refreshed_sessions();
        return heard_anywhere(addressing, text, &refreshed);
    }
    Vec::new()
}

fn known_heard(addressing: &VoiceAddressing, text: &str) -> bool {
    let known = addressing.sessions.known_sessions();
    !heard_anywhere(addressing, text, &known).is_empty()
}

fn heard_anywhere(addressing: &VoiceAddressing, text: &str, sessions: &[Session]) -> Vec<Session> {
    sessions_heard_anywhere(text, sessions, addressing.vocabulary.as_ref())
}

fn addressed(addressing: &VoiceAddressing, text: &str) -> Option<WakeMatch> {
    let refreshed = addressing.sessions.refreshed_sessions();
    addressed_session(text, &refreshed, addressing.vocabulary.as_ref())
}

pub(super) fn ignored(addressing: &VoiceAddressing, text: &str) -> Option<WakeMatch> {
    addressing.boundaries.report_text(text);
    None
}
