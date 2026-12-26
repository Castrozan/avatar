use super::super::attribution::{HUMAN_SOURCE, SECONDS_AFTER_SPEECH};
use super::super::ports::{Announcer, Ports};
use super::Recorder;
use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::ports::Attribution;
use avatar_transcript::archive::utterance::{HeardUtterance, KeptUtterance};
use serde_json::json;

pub(super) fn reported<Value>(
    announcer: &mut dyn Announcer,
    result: ArchiveResult<Value>,
) -> Option<Value> {
    result
        .inspect_err(|failure| {
            announcer
                .announce(&json!({"meeting": "archive_failed", "reason": failure.to_string()}));
        })
        .ok()
}

pub(super) fn hear(recorder: &mut Recorder, ports: &mut Ports, now: f64) {
    read(recorder, ports, now);
    attribute_pending(recorder, ports, now);
    move_heard_until(recorder, ports, now);
}

pub(super) fn read(recorder: &mut Recorder, ports: &mut Ports, now: f64) {
    let after = (recorder.cursor, recorder.started_at);
    let found = ports.archive.utterances_after(after.0, after.1, now);
    let heard = reported(ports.announcer, found).unwrap_or_default();
    let ends = heard.iter().map(|kept| kept.heard.ended_at);
    recorder.heard_until = ends.fold(recorder.heard_until, f64::max);
    let ids = heard.iter().map(|kept| kept.id);
    recorder.cursor = ids.fold(recorder.cursor, i64::max);
    recorder.seen += heard.len();
    recorder.pending.extend(heard);
}

pub(super) fn attribute_pending(recorder: &mut Recorder, ports: &mut Ports, now: f64) {
    let pending = std::mem::take(&mut recorder.pending);
    let has_closed = |kept: &KeptUtterance| kept.heard.ended_at + SECONDS_AFTER_SPEECH <= now;
    let (closed, waiting): (Vec<_>, Vec<_>) = pending.into_iter().partition(has_closed);
    recorder.pending = waiting;
    for kept in &closed {
        attribute(recorder, ports, kept);
    }
}

pub(super) fn move_heard_until(recorder: &mut Recorder, ports: &mut Ports, now: f64) {
    recorder.heard_until = recorder.heard_until.max(now);
    let moved = ports
        .archive
        .move_heard_until(recorder.meeting, recorder.heard_until);
    reported(ports.announcer, moved);
}

fn attribute(recorder: &Recorder, ports: &mut Ports, kept: &KeptUtterance) {
    let attribution = attribution_of(recorder, kept);
    let written = attribution.map(|attribution| ports.archive.attribute(&attribution));
    written.and_then(|result| reported(ports.announcer, result));
}

fn attribution_of(recorder: &Recorder, kept: &KeptUtterance) -> Option<Attribution> {
    let speaker = speaker_of(recorder, &kept.heard);
    let audience = audience_of(recorder, &kept.heard);
    (speaker.is_some() || audience.is_some()).then_some(Attribution {
        utterance_id: kept.id,
        speaker,
        audience,
    })
}

pub(super) fn speaker_of(recorder: &Recorder, heard: &HeardUtterance) -> Option<String> {
    let other = heard.source != HUMAN_SOURCE;
    other
        .then(|| recorder.matcher.speaker_of(&heard.text, heard.ended_at))
        .flatten()
}

pub(super) fn audience_of(recorder: &Recorder, heard: &HeardUtterance) -> Option<String> {
    let human = heard.source == HUMAN_SOURCE;
    let listener = human.then(|| recorder.audience.listener_at(heard.ended_at));
    listener
        .flatten()
        .map(|listener| listener.name().to_owned())
}
