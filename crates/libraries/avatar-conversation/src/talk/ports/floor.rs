use avatar_floor::addressee::Addressee;

use crate::talk::TalkFailure;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgentPane {
    pub host: Option<String>,
    pub pane: Option<String>,
}

pub trait Floor {
    fn give_the_room_to(&mut self, addressee: &Addressee) -> Result<(), TalkFailure>;
    fn release_the_room(&mut self) -> Result<(), TalkFailure>;
    fn hand_to_remote_agent(&mut self, agent: &AgentPane) -> Result<bool, TalkFailure>;
    fn drop_queued_voice_lines(&mut self, addressee: &Addressee) -> Result<usize, TalkFailure>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoomClaim {
    Granted,
    HeldBy(String),
}

pub trait RoomClaims {
    fn claim_the_room(&mut self, pane: &str) -> Result<RoomClaim, TalkFailure>;
}
