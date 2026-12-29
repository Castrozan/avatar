use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refusal {
    ListenerNotInAVoiceChannel,
    VoiceConnectionFailed,
    NotInACall,
    ClipUnplayable,
    BridgeDidNotStart,
    BridgeNotRunning,
    BridgeClosedTheConnection,
    UnknownRequest,
    UnknownBot,
    UnknownChannel,
    GatewayRefused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    pub error: Option<Refusal>,
}

impl Outcome {
    pub const DONE: Self = Self { error: None };

    #[must_use]
    pub const fn refused(refusal: Refusal) -> Self {
        Self {
            error: Some(refusal),
        }
    }

    #[must_use]
    pub const fn succeeded(self) -> bool {
        self.error.is_none()
    }
}
