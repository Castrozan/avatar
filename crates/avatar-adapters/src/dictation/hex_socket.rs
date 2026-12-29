use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

const ANSWER_SECONDS: f64 = 0.3;
const MODE_FIELD: &str = "mode=";
const LISTENING_MODE: &str = "listening";

pub fn is_dictating(socket: &Path) -> io::Result<bool> {
    let reply = ask(socket, "state")?;
    let mode = reply
        .split_whitespace()
        .find_map(|field| field.strip_prefix(MODE_FIELD))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Hex answered without a mode"))?;
    Ok(mode == LISTENING_MODE)
}

fn ask(socket: &Path, command: &str) -> io::Result<String> {
    let patience = Some(Duration::from_secs_f64(ANSWER_SECONDS));
    let mut connection = UnixStream::connect(socket)?;
    connection.set_read_timeout(patience)?;
    connection.set_write_timeout(patience)?;
    connection.write_all(format!("{command}\n").as_bytes())?;
    let mut reply = String::new();
    connection.read_to_string(&mut reply)?;
    Ok(reply)
}
