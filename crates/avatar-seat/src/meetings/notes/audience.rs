#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listener {
    NoteTaker,
    Call,
}

impl Listener {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::NoteTaker => "note_taker",
            Self::Call => "call",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Audience {
    samples: Vec<(f64, bool)>,
}

impl Audience {
    pub fn record(&mut self, time: f64, muted: bool) {
        self.samples.push((time, muted));
    }

    #[must_use]
    pub fn listener_at(&self, speech_time: f64) -> Option<Listener> {
        let earlier = self.samples.iter().filter(|(time, _)| *time <= speech_time);
        let (_, muted) = earlier.max_by(|left, right| left.0.total_cmp(&right.0))?;
        Some(listener_of(*muted))
    }
}

const fn listener_of(muted: bool) -> Listener {
    if muted {
        Listener::NoteTaker
    } else {
        Listener::Call
    }
}
