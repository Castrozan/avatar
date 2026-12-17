use super::super::attribution::Sighting;
use super::super::observation::{Caption, PageObservation};
use super::super::ports::{Announcer, Ports};
use super::Recorder;
use super::utterances::reported;
use avatar_transcript::archive::ports::Capture;
use serde_json::json;

pub(super) fn connect_page(recorder: &Recorder, ports: &mut Ports) {
    ports.page.connect(&mut *ports.pace);
    record_application(recorder.meeting, ports);
    let reason = ports.page.unavailable_reason();
    let unavailable = reason.map(|reason| json!({"meeting": "page_unavailable", "reason": reason}));
    if let Some(event) = unavailable {
        ports.announcer.announce(&event);
    }
}

fn record_application(meeting: i64, ports: &mut Ports) {
    let application = ports.page.application();
    let written = application.map(|name| ports.archive.record_application(meeting, name));
    written.and_then(|result| reported(ports.announcer, result));
}

pub(super) fn watch_page(recorder: &mut Recorder, ports: &mut Ports, now: f64) -> bool {
    let observation = ports.page.observe();
    let in_call = observation.as_ref().is_some_and(|seen| seen.in_call);
    if let Some(seen) = observation {
        read_page(recorder, ports, &seen, now);
    }
    recorder.call.poll(in_call)
}

fn read_page(recorder: &mut Recorder, ports: &mut Ports, seen: &PageObservation, now: f64) {
    announce_page_state(recorder, ports.announcer, seen);
    record_speech_and_mute(recorder, seen, now);
    let thumbnail = seen.screen.as_deref();
    if recorder.screen.see(thumbnail) && capture(recorder.meeting, ports, seen, now).is_some() {
        recorder.screen.saved(thumbnail.unwrap_or_default());
    }
}

fn record_speech_and_mute(recorder: &mut Recorder, seen: &PageObservation, now: f64) {
    let captions = seen.captions.iter();
    let sightings = captions.map(|caption| sighting_of(caption, now));
    sightings.for_each(|sighting| recorder.matcher.record(sighting));
    let mute = seen.muted.iter();
    mute.for_each(|muted| recorder.audience.record(now, *muted));
}

fn announce_page_state(
    recorder: &mut Recorder,
    announcer: &mut dyn Announcer,
    seen: &PageObservation,
) {
    announce_once(announcer, &mut recorder.attached, true, "page_attached");
    let without_captions = seen.in_call && !seen.captions_visible;
    let off = &mut recorder.captions_off;
    announce_once(announcer, off, without_captions, "captions_off");
}

fn announce_once(announcer: &mut dyn Announcer, once: &mut bool, condition: bool, name: &str) {
    if condition && !*once {
        *once = true;
        announcer.announce(&json!({ "meeting": name }));
    }
}

fn sighting_of(caption: &Caption, time: f64) -> Sighting {
    Sighting {
        time,
        speaker: caption.speaker.clone(),
        text: caption.text.clone(),
    }
}

fn capture(meeting: i64, ports: &mut Ports, seen: &PageObservation, time: f64) -> Option<()> {
    let image = ports.page.capture_screen()?;
    let file = ports.shelf.save_capture(meeting, time, &image).ok()?;
    let presenter = seen.presenter.clone();
    let capture = Capture {
        meeting_id: meeting,
        taken_at: time,
        file,
        presenter,
    };
    reported(ports.announcer, ports.archive.record_capture(&capture))
}
