use std::sync::mpsc::Receiver;

use avatar_transcription::error::Outcome;
use avatar_transcription::{HexClient, HexCommand, ReqwestSender, TranscriptionError};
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
        let mut deaf = false;
        while let Ok(utterance) = utterances.recv() {
            let text = runtime.block_on(self.text_of(&utterance));
            deaf = report(&utterance, text, deaf);
        }
    }

    async fn text_of(&self, utterance: &Utterance) -> Outcome<String> {
        let language = Some(self.language.as_str());
        let answered = self
            .client
            .transcribe_when_free(&utterance.pcm, language, &self.model)
            .await;
        match answered {
            Err(TranscriptionError::Unreachable(_)) => {
                HexCommand
                    .transcribe(&utterance.pcm, language, &self.model)
                    .await
            }
            other => other,
        }
    }
}

fn report(utterance: &Utterance, text: Outcome<String>, was_deaf: bool) -> bool {
    match text {
        Ok(text) => {
            if !text.trim().is_empty() {
                print(&json!({
                    "event": "utterance",
                    "user": utterance.who.user,
                    "name": utterance.who.name,
                    "bot": utterance.who.bot,
                    "text": text,
                    "start_ms": utterance.start_ms,
                    "end_ms": utterance.end_ms,
                }));
            }
            false
        }
        Err(error) => {
            eprintln!(
                "No transcription of a segment of user {}: {error}",
                utterance.who.user
            );
            if !was_deaf {
                print(&json!({
                    "event": "cannot_hear",
                    "user": utterance.who.user,
                    "name": utterance.who.name,
                    "reason": error.to_string(),
                }));
            }
            true
        }
    }
}
