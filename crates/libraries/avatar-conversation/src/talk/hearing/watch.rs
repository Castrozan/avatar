use crate::talk::ports::{Clock, Files, Units};
use crate::talk::state::phase::phase;
use crate::utterances::OpenAcrossRestarts;
use avatar_listening::conversation_state::ConversationPhase;

const RESTART_GRACE_SECONDS: f64 = 20.0;

#[derive(Debug, Clone, PartialEq)]
pub struct ListeningWatch {
    open: OpenAcrossRestarts,
}

impl ListeningWatch {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            open: OpenAcrossRestarts::new(RESTART_GRACE_SECONDS),
        }
    }

    pub fn still_open(&mut self, boundary: &mut (impl Units + Files + Clock)) -> bool {
        let open = phase(boundary) == ConversationPhase::Open;
        self.open.passes(open, boundary.monotonic())
    }
}

impl Default for ListeningWatch {
    fn default() -> Self {
        Self::new()
    }
}
