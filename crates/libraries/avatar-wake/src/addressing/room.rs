use std::collections::VecDeque;

use avatar_routing::addressing::request::Turn;

use super::speaking::HeldKeys;

const CONTEXT_SECONDS: f64 = 120.0;
const CONTEXT_LINES: usize = 8;
const UNBROKEN_PAUSE_SECONDS: f64 = 4.0;
const LONG_SPEECH_SECONDS: f64 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub struct HeardLine {
    pub text: String,
    pub started_at: f64,
    pub ended_at: f64,
    pub held_keys: HeldKeys,
}

impl HeardLine {
    #[must_use]
    pub fn spoke_for(&self) -> f64 {
        (self.ended_at - self.started_at).max(0.0)
    }
}

#[derive(Clone, Debug)]
struct SpokenLine {
    text: String,
    started_at: f64,
    ended_at: f64,
}

#[derive(Clone, Debug, Default)]
pub struct RoomSpeech {
    lines: VecDeque<SpokenLine>,
}

impl RoomSpeech {
    pub(super) fn remember(&mut self, line: &HeardLine) {
        self.lines.push_back(SpokenLine {
            text: line.text.clone(),
            started_at: line.started_at,
            ended_at: line.ended_at,
        });
        while self.lines.len() > CONTEXT_LINES
            || self
                .lines
                .front()
                .is_some_and(|oldest| line.ended_at - oldest.ended_at > CONTEXT_SECONDS)
        {
            self.lines.pop_front();
        }
    }

    pub(super) fn turns(&self, line: &HeardLine) -> Vec<Turn> {
        self.recent(line)
            .map(|spoken| Turn {
                speaker: None,
                text: spoken.text.clone(),
            })
            .collect()
    }

    pub(super) fn observations(&self, line: &HeardLine) -> Vec<String> {
        std::iter::once(self.pause_before(line))
            .chain(self.unbroken_speech(line))
            .collect()
    }

    fn recent<'a>(&'a self, line: &'a HeardLine) -> impl Iterator<Item = &'a SpokenLine> {
        self.lines.iter().filter(|spoken| {
            spoken.ended_at <= line.ended_at && line.started_at - spoken.ended_at <= CONTEXT_SECONDS
        })
    }

    fn pause_before(&self, line: &HeardLine) -> String {
        match self.recent(line).last() {
            None => format!("Nothing was heard in the {CONTEXT_SECONDS:.0} s before this line."),
            Some(previous) => format!(
                "The person paused {:.0} s before this line.",
                (line.started_at - previous.ended_at).max(0.0)
            ),
        }
    }

    fn unbroken_speech(&self, line: &HeardLine) -> Option<String> {
        let began = self
            .lines
            .iter()
            .rev()
            .try_fold(line.started_at, |began, previous| {
                if began - previous.ended_at > UNBROKEN_PAUSE_SECONDS {
                    Err(began)
                } else {
                    Ok(began.min(previous.started_at))
                }
            })
            .unwrap_or_else(|began| began);
        let seconds = line.ended_at - began;
        (seconds >= LONG_SPEECH_SECONDS).then(|| {
            format!(
                "This line continues speech kept up for {seconds:.0} s with no pause over {UNBROKEN_PAUSE_SECONDS:.0} s."
            )
        })
    }
}
