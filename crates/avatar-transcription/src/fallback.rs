use std::future::Future;
use std::time::Duration;

use crate::error::TranscriptionError;
use crate::http::HttpSender;
use crate::running_hex::RunningHex;
use crate::scribe::ScribeClient;
use crate::spoken_languages::{drop_unspoken_segment, is_written_in_one_of, languages_named_by};

pub const CLOUD_PATIENCE: Duration = Duration::from_secs(3);

type Heard = Result<String, TranscriptionError>;

pub async fn transcribe_locally_first<S: HttpSender>(
    cloud: &mut ScribeClient<S>,
    local: &RunningHex<S>,
    pcm: &[u8],
    language: Option<&str>,
    diagnostics: &mut Vec<String>,
) -> Heard {
    match transcribe_locally(local, pcm, language, diagnostics).await {
        Err(failure) => {
            diagnostics.push(format!("Hex transcription failed, using Scribe: {failure}"));
            cloud.transcribe(pcm, language, diagnostics).await
        }
        heard => heard,
    }
}

pub async fn transcribe_cloud_first<S: HttpSender>(
    cloud: &mut ScribeClient<S>,
    locally: impl Future<Output = Result<String, TranscriptionError>>,
    pcm: &[u8],
    language: Option<&str>,
    diagnostics: &mut Vec<String>,
) -> Heard {
    let mut cloud_notes = Vec::new();
    let in_the_cloud = cloud.transcribe(pcm, language, &mut cloud_notes);
    let (heard, note) = first_heard(in_the_cloud, locally).await;
    diagnostics.append(&mut cloud_notes);
    diagnostics.extend(note);
    heard
}

fn has_words(heard: &Heard) -> bool {
    heard.as_ref().is_ok_and(|text| !text.trim().is_empty())
}

async fn first_heard(
    in_the_cloud: impl Future<Output = Heard>,
    locally: impl Future<Output = Heard>,
) -> (Heard, Option<String>) {
    tokio::pin!(in_the_cloud);
    tokio::pin!(locally);
    let patience = tokio::time::sleep(CLOUD_PATIENCE);
    tokio::pin!(patience);
    let late = || {
        format!(
            "Scribe gave no answer within {} s, using Hex",
            CLOUD_PATIENCE.as_secs()
        )
    };
    let mut waiting = true;
    let mut heard_locally: Option<Heard> = None;
    let failure = loop {
        tokio::select! {
            outcome = &mut in_the_cloud => match outcome {
                Ok(text) => return (Ok(text), None),
                Err(error) => break error,
            },
            heard = &mut locally, if heard_locally.is_none() => {
                if !waiting && has_words(&heard) {
                    return (heard, Some(late()));
                }
                heard_locally = Some(heard);
            },
            () = &mut patience, if waiting => {
                waiting = false;
                if let Some(heard) = heard_locally.take_if(|heard| has_words(heard)) {
                    return (heard, Some(late()));
                }
            },
        }
    };
    let note = format!("Cloud transcription failed, using Hex: {failure}");
    let heard = match heard_locally {
        Some(heard) => heard,
        None => locally.await,
    };
    (heard, Some(note))
}

pub async fn transcribe_locally<S: HttpSender>(
    local: &RunningHex<S>,
    pcm: &[u8],
    language: Option<&str>,
    diagnostics: &mut Vec<String>,
) -> Heard {
    let text = local.transcribe(pcm, language).await?;
    let languages = languages_named_by(language);
    if is_written_in_one_of(&text, &languages) {
        return Ok(text);
    }
    let heard_as = format!("Hex in {}", language.unwrap_or("None"));
    Ok(drop_unspoken_segment(&heard_as, diagnostics))
}
