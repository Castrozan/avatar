mod commands;
mod finished;
mod label;
mod transcript;
mod utterance;
mod watch;

pub use commands::{acquire_listening, ask, follow, hear, listen_after};
pub use transcript::{TRANSCRIPT_FILE, read_since, wait_since};
pub use utterance::{HeardLine, next_utterance};
pub use watch::ListeningWatch;

pub const POLL_SECONDS: f64 = 0.1;
pub const VOICE_TAG: &str = "[voice]";
