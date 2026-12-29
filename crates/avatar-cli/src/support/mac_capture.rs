use std::env::current_exe;
use std::path::PathBuf;

use avatar_listening::listener::capture::{
    capture_command, command_by_device, hearing_device, is_discord_device,
};
use avatar_listening::listener::session::bots_of_directory;
use avatar_mac::client::{CALL_DEVICE, MEETING_FLAG, MEETING_MICROPHONE};

use super::runtime::session_directory;

const PROGRAM: &str = "avatar";

fn program() -> String {
    let path = current_exe().unwrap_or_else(|_| PathBuf::from(PROGRAM));
    path.to_string_lossy().into_owned()
}

fn seat_words(device: &str) -> Vec<&'static str> {
    match device {
        CALL_DEVICE => vec!["mac", "call-capture"],
        MEETING_MICROPHONE => vec!["mac", "seat", MEETING_FLAG],
        _ => vec!["mac", "seat"],
    }
}

#[must_use]
pub(crate) fn mac_capture_command(device: &str) -> Vec<String> {
    let words = seat_words(device).into_iter().map(str::to_owned);
    std::iter::once(program()).chain(words).collect()
}

fn machine_words(device: &str) -> Vec<String> {
    if cfg!(target_os = "macos") {
        mac_capture_command(device)
    } else {
        capture_command(device)
    }
}

pub(crate) fn capture_words(device: &str) -> Vec<String> {
    let heard = if is_discord_device(device) {
        hearing_device(device, &bots_of_directory(&session_directory()))
    } else {
        device.to_owned()
    };
    command_by_device(machine_words)(&heard)
}
