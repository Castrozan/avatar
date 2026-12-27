use avatar_transcription::{ReqwestSender, RunningHex};
use tokio::runtime::Runtime;

pub(super) fn transcribed(
    runtime: &Runtime,
    client: &RunningHex<ReqwestSender>,
    segment: &[u8],
) -> Result<String, String> {
    let spoken = runtime.block_on(client.transcribe(segment, None));
    spoken.map_err(|error| error.to_string())
}
