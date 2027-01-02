use std::cell::RefCell;

use avatar_floor::quiet::ConversationTranscript;
use avatar_listening::barge_in::decision::VoiceActivity;

use super::boundaries::{Boundaries, Microphone};
use super::bridge::SessionCache;
use super::capture::Capture;
use super::following::{Lull, Untold};
use super::{following, hearing, steps};
use crate::addressing::AddressingState;
use crate::arbitration::holder_presence::HolderAbsence;
use crate::arbitration::pane_moves::SessionTrail;

#[derive(Debug)]
pub enum Phase {
    Choosing,
    Following { check_at: f64 },
    Capturing(Capture),
}

pub struct WakeListener {
    pub(super) dry_run: bool,
    pub(super) cache: RefCell<SessionCache>,
    pub(super) conversation: ConversationTranscript,
    pub(super) addressing: AddressingState,
    pub(super) holder_absence: HolderAbsence,
    pub(super) session_trail: SessionTrail,
    pub(super) transcriber_is_silent: bool,
    pub(super) voice_activity: Box<dyn VoiceActivity>,
    pub(super) phase: Phase,
    pub(super) untold: Vec<Untold>,
    pub(super) lull: Lull,
}

impl WakeListener {
    #[must_use]
    pub fn new(
        dry_run: bool,
        addressing: AddressingState,
        voice_activity: Box<dyn VoiceActivity>,
    ) -> Self {
        Self {
            dry_run,
            cache: RefCell::new(SessionCache::default()),
            conversation: ConversationTranscript::default(),
            addressing,
            holder_absence: HolderAbsence::default(),
            session_trail: SessionTrail::default(),
            transcriber_is_silent: false,
            voice_activity,
            phase: Phase::Choosing,
            untold: Vec::new(),
            lull: Lull::default(),
        }
    }

    #[must_use]
    pub const fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn advance(&mut self, boundaries: Boundaries, microphone: &mut dyn Microphone) {
        steps::advance(self, boundaries, microphone);
    }

    pub fn hear(&mut self, boundaries: Boundaries, segment: &[u8]) {
        hearing::hear(self, boundaries, segment);
    }

    pub fn read_conversation(&mut self, boundaries: Boundaries) {
        following::read_conversation(self, boundaries);
    }
}
