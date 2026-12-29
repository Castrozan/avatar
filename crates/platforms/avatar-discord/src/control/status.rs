use serde::{Deserialize, Serialize};

use crate::presence::CallStatus;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BotStatus {
    pub name: String,
    pub default: bool,
    #[serde(flatten)]
    pub call: CallStatus,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Status {
    pub bots: Vec<BotStatus>,
}
