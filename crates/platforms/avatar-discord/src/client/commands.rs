use std::io::{self, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use super::connection::{answered, connect, send};
use crate::control::{Command, Outcome, Refusal, Request, Status};

#[must_use]
pub fn status(socket: &Path, bot: Option<&str>) -> Status {
    connect(socket)
        .and_then(|stream| answered(stream, &Request::to(bot, Command::Status)))
        .unwrap_or_default()
}

#[must_use]
pub fn leave(socket: &Path, bot: Option<&str>) -> Outcome {
    connect(socket)
        .and_then(|stream| answered(stream, &Request::to(bot, Command::Leave)))
        .unwrap_or(Outcome::DONE)
}

#[must_use]
pub fn play(socket: &Path, bot: Option<&str>, clip: &Path) -> Outcome {
    let Ok(stream) = connect(socket) else {
        return Outcome::refused(Refusal::BridgeNotRunning);
    };
    let Ok(path) = std::path::absolute(clip) else {
        return Outcome::refused(Refusal::ClipUnplayable);
    };
    answered(stream, &Request::to(bot, Command::Play { path }))
        .unwrap_or(Outcome::refused(Refusal::BridgeClosedTheConnection))
}

pub fn capture(
    socket: &Path,
    bot: Option<&str>,
    bots: bool,
    separate: bool,
    output: &mut impl Write,
) -> io::Result<()> {
    let mut stream = connect(socket)?;
    send(&mut stream, &Request::to(bot, Command::Capture { bots, separate }))?;
    io::copy(&mut stream, output).map(drop)
}

pub fn hear(socket: &Path, bot: Option<&str>, bots: bool) -> io::Result<UnixStream> {
    let mut stream = connect(socket)?;
    send(&mut stream, &Request::to(bot, Command::Hear { bots }))?;
    Ok(stream)
}
