use std::collections::VecDeque;

use avatar_routing::hearing::wake_phrase::WakeMatch;
use avatar_routing::names::vocabulary::Vocabulary;

use super::boundaries::{AddressingBoundaries, SessionSource};
use super::context::{HeardTurn, RecognizedLine};
use super::language::Language;
use super::conversation::{self, Heard};
use super::room::{HeardLine, RoomSpeech};
use super::utterance::ConversationEntry;
use super::wake;

pub struct VoiceAddressing<'a> {
    pub(super) boundaries: &'a dyn AddressingBoundaries,
    pub(super) sessions: &'a dyn SessionSource,
    pub(super) vocabulary: Option<Vocabulary>,
    pub(super) recent_turns: VecDeque<HeardTurn>,
    pub(super) room: RoomSpeech,
    pub(super) holder_words: String,
    pub(super) last_recognized: Option<RecognizedLine>,
    pub agent_language: Option<Language>,
    pub other_language_called_at: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct AddressingState {
    pub vocabulary: Option<Vocabulary>,
    pub recent_turns: VecDeque<HeardTurn>,
    pub room: RoomSpeech,
    pub holder_words: String,
    pub last_recognized: Option<RecognizedLine>,
    pub agent_language: Option<Language>,
    pub other_language_called_at: Option<f64>,
}

impl<'a> VoiceAddressing<'a> {
    #[must_use]
    pub fn new(
        boundaries: &'a dyn AddressingBoundaries,
        sessions: &'a dyn SessionSource,
        vocabulary: Option<Vocabulary>,
    ) -> Self {
        Self {
            boundaries,
            sessions,
            vocabulary,
            recent_turns: VecDeque::new(),
            room: RoomSpeech::default(),
            holder_words: String::new(),
            last_recognized: None,
            agent_language: None,
            other_language_called_at: None,
        }
    }

    #[must_use]
    pub fn resume(
        boundaries: &'a dyn AddressingBoundaries,
        sessions: &'a dyn SessionSource,
        state: AddressingState,
    ) -> Self {
        Self {
            boundaries,
            sessions,
            vocabulary: state.vocabulary,
            recent_turns: state.recent_turns,
            room: state.room,
            holder_words: state.holder_words,
            last_recognized: state.last_recognized,
            agent_language: state.agent_language,
            other_language_called_at: state.other_language_called_at,
        }
    }

    #[must_use]
    pub fn into_state(self) -> AddressingState {
        AddressingState {
            vocabulary: self.vocabulary,
            recent_turns: self.recent_turns,
            room: self.room,
            holder_words: self.holder_words,
            last_recognized: self.last_recognized,
            agent_language: self.agent_language,
            other_language_called_at: self.other_language_called_at,
        }
    }

    pub fn wake_match(&mut self, line: &HeardLine) -> Option<WakeMatch> {
        wake::wake_match(self, line)
    }

    pub fn conversation_match(&mut self, entry: &ConversationEntry) -> Heard {
        conversation::conversation_match(self, entry)
    }
}
