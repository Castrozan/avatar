use avatar_floor::quiet::{AVATAR_SPEAKER, Entry, ListenerPurpose};

use crate::listener::boundaries::Boundaries;

const FIRST_LULL_SECONDS: f64 = 90.0;
const SPREAD_SECONDS: f64 = 90.0;
const UNANSWERED_LIMIT: u32 = 2;
const INVITATION: &str = "[lull] The room has been quiet for a while and you may speak first. If your work, \
                          or something said earlier, gives you one thing truly worth hearing, say it in a \
                          sentence with avatar say. Otherwise do nothing and write nothing.";

#[derive(Debug, Default)]
pub(in crate::listener) struct Lull {
    quiet_since: Option<f64>,
    invited: u32,
}

fn in_a_conversation(boundaries: Boundaries) -> bool {
    matches!(
        boundaries.seat.listening_purpose(),
        Ok(Some(ListenerPurpose::Conversation))
    )
}

impl Lull {
    pub(super) fn begin(&mut self, now: f64) {
        self.quiet_since = Some(now);
        self.invited = 0;
    }

    pub(super) fn heard(&mut self, entry: &Entry, now: f64) {
        self.quiet_since = Some(now);
        if entry.speaker.as_deref() != Some(AVATAR_SPEAKER) {
            self.invited = 0;
        }
    }

    fn wait(&self, chance: f64) -> f64 {
        (FIRST_LULL_SECONDS + SPREAD_SECONDS * chance) * f64::from(1 + self.invited)
    }

    fn is_due(&self, now: f64, chance: f64) -> bool {
        let quiet = self.quiet_since.map_or(0.0, |since| now - since);
        self.invited < UNANSWERED_LIMIT && quiet >= self.wait(chance)
    }

    pub(super) fn invite(&mut self, boundaries: Boundaries) {
        let now = boundaries.effects.monotonic();
        let since = self.quiet_since.unwrap_or_default();
        let may_speak = in_a_conversation(boundaries) && boundaries.effects.speaks_first();
        if !may_speak || !self.is_due(now, since.fract().abs()) {
            return;
        }
        let Some(holder) = boundaries.seat.addressee().ok().flatten() else {
            return;
        };
        self.invited += 1;
        self.quiet_since = Some(now);
        let told = boundaries
            .effects
            .notify_at_idle(&holder.pane, INVITATION, holder.host.as_deref());
        let line = match told {
            Ok(()) => format!("Invited {} to speak first", holder.pane),
            Err(failure) => format!("Could not invite {}: {}", holder.pane, failure.message()),
        };
        boundaries.effects.report(&line);
    }
}
