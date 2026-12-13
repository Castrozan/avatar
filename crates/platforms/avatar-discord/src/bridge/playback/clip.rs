use std::path::PathBuf;
use std::sync::Arc;

use async_trait::async_trait;
use songbird::input::File;
use songbird::tracks::TrackHandle;
use songbird::{Call, Event, EventContext, EventHandler, TrackEvent};
use tokio::sync::Mutex;
use tokio::sync::mpsc::{Receiver, Sender, channel};

use crate::bridge::room::Bridge;
use crate::control::{Outcome, Refusal};
use crate::mixing::Sounding;

struct Report {
    outcome: Outcome,
    reports: Sender<Outcome>,
}

#[async_trait]
impl EventHandler for Report {
    async fn act(&self, _context: &EventContext<'_>) -> Option<Event> {
        let _ = self.reports.try_send(self.outcome);
        None
    }
}

fn watched(track: &TrackHandle) -> Receiver<Outcome> {
    let (reports, finished) = channel(2);
    let unplayable = Outcome::refused(Refusal::ClipUnplayable);
    for (event, outcome) in [
        (TrackEvent::End, Outcome::DONE),
        (TrackEvent::Error, unplayable),
    ] {
        let reports = reports.clone();
        drop(track.add_event(Event::Track(event), Report { outcome, reports }));
    }
    finished
}

pub(in crate::bridge) async fn play(
    bridge: &Bridge,
    clip: PathBuf,
    abandoned: impl Future<Output = ()>,
) -> Outcome {
    match bridge.call() {
        Some(call) => played(bridge, &call, clip, abandoned).await,
        None => Outcome::refused(Refusal::NotInACall),
    }
}

async fn played(
    bridge: &Bridge,
    call: &Mutex<Call>,
    clip: PathBuf,
    abandoned: impl Future<Output = ()>,
) -> Outcome {
    let _sounding = Sounding::begun(Arc::clone(&bridge.sounding));
    let track = call.lock().await.play_input(File::new(clip).into());
    ended(bridge, watched(&track), abandoned, &track).await
}

async fn ended(
    bridge: &Bridge,
    mut finished: Receiver<Outcome>,
    abandoned: impl Future<Output = ()>,
    track: &TrackHandle,
) -> Outcome {
    tokio::select! {
        outcome = finished.recv() => outcome.unwrap_or(Outcome::DONE),
        outcome = cut_short(bridge, abandoned) => stopped(track, outcome),
    }
}

async fn cut_short(bridge: &Bridge, abandoned: impl Future<Output = ()>) -> Outcome {
    tokio::select! {
        () = abandoned => Outcome::DONE,
        () = bridge.left() => Outcome::refused(Refusal::NotInACall),
    }
}

fn stopped(track: &TrackHandle, outcome: Outcome) -> Outcome {
    drop(track.stop());
    outcome
}
