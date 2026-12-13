use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::thread::{self, JoinHandle};

use tempfile::TempDir;

pub(crate) type Checked = Result<(), Box<dyn std::error::Error>>;

pub(crate) struct Scratch {
    directory: TempDir,
}

impl Scratch {
    pub(crate) fn new() -> std::io::Result<Self> {
        TempDir::new().map(|directory| Self { directory })
    }

    pub(crate) fn socket(&self) -> PathBuf {
        self.directory.path().join("discord-voice.sock")
    }
}

fn answer(listener: &UnixListener, reply: &[u8]) -> String {
    let Ok((mut stream, _)) = listener.accept() else {
        return String::new();
    };
    let mut request = String::new();
    let _ = BufReader::new(&stream).read_line(&mut request);
    let _ = stream.write_all(reply);
    request
}

pub(crate) type Bridge = JoinHandle<String>;

pub(crate) fn bridge(socket: &Path, reply: &'static [u8]) -> std::io::Result<Bridge> {
    let listener = UnixListener::bind(socket)?;
    Ok(thread::spawn(move || answer(&listener, reply)))
}

pub(crate) fn request_received(bridge: Bridge) -> Result<String, String> {
    bridge
        .join()
        .map_err(|_| "the fake bridge failed".to_owned())
}

fn record(listener: &UnixListener, reply: &[u8]) -> Vec<u8> {
    let Ok((mut stream, _)) = listener.accept() else {
        return Vec::new();
    };
    let mut received = Vec::new();
    let _ = stream.read_to_end(&mut received);
    let _ = stream.write_all(reply);
    received
}

pub(crate) type Recording = JoinHandle<Vec<u8>>;

pub(crate) fn recording_bridge(socket: &Path, reply: &'static [u8]) -> std::io::Result<Recording> {
    let listener = UnixListener::bind(socket)?;
    Ok(thread::spawn(move || record(&listener, reply)))
}

pub(crate) fn recorded(bridge: Recording) -> Result<Vec<u8>, String> {
    bridge
        .join()
        .map_err(|_| "the fake bridge failed".to_owned())
}
