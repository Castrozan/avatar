use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use super::hex_socket::is_dictating;
use super::spans::Spans;
use crate::clock::wall_seconds;

const POLL_SECONDS: f64 = 0.05;
const ABSENT_POLL_SECONDS: f64 = 2.0;

#[derive(Clone, Debug)]
pub struct HexDictation {
    socket: PathBuf,
    spans: Arc<Mutex<Spans>>,
    watching: Arc<AtomicBool>,
}

impl HexDictation {
    #[must_use]
    pub fn at(socket: impl Into<PathBuf>) -> Self {
        Self {
            socket: socket.into(),
            spans: Arc::default(),
            watching: Arc::default(),
        }
    }

    #[must_use]
    pub fn of_blood_hex() -> Self {
        let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
        Self::at(home.join(".blood-hex").join("ctl.sock"))
    }

    pub fn watch(&self) {
        if self.watching.swap(true, Ordering::SeqCst) {
            return;
        }
        let socket = self.socket.clone();
        let spans = Arc::clone(&self.spans);
        let _ = thread::Builder::new()
            .name("hex-dictation".to_owned())
            .spawn(move || follow(&socket, &spans));
    }

    #[must_use]
    pub fn overlapped(&self, from: f64, to: f64) -> bool {
        locked(&self.spans).overlaps(from, to)
    }
}

fn follow(socket: &PathBuf, spans: &Mutex<Spans>) {
    loop {
        let asked_at = wall_seconds();
        let answer = is_dictating(socket);
        let answered_at = wall_seconds();
        let dictating = *answer.as_ref().unwrap_or(&false);
        locked(spans).observe(dictating, asked_at, answered_at);
        let pause = if answer.is_ok() {
            POLL_SECONDS
        } else {
            ABSENT_POLL_SECONDS
        };
        thread::sleep(Duration::from_secs_f64(pause));
    }
}

fn locked(spans: &Mutex<Spans>) -> MutexGuard<'_, Spans> {
    spans.lock().unwrap_or_else(PoisonError::into_inner)
}
