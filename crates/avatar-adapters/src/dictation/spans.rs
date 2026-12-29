use std::collections::VecDeque;

const RETAIN_SECONDS: f64 = 3600.0;

#[derive(Debug, Default)]
pub struct Spans {
    open_since: Option<f64>,
    closed: VecDeque<(f64, f64)>,
    last_observed: Option<f64>,
}

impl Spans {
    pub fn observe(&mut self, dictating: bool, asked_at: f64, answered_at: f64) {
        let previous = self.last_observed.replace(answered_at).unwrap_or(asked_at);
        match (dictating, self.open_since) {
            (true, None) => self.open_since = Some(previous),
            (false, Some(since)) => {
                self.open_since = None;
                self.closed.push_back((since, answered_at));
                self.forget_before(answered_at - RETAIN_SECONDS);
            }
            _ => {}
        }
    }

    #[must_use]
    pub fn overlaps(&self, from: f64, to: f64) -> bool {
        let still_open = self.open_since.is_some_and(|since| since <= to);
        still_open
            || self
                .closed
                .iter()
                .any(|&(since, until)| since <= to && until >= from)
    }

    fn forget_before(&mut self, limit: f64) {
        while self.closed.front().is_some_and(|&(_, until)| until < limit) {
            self.closed.pop_front();
        }
    }
}
