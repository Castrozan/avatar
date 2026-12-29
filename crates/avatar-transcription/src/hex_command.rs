use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;
use tokio::time::timeout;

use crate::error::{Outcome, TranscriptionError, malformed, missing_field, transport_failure};
use crate::segment::{clean_transcript, wav_bytes};

const PROGRAM: &str = "hex";
const TRANSCRIPT_STATUS: &str = "transcript";
const LONGEST_TRANSCRIPTION: Duration = Duration::from_secs(60);
const PRIVATE_FILE: u32 = 0o600;

static SCRATCH_COUNT: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, Default)]
pub struct HexCommand;

impl HexCommand {
    pub async fn transcribe(
        &self,
        pcm: &[u8],
        language: Option<&str>,
        model: &str,
    ) -> Outcome<String> {
        let scratch = Scratch::holding(&wav_bytes(pcm))?;
        let output = timeout(
            LONGEST_TRANSCRIPTION,
            run(scratch.path(), language, model),
        )
        .await
        .map_err(|error| transport_failure(&error))?
        .map_err(|error| transport_failure(&error))?;
        transcript_in(&output)
    }
}

async fn run(
    file: &Path,
    language: Option<&str>,
    model: &str,
) -> std::io::Result<std::process::Output> {
    let mut command = Command::new(PROGRAM);
    command.args(["transcribe", "--json", "--model", model]);
    if let Some(language) = language.filter(|code| !code.is_empty()) {
        command.args(["--language", language]);
    }
    command
        .arg(file)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await
}

fn transcript_in(output: &std::process::Output) -> Outcome<String> {
    let reply: Value = serde_json::from_slice(&output.stdout).map_err(|error| {
        if output.status.success() {
            malformed(&error)
        } else {
            refused(&output.status.to_string())
        }
    })?;
    let status = reply.get("status").and_then(Value::as_str);
    if !output.status.success() || status != Some(TRANSCRIPT_STATUS) {
        return Err(refused(status.unwrap_or("no status")));
    }
    let text = reply
        .get("text")
        .and_then(Value::as_str)
        .ok_or_else(|| missing_field("text"))?;
    Ok(clean_transcript(text))
}

fn refused(code: &str) -> TranscriptionError {
    TranscriptionError::Refused {
        code: format!("hex transcribe: {code}"),
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn holding(wav: &[u8]) -> Outcome<Self> {
        let directory = std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let name = format!(
            "avatar-hear-{}-{}.wav",
            std::process::id(),
            SCRATCH_COUNT.fetch_add(1, Ordering::Relaxed)
        );
        let path = directory.join(name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(PRIVATE_FILE)
            .open(&path)
            .map_err(|error| transport_failure(&error))?;
        let scratch = Self(path);
        file.write_all(wav)
            .map_err(|error| transport_failure(&error))?;
        Ok(scratch)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
