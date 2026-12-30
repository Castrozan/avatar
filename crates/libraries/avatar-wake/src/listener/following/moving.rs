use crate::arbitration::pane_moves::{AgentPane, PaneMove};
use crate::listener::boundaries::Boundaries;
use crate::listener::machine::WakeListener;

fn follow(listener: &mut WakeListener, boundaries: Boundaries, moved: &PaneMove) {
    let line = match boundaries.seat.session_moved(&moved.from, &moved.to) {
        Ok(()) => {
            listener.session_trail.forget(&moved.from);
            for untold in &mut listener.untold {
                untold.follow(&moved.from, &moved.to);
            }
            format!("Followed a session from {} to {}", moved.from, moved.to)
        }
        Err(failure) => format!(
            "Could not follow a session to {}: {}",
            moved.to,
            failure.message()
        ),
    };
    boundaries.effects.report(&line);
}

pub(super) fn follow_moved_sessions(
    listener: &mut WakeListener,
    boundaries: Boundaries,
    panes: &[AgentPane],
) {
    if listener.dry_run {
        return;
    }
    for moved in listener.session_trail.moves(panes) {
        follow(listener, boundaries, &moved);
    }
    listener.session_trail.note(panes);
}
