use avatar_floor::quiet::Seat;

use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::run_checked;
use crate::talk::ports::{Desktop, Files, Readiness, Subprocess, Units};
use crate::talk::state::seat::current;
use crate::talk::state::{MEETING_TARGET, WINDOW_TARGET};

const COMMAND_TIMEOUT_SECONDS: f64 = 120.0;
const WINDOW_UNITS: [&str; 3] = ["avatar-control-server", "avatar-renderer", "avatar-browser"];

fn set_canvas_presence(process: &mut impl Subprocess, presence: &str) -> Result<(), TalkFailure> {
    let argv = ["avatar", "command", "presence", presence];
    run_checked(process, &argv, Some(COMMAND_TIMEOUT_SECONDS)).map(|_| ())
}

pub fn hide_everywhere(boundary: &mut (impl Subprocess + Desktop)) -> Result<(), TalkFailure> {
    set_canvas_presence(boundary, "hidden")?;
    boundary.hide_avatar_window()
}

pub fn reveal_window(
    boundary: &mut (impl Subprocess + Units + Files + Desktop),
) -> Result<(), TalkFailure> {
    boundary.wait_until_ready(&WINDOW_UNITS, &[Readiness::Renderer])?;
    if current(boundary)? == Seat::Room {
        boundary.present_avatar_window()?;
    }
    set_canvas_presence(boundary, "shown")
}

pub fn show_window(units: &mut impl Units) -> Result<(), TalkFailure> {
    units.bring_up(WINDOW_TARGET, &[Readiness::Renderer])
}

pub fn hide_window(boundary: &mut (impl Subprocess + Units + Desktop)) -> Result<(), TalkFailure> {
    boundary.stop(WINDOW_TARGET)?;
    if boundary.unit_active(MEETING_TARGET) {
        return hide_everywhere(boundary);
    }
    Ok(())
}
