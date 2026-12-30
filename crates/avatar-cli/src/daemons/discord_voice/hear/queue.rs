use std::sync::mpsc::Receiver;

use avatar_transcription::error::Outcome;
use avatar_transcription::{
    HexClient, HexCommand, ReqwestSender, ScribeClient, TranscriptionError, transcribe_cloud_first,
};
use serde_json::json;
use tokio::runtime::Builder;

use super::events::print;
use super::who::Utterance;

pub(super) struct Transcription {
    pub(super) cloud: ScribeClient<ReqwestSender>,
    pub(super) client: HexClient<ReqwestSender>,
    pub(super) model: String,
    pub(super) language: String,
}

impl Transcription {
    pub(super) fn run(mut self, utterances: &Receiver<Utterance>) {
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

    async fn text_of(&mut self, utterance: &Utterance) -> Outcome<String> {
        let pcm = &utterance.pcm;
        let language = Some(self.language.as_str());
        let locally = heard_by_hex(&self.client, pcm, language, &self.model);
        let mut notes = Vec::new();
        let text = transcribe_cloud_first(&mut self.cloud, locally, pcm, language, &mut notes).await;
        for note in notes {
            eprintln!("{note}");
        }
        text
    }
}

async fn heard_by_hex(
    client: &HexClient<ReqwestSender>,
    pcm: &[u8],
    language: Option<&str>,
    model: &str,
) -> Outcome<String> {
    match client.transcribe_when_free(pcm, language, model).await {
        Err(TranscriptionError::Unreachable(_)) => {
            HexCommand.transcribe(pcm, language, model).await
        }
        other => other,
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
