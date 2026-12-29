use std::sync::mpsc::Receiver;

use avatar_transcription::{HexClient, ReqwestSender};
use serde_json::json;
use tokio::runtime::Builder;

use super::events::print;
use super::who::Utterance;

pub(super) struct Transcription {
    pub(super) client: HexClient<ReqwestSender>,
    pub(super) model: String,
    pub(super) language: String,
}

impl Transcription {
    pub(super) fn run(self, utterances: &Receiver<Utterance>) {
        let Ok(runtime) = Builder::new_current_thread().enable_all().build() else {
            eprintln!("The transcription queue could not start");
            return;
        };
        while let Ok(utterance) = utterances.recv() {
            runtime.block_on(self.transcribe(&utterance));
        }
    }

    async fn transcribe(&self, utterance: &Utterance) {
        let text = self
            .client
            .transcribe_when_free(&utterance.pcm, Some(&self.language), &self.model)
            .await;
        match text {
            Ok(text) if !text.trim().is_empty() => print(&json!({
                "event": "utterance",
                "user": utterance.who.user,
                "name": utterance.who.name,
                "bot": utterance.who.bot,
                "text": text,
                "start_ms": utterance.start_ms,
                "end_ms": utterance.end_ms,
            })),
            Ok(_) => {}
            Err(error) => eprintln!(
                "Hex did not transcribe a segment of user {}: {error}",
                utterance.who.user
            ),
        }
    }
}
