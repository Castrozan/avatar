use std::collections::BTreeSet;

use super::hex::is_dictating;
use super::recording::recorders;

const IDLE_LOOK_SECONDS: f64 = 1.0;
const PRESSED_LOOK_SECONDS: f64 = 0.25;

#[derive(Debug, Default)]
pub(super) struct Microphone {
    without_a_key: BTreeSet<u32>,
    with_a_key: BTreeSet<u32>,
    looked_at: f64,
}

impl Microphone {
    pub(super) fn released(&mut self, now: f64) {
        if now - self.looked_at < IDLE_LOOK_SECONDS {
            return;
        }
        self.looked_at = now;
        self.without_a_key = recorders().unwrap_or_default();
        self.with_a_key
            .retain(|each| !self.without_a_key.contains(each));
    }

    pub(super) fn opened_by_a_key(&mut self, now: f64) -> bool {
        if now - self.looked_at < PRESSED_LOOK_SECONDS {
            return false;
        }
        self.looked_at = now;
        if is_dictating() {
            return true;
        }
        let Some(recording) = recorders() else {
            return true;
        };
        self.with_a_key
            .extend(recording.difference(&self.without_a_key));
        !self.with_a_key.is_disjoint(&recording)
    }
}
