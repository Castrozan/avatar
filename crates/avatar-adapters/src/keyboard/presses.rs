use std::collections::VecDeque;

use avatar_wake::addressing::HeldKeys;

use super::names::key_name;

const RETAIN_SECONDS: f64 = 600.0;
const RETAIN_PRESSES: usize = 4096;
const PRESSED_BEFORE_SPEECH_SECONDS: f64 = 300.0;
const CHORD_SHARE: f64 = 0.5;
const OPENS_MICROPHONE_AFTER_SECONDS: f64 = 0.2;
const OPENS_MICROPHONE_WITHIN_SECONDS: f64 = 4.0;

#[derive(Clone, Copy, Debug)]
struct Press {
    key: u16,
    down_at: f64,
    up_at: Option<f64>,
    opened_microphone: bool,
}

impl Press {
    fn may_open_it(&self, now: f64) -> bool {
        let held_for = now - self.down_at;
        self.up_at.is_none()
            && !self.opened_microphone
            && (OPENS_MICROPHONE_AFTER_SECONDS..OPENS_MICROPHONE_WITHIN_SECONDS).contains(&held_for)
    }

    fn held_within(&self, from: f64, to: f64, now: f64) -> f64 {
        (self.up_at.unwrap_or(now).min(to) - self.down_at.max(from)).max(0.0)
    }
}

#[derive(Debug, Default)]
pub(super) struct Presses {
    presses: VecDeque<Press>,
    observed: bool,
}

impl Presses {
    pub(super) fn observe(&mut self, held: &[u16], at: f64) {
        let down_at = if self.observed { at } else { f64::NEG_INFINITY };
        self.observed = true;
        for press in self
            .presses
            .iter_mut()
            .filter(|press| press.up_at.is_none())
        {
            if !held.contains(&press.key) {
                press.up_at = Some(at);
            }
        }
        for &key in held {
            if !self.is_down(key) {
                self.presses.push_back(Press {
                    key,
                    down_at,
                    up_at: None,
                    opened_microphone: false,
                });
            }
        }
        self.forget_before(at - RETAIN_SECONDS);
    }

    pub(super) fn held_between(&self, from: f64, to: f64, now: f64) -> HeldKeys {
        let pushed: Vec<(u16, f64)> = self
            .presses
            .iter()
            .filter(|press| press.opened_microphone)
            .filter(|press| {
                press.down_at >= from - PRESSED_BEFORE_SPEECH_SECONDS && press.down_at <= to
            })
            .map(|press| (press.key, press.held_within(from, to, now)))
            .filter(|&(_, seconds)| seconds > 0.0)
            .collect();
        let seconds = pushed
            .iter()
            .map(|&(_, seconds)| seconds)
            .fold(0.0, f64::max);
        let mut keys: Vec<String> = Vec::new();
        for (key, _) in pushed
            .iter()
            .filter(|&&(_, held)| held >= CHORD_SHARE * seconds)
        {
            let name = key_name(*key);
            if !keys.contains(&name) {
                keys.push(name);
            }
        }
        HeldKeys { keys, seconds }
    }

    pub(super) fn may_open_the_microphone(&self, now: f64) -> bool {
        self.presses.iter().any(|press| press.may_open_it(now))
    }

    pub(super) fn opened_the_microphone(&mut self, now: f64) {
        for press in &mut self.presses {
            press.opened_microphone |= press.may_open_it(now);
        }
    }

    fn is_down(&self, key: u16) -> bool {
        self.presses
            .iter()
            .any(|press| press.key == key && press.up_at.is_none())
    }

    fn forget_before(&mut self, limit: f64) {
        self.presses
            .retain(|press| press.up_at.is_none_or(|up_at| up_at >= limit));
        while self.presses.len() > RETAIN_PRESSES {
            self.presses.pop_front();
        }
    }
}
