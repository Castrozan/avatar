use std::os::unix::net::UnixStream;
use std::path::Path;

use super::connection::{answered, connect};
use crate::control::{Command, Outcome, Refusal, Request};
use crate::presence::Snowflake;

const START_SECONDS: f64 = 30.0;
const RETRY_SECONDS: f64 = 0.5;

pub trait Starting {
    fn start_the_bridge(&mut self);
    fn monotonic(&mut self) -> f64;
    fn sleep(&mut self, seconds: f64);
}

#[must_use]
pub fn join(
    socket: &Path,
    bot: Option<&str>,
    channel: Option<Snowflake>,
    starting: &mut impl Starting,
) -> Outcome {
    let Some(stream) = running_bridge(socket, starting) else {
        return Outcome::refused(Refusal::BridgeDidNotStart);
    };
    let request = Request::to(bot, Command::Join { channel });
    answered(stream, &request).unwrap_or(Outcome::refused(Refusal::BridgeClosedTheConnection))
}

fn running_bridge(socket: &Path, starting: &mut impl Starting) -> Option<UnixStream> {
    let running = connect(socket).ok();
    running.or_else(|| started_bridge(socket, starting))
}

fn start_and_connect(socket: &Path, starting: &mut impl Starting) -> Option<UnixStream> {
    starting.start_the_bridge();
    connect(socket).ok()
}

fn started_bridge(socket: &Path, starting: &mut impl Starting) -> Option<UnixStream> {
    let deadline = starting.monotonic() + START_SECONDS;
    let mut stream = start_and_connect(socket, starting);
    while stream.is_none() && starting.monotonic() < deadline {
        starting.sleep(RETRY_SECONDS);
        stream = start_and_connect(socket, starting);
    }
    stream
}
