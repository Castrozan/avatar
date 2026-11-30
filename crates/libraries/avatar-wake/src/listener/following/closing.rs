use avatar_floor::quiet::{ListenerPurpose, QuietBoundaries, Seat};

use super::super::boundaries::Boundaries;
use super::super::records::report_closing;
use crate::arbitration::holder_presence::{HolderAbsence, holder_presence};

pub(super) struct QuietView<'a> {
    pub(super) boundaries: Boundaries<'a>,
    pub(super) holder_gone_seconds: Option<f64>,
}

pub(super) fn holder_gone_seconds(
    absence: &mut HolderAbsence,
    boundaries: Boundaries,
) -> Option<f64> {
    let holder = boundaries.seat.addressee().ok().flatten();
    let presence = holder_presence(holder.as_ref(), || boundaries.effects.agent_panes());
    absence.observe(presence, boundaries.effects.monotonic())
}

impl QuietBoundaries for QuietView<'_> {
    fn quiet_seconds(&self) -> f64 {
        self.boundaries.seat.quiet_seconds()
    }

    fn listening_purpose(&self) -> ListenerPurpose {
        let purpose = self.boundaries.seat.listening_purpose();
        purpose.ok().flatten().unwrap_or(ListenerPurpose::Live)
    }

    fn open_seat(&self) -> Seat {
        self.boundaries.effects.open_seat().unwrap_or(Seat::Room)
    }

    fn discord_call_ended(&self) -> bool {
        self.boundaries.effects.discord_call_ended()
    }

    fn holder_gone_seconds(&self) -> Option<f64> {
        self.holder_gone_seconds
    }

    fn report(&self, message: &str) {
        report_closing(self.boundaries.effects, message);
    }

    fn close_conversation(&self) {
        self.boundaries.effects.close_conversation();
    }
}
