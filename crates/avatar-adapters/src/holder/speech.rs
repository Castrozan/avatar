use std::io;
use std::time::Duration;

use avatar_conversation::voice_turns::{SpeechRequest, speech_command};
use avatar_holder::floor_holder::{Speech, SpeechFailure};

use crate::commands::Programs;
use crate::process::{Captured, run_captured};

const SPEECH_TIMEOUT: Duration = Duration::from_secs(310);

pub struct SeatSpeech<Output: FnMut() -> String> {
    programs: Programs,
    speech_output: Output,
}

impl<Output: FnMut() -> String> SeatSpeech<Output> {
    pub fn new(programs: Programs, speech_output: Output) -> Self {
        Self {
            programs,
            speech_output,
        }
    }
}

impl<Output: FnMut() -> String> Speech for SeatSpeech<Output> {
    fn speak(&mut self, text: &str) -> Result<(), SpeechFailure> {
        let command = speech_command(&neutral(text), &(self.speech_output)());
        let command = self.programs.resolve(command);
        let captured = run_captured(&command, &[], SPEECH_TIMEOUT);
        exit_of(&captured.map_err(|error| failure(&error))?)
    }
}

fn neutral(text: &str) -> SpeechRequest {
    SpeechRequest {
        text: text.to_owned(),
        emotion: "neutral".to_owned(),
        voice: None,
    }
}

fn exit_of(captured: &Captured) -> Result<(), SpeechFailure> {
    let message = format!("speech exited {}", captured.exit_code);
    captured
        .succeeded()
        .then_some(())
        .ok_or_else(|| SpeechFailure::new(message))
}

fn failure(error: &io::Error) -> SpeechFailure {
    SpeechFailure::new(error.to_string())
}
