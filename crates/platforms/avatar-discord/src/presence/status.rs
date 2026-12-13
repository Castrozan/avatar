use serde::{Deserialize, Serialize};

use super::{Snowflake, VoiceChannel, VoicePresence};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CallStatus {
    pub joined: bool,
    pub listener_present: bool,
}

#[must_use]
pub fn call_status(
    presence: &VoicePresence,
    call: Option<VoiceChannel>,
    bot: Snowflake,
    listener: Snowflake,
) -> CallStatus {
    let joined = call.is_some_and(|place| presence.occupies(bot, place));
    let listener_present = joined && call.is_some_and(|place| presence.occupies(listener, place));
    CallStatus {
        joined,
        listener_present,
    }
}
