use super::StartEdges;
use super::bring_up::{BringUp, bring_up};
use super::channels::run_audio;
use super::virtual_only::start_virtual_only;
use crate::local::SeatFailure;

const ROOM_READY: &str = "Avatar ready with her voice and the default microphone open. Check levels with avatar audio status. Switch video with avatar command mode";

fn finish_room(edges: &StartEdges<'_>) -> Result<(), SeatFailure> {
    run_audio(edges, &["open"])?;
    edges.output.line(ROOM_READY);
    Ok(())
}

pub fn start(edges: &StartEdges<'_>, virtual_only: bool) -> Result<(), SeatFailure> {
    if virtual_only {
        return start_virtual_only(edges);
    }
    bring_up(edges, &BringUp::meeting())?;
    finish_room(edges)
}
