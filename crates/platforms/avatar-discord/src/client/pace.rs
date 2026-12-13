use std::time::{Duration, Instant};

pub const LEAD: Duration = Duration::from_millis(200);

#[derive(Debug, Default, Clone, Copy)]
pub struct Pace {
    due: Option<Instant>,
}

impl Pace {
    pub fn admit(&mut self, now: Instant, length: Duration) -> Duration {
        let ahead = self.due.map(|due| due.saturating_duration_since(now));
        let lead = ahead.unwrap_or_default();
        self.due = Some(now + lead + length);
        lead.saturating_sub(LEAD)
    }
}
