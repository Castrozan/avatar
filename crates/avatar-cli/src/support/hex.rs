use std::path::PathBuf;

use avatar_transcription::{HexClient, ReqwestSender, RunningHex, hex_discovery_file};

type Connect = fn(ReqwestSender, PathBuf) -> HexClient<ReqwestSender>;

fn running(connect: Connect) -> RunningHex<ReqwestSender> {
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
    let platform = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let discovery_file = hex_discovery_file(&home, platform);
    RunningHex::new(connect(ReqwestSender::default(), discovery_file), &home)
}

pub(crate) fn fastest_hex() -> RunningHex<ReqwestSender> {
    running(HexClient::new)
}

pub(crate) fn selected_hex() -> RunningHex<ReqwestSender> {
    running(HexClient::with_the_selected_model)
}
