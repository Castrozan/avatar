mod config;
mod failure;

pub use config::SeatConfig;
pub use failure::SeatFailure;

pub const RENDERER_PORT: u16 = 3000;
pub const COMMAND_TIMEOUT_SECONDS: u64 = 30;
pub(crate) const POLL_SECONDS: f64 = 0.25;
