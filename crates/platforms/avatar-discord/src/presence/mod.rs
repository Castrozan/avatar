mod occupancy;
mod status;

use std::num::NonZeroU64;

pub use occupancy::{VoiceChannel, VoicePresence, VoiceStateSeen};
pub use status::{CallStatus, call_status};

pub type Snowflake = NonZeroU64;
