use super::request::refusal_code_text;
use crate::error::{Outcome, missing_field};
use crate::segment::clean_transcript;
use serde_json::Value;

const QUEUE_FULL_STATUS: u16 = 429;

pub(super) fn accepted(status: u16, answer: Value) -> Outcome<Value> {
    if status == 200 {
        return Ok(answer);
    }
    if status == QUEUE_FULL_STATUS {
        return Err(crate::error::TranscriptionError::Busy);
    }
    Err(crate::error::TranscriptionError::Refused {
        code: refusal_code_text(&answer),
    })
}

pub(super) fn transcript_of(answer: &Value) -> Outcome<String> {
    let transcript = answer
        .get("transcript")
        .ok_or_else(|| missing_field("transcript"))?;
    transcript.as_str().map(clean_transcript).ok_or_else(|| {
        crate::error::TranscriptionError::MalformedBody("transcript is not text".to_owned())
    })
}
