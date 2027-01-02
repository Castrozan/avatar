use std::io::{Read, Result, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

const SOCKET: &str = ".blood-hex/ctl.sock";
const ASK_STATE: &[u8] = b"state\n";
const MODE: &str = "mode=";
const IDLE_MODE: &str = "hidden";
const ANSWERS_WITHIN: Duration = Duration::from_millis(200);

pub(super) fn is_dictating() -> bool {
    state().is_ok_and(|state| {
        state
            .split_whitespace()
            .find_map(|field| field.strip_prefix(MODE))
            .is_some_and(|mode| mode != IDLE_MODE)
    })
}

fn state() -> Result<String> {
    let home = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let mut hex = UnixStream::connect(home.join(SOCKET))?;
    hex.set_read_timeout(Some(ANSWERS_WITHIN))?;
    hex.set_write_timeout(Some(ANSWERS_WITHIN))?;
    hex.write_all(ASK_STATE)?;
    let mut state = String::new();
    hex.read_to_string(&mut state)?;
    Ok(state)
}
