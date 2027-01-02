use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use avatar_wake::addressing::HeldKeys;

use super::microphone::Microphone;
use super::presses::Presses;
use super::state::{READABLE, held_now};
use crate::clock::wall_seconds;

const SAMPLE_SECONDS: f64 = 0.04;

#[derive(Clone, Debug, Default)]
pub struct HeldKeysWatch {
    presses: Arc<Mutex<Presses>>,
    watching: Arc<AtomicBool>,
}

impl HeldKeysWatch {
    pub fn watch(&self) -> io::Result<()> {
        if !READABLE || self.watching.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let presses = Arc::clone(&self.presses);
        thread::Builder::new()
            .name("held-keys".to_owned())
            .spawn(move || sample(&presses))
            .map(drop)
    }

    #[must_use]
    pub fn held_between(&self, from: f64, to: f64) -> HeldKeys {
        locked(&self.presses).held_between(from, to, wall_seconds())
    }
}

fn sample(presses: &Mutex<Presses>) {
    let mut microphone = Microphone::default();
    loop {
        let held = held_now();
        let now = wall_seconds();
        let mut watched = locked(presses);
        watched.observe(&held, now);
        let may_open = watched.may_open_the_microphone(now);
        drop(watched);
        if may_open && microphone.opened_by_a_key(now) {
            locked(presses).opened_the_microphone(now);
        } else if held.is_empty() {
            microphone.released(now);
        }
        thread::sleep(Duration::from_secs_f64(SAMPLE_SECONDS));
    }
}

fn locked(presses: &Mutex<Presses>) -> MutexGuard<'_, Presses> {
    presses.lock().unwrap_or_else(PoisonError::into_inner)
}
