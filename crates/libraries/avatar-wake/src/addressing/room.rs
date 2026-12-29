use std::collections::VecDeque;

use avatar_routing::addressing::request::Turn;

use super::speaking::HeldKeys;

const CONTEXT_SECONDS: f64 = 120.0;
const CONTEXT_LINES: usize = 8;
const QUIET_SECONDS: f64 = 2.0;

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
        self.quiet_before(line).into_iter().collect()
    }

    fn recent<'a>(&'a self, line: &'a HeardLine) -> impl Iterator<Item = &'a SpokenLine> {
        self.lines.iter().filter(|spoken| {
            spoken.ended_at <= line.ended_at && line.started_at - spoken.ended_at <= CONTEXT_SECONDS
        })
    }

    fn quiet_before(&self, line: &HeardLine) -> Option<String> {
        let Some(previous) = self.recent(line).last() else {
            return Some(format!(
                "Nothing was heard in the {CONTEXT_SECONDS:.0} s before this line."
            ));
        };
        let quiet = line.started_at - previous.ended_at;
        (quiet >= QUIET_SECONDS)
            .then(|| format!("The person was quiet for at least {quiet:.0} s before this line."))
    }
}
