use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Sounding {
    voices: Arc<AtomicUsize>,
    heard: bool,
}

impl Sounding {
    #[must_use]
    pub const fn silent(voices: Arc<AtomicUsize>) -> Self {
        Self {
            voices,
            heard: false,
        }
    }

    #[must_use]
    pub fn begun(voices: Arc<AtomicUsize>) -> Self {
        let mut sounding = Self::silent(voices);
        sounding.mark(true);
        sounding
    }

    pub fn mark(&mut self, heard: bool) {
        match (self.heard, heard) {
            (false, true) => self.voices.fetch_add(1, Ordering::Relaxed),
            (true, false) => self.voices.fetch_sub(1, Ordering::Relaxed),
            _ => 0,
        };
        self.heard = heard;
    }
}

impl Drop for Sounding {
    fn drop(&mut self) {
        self.mark(false);
    }
}
