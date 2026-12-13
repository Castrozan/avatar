use std::io::{self, Write};
use std::path::Path;

use super::connection::{answered, connect, send};
use crate::control::{Outcome, Refusal, Request};
use crate::presence::CallStatus;

#[must_use]
pub fn status(socket: &Path) -> CallStatus {
    connect(socket)
        .and_then(|stream| answered(stream, &Request::Status))
        .unwrap_or_default()
}

#[must_use]
pub fn leave(socket: &Path) -> Outcome {
    connect(socket)
        .and_then(|stream| answered(stream, &Request::Leave))
        .unwrap_or(Outcome::DONE)
}

#[must_use]
pub fn play(socket: &Path, clip: &Path) -> Outcome {
    let Ok(stream) = connect(socket) else {
        return Outcome::refused(Refusal::BridgeNotRunning);
    };
    let Ok(path) = std::path::absolute(clip) else {
        return Outcome::refused(Refusal::ClipUnplayable);
    };
    answered(stream, &Request::Play { path })
        .unwrap_or(Outcome::refused(Refusal::BridgeClosedTheConnection))
}

pub fn capture(socket: &Path, output: &mut impl Write) -> io::Result<()> {
    let mut stream = connect(socket)?;
    send(&mut stream, &Request::Capture)?;
    io::copy(&mut stream, output).map(drop)
}
