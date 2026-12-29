mod occupancy;
mod status;

use std::num::NonZeroU64;

pub use occupancy::{VoiceChannel, VoicePresence, VoiceStateSeen};
pub use status::{CallStatus, Occupant, Stay, call_status, staying};

pub type Snowflake = NonZeroU64;
