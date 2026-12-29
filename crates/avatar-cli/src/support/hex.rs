use std::path::PathBuf;

use avatar_transcription::{HexClient, ReqwestSender, RunningHex, hex_discovery_file};

type Connect = fn(ReqwestSender, PathBuf) -> HexClient<ReqwestSender>;

fn home() -> PathBuf {
    std::env::var("HOME").map(PathBuf::from).unwrap_or_default()
}

fn discovery_file() -> PathBuf {
    let platform = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    hex_discovery_file(&home(), platform)
}

fn running(connect: Connect) -> RunningHex<ReqwestSender> {
    RunningHex::new(connect(ReqwestSender::default(), discovery_file()), &home())
}

pub(crate) fn hex_client() -> HexClient<ReqwestSender> {
    HexClient::new(ReqwestSender::default(), discovery_file())
}

pub(crate) fn fastest_hex() -> RunningHex<ReqwestSender> {
    running(HexClient::new)
}

pub(crate) fn selected_hex() -> RunningHex<ReqwestSender> {
    running(HexClient::with_the_selected_model)
}
