use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Output, Stdio};
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tokio::time::timeout;

use crate::corrections::Corrections;
use crate::error::{Outcome, TranscriptionError, transport_failure};
use crate::segment::{clean_transcript, wav_bytes};

const EXECUTABLE: &str = "/Applications/Blood Hex.app/Contents/MacOS/blood-hex";
const SPEECH_MODEL: &str = "Library/Application Support/hex/models/parakeet-tdt-0.6b-v3-Q8_0.gguf";
const DISCOVERY_FILE: &str = ".blood-hex/local-api.json";
const LONGEST_TRANSCRIPTION: Duration = Duration::from_secs(60);
const LONGEST_LISTING: Duration = Duration::from_secs(5);
const TRANSCRIPT_LABEL: &str = "transcript:";

#[derive(Debug, Clone)]
pub struct BloodHex {
    speech_model: PathBuf,
    discovery_file: PathBuf,
}

impl BloodHex {
    #[must_use]
    pub fn of_home(home: &Path) -> Self {
        Self {
            speech_model: home.join(SPEECH_MODEL),
            discovery_file: home.join(DISCOVERY_FILE),
        }
    }

    #[must_use]
    pub fn is_open(&self) -> bool {
        self.discovery_file.exists()
    }

    pub async fn transcribe(&self, pcm: &[u8]) -> Outcome<String> {
        let wav = wav_bytes(pcm);
        let output = timeout(LONGEST_TRANSCRIPTION, self.answer_to(&wav))
            .await
            .map_err(|error| transport_failure(&error))?
            .map_err(|error| transport_failure(&error))?;
        let transcript = transcript_in(&output)?;
        Ok(match self.corrections().await {
            Ok(corrections) => corrections.applied_to(&transcript),
            Err(failure) => {
                let _ = writeln!(io::stderr(), "Hex words left uncorrected: {failure}");
                transcript
            }
        })
    }

    async fn corrections(&self) -> Outcome<Corrections> {
        let listing = Command::new(EXECUTABLE)
            .args(["--setting", "replacements"])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output();
        let listed = timeout(LONGEST_LISTING, listing)
            .await
            .map_err(|error| transport_failure(&error))?
            .map_err(|error| transport_failure(&error))?;
        Ok(Corrections::listed_in(&String::from_utf8_lossy(&listed.stdout)))
    }

    async fn answer_to(&self, wav: &[u8]) -> std::io::Result<Output> {
        let mut child = Command::new(EXECUTABLE)
            .args(["--transcribe-wav", "/dev/stdin"])
            .env("BLOOD_HEX_MODEL", &self.speech_model)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        if let Some(mut input) = child.stdin.take() {
            input.write_all(wav).await?;
        }
        child.wait_with_output().await
    }
}

fn transcript_in(output: &Output) -> Outcome<String> {
    let printed = String::from_utf8_lossy(&output.stdout);
    printed
        .lines()
        .find_map(|line| line.strip_prefix(TRANSCRIPT_LABEL))
        .filter(|_| output.status.success())
        .map(clean_transcript)
        .ok_or_else(|| refusal(output))
}

fn refusal(output: &Output) -> TranscriptionError {
    let complaint = String::from_utf8_lossy(&output.stderr);
    let reason = complaint.lines().last().unwrap_or_default();
    TranscriptionError::Unreachable(format!("Blood Hex did not transcribe: {reason}"))
}
