use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::exec::{run_checked, run_unchecked};
use serde_json::Value;

use super::a2a::on_host;
use super::process::TalkProcess;

const VOICE_SENDER: &str = "voice";
const INBOX_SECONDS: f64 = 20.0;
const ACKNOWLEDGE_SECONDS: f64 = 20.0;
const SWEEPS: usize = 4;
const NOT_AN_INBOX: &str = "a2a inbox did not answer a JSON object with messages";

pub struct VoiceQueue {
    process: TalkProcess,
}

impl VoiceQueue {
    #[must_use]
    pub const fn new(process: TalkProcess) -> Self {
        Self { process }
    }

    pub fn drop_for(&mut self, host: Option<&str>, pane: &str) -> Result<usize, TalkFailure> {
        let mut dropped = 0;
        for _ in 0..SWEEPS {
            let identifiers = self.queued_voice_lines(host, pane)?;
            if identifiers.is_empty() {
                return Ok(dropped);
            }
            for identifier in &identifiers {
                dropped += usize::from(self.acknowledge(host, pane, identifier)?);
            }
        }
        Err(TalkFailure::new(format!(
            "voice lines for {pane} kept arriving while the conversation closed"
        )))
    }

    fn queued_voice_lines(
        &mut self,
        host: Option<&str>,
        pane: &str,
    ) -> Result<Vec<String>, TalkFailure> {
        let argv = on_host(host, &["a2a", "inbox", pane]);
        let output = run_checked(&mut self.process, &argv, Some(INBOX_SECONDS))?;
        voice_identifiers(&output.stdout)
    }

    fn acknowledge(
        &mut self,
        host: Option<&str>,
        pane: &str,
        identifier: &str,
    ) -> Result<bool, TalkFailure> {
        let argv = on_host(host, &["a2a", "ack", pane, identifier]);
        let output = run_unchecked(&mut self.process, &argv, Some(ACKNOWLEDGE_SECONDS))?;
        Ok(output.status == 0)
    }
}

fn voice_identifiers(inbox_text: &str) -> Result<Vec<String>, TalkFailure> {
    let inbox: Value = serde_json::from_str(inbox_text)
        .map_err(|error| TalkFailure::new(format!("{NOT_AN_INBOX}: {error}")))?;
    let messages = inbox
        .get("messages")
        .and_then(Value::as_array)
        .ok_or_else(|| TalkFailure::new(NOT_AN_INBOX))?;
    Ok(messages
        .iter()
        .filter(|message| {
            message.get("claimedSender").and_then(Value::as_str) == Some(VOICE_SENDER)
        })
        .filter_map(|message| message.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect())
}
