use std::path::PathBuf;

use avatar_transcription::{HexClient, ReqwestSender, RunningHex, hex_discovery_file};
use tokio::runtime::Runtime;

pub(super) fn running_hex() -> RunningHex<ReqwestSender> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let platform = if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let discovery_file = hex_discovery_file(&home, platform);
    let classic = HexClient::new(ReqwestSender::default(), discovery_file);
    RunningHex::new(classic, &home)
}

pub(super) fn transcribed(
    runtime: &Runtime,
    client: &RunningHex<ReqwestSender>,
    segment: &[u8],
) -> Result<String, String> {
    let spoken = runtime.block_on(client.transcribe(segment));
    spoken.map_err(|error| error.to_string())
}
