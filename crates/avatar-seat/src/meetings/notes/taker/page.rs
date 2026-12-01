use super::super::attribution::Sighting;
use super::super::digest::Capture;
use super::super::observation::{Caption, PageObservation};
use super::super::ports::Ports;
use super::Taker;
use serde_json::json;

pub(super) fn call_ended_on_the_page(taker: &mut Taker, ports: &mut Ports, now: f64) -> bool {
    let observation = ports.page.observe();
    let in_call = observation.as_ref().is_some_and(|seen| seen.in_call);
    if let Some(seen) = observation {
        read_page(taker, ports, &seen, now);
    }
    taker.call.poll(in_call)
}

fn read_page(taker: &mut Taker, ports: &mut Ports, seen: &PageObservation, now: f64) {
    announce_page_state(taker, ports, seen);
    record_speech_and_mute(taker, seen, now);
    let thumbnail = seen.screen.as_deref();
    if taker.screen.see(thumbnail)
        && let Some(capture) = capture(ports, seen, now)
    {
        taker.screen.saved(thumbnail.unwrap_or_default());
        taker.pending.captures.push(capture);
    }
}

fn record_speech_and_mute(taker: &mut Taker, seen: &PageObservation, now: f64) {
    let captions = seen.captions.iter();
    let sightings = captions.map(|caption| sighting_of(caption, now));
    sightings.for_each(|sighting| taker.attribution.record(sighting));
    let mute = seen.muted.iter();
    mute.for_each(|muted| taker.audience.record(now, *muted));
}

fn announce_page_state(taker: &mut Taker, ports: &mut Ports, seen: &PageObservation) {
    announce_once(ports, &mut taker.attached, true, "page_attached");
    let without_captions = seen.in_call && !seen.captions_visible;
    let announced = &mut taker.captions_off;
    announce_once(ports, announced, without_captions, "captions_off");
}

fn announce_once(ports: &mut Ports, announced: &mut bool, condition: bool, name: &str) {
    if condition && !*announced {
        *announced = true;
        ports.notebook.announce(&json!({ "notes": name }));
    }
}

fn sighting_of(caption: &Caption, time: f64) -> Sighting {
    Sighting {
        time,
        speaker: caption.speaker.clone(),
        text: caption.text.clone(),
    }
}

fn capture(ports: &mut Ports, seen: &PageObservation, time: f64) -> Option<Capture> {
    let image = ports.page.capture_screen()?;
    let file = ports.notebook.save_capture(time, &image).ok()?;
    let presenter = seen.presenter.clone();
    Some(Capture {
        time,
        file,
        presenter,
    })
}
