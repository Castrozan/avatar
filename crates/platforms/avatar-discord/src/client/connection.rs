use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;

use serde::de::DeserializeOwned;

use crate::control::Request;

pub(super) fn connect(socket: &Path) -> io::Result<UnixStream> {
    UnixStream::connect(socket)
}

pub(super) fn send(stream: &mut UnixStream, request: &Request) -> io::Result<()> {
    let mut line = serde_json::to_vec(request)?;
    line.push(b'\n');
    stream.write_all(&line)
}

pub(super) fn answered<Reply: DeserializeOwned>(
    mut stream: UnixStream,
    request: &Request,
) -> io::Result<Reply> {
    send(&mut stream, request)?;
    let mut line = String::new();
    BufReader::new(stream).read_line(&mut line)?;
    Ok(serde_json::from_str(&line)?)
}
