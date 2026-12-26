use avatar_seat::meetings::recording::ports::FinalTranscriber;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice};

pub(in crate::recording) struct ScriptedFinal(
    pub(in crate::recording) Result<Vec<HeardUtterance>, String>,
);

impl FinalTranscriber for ScriptedFinal {
    fn transcribe(&mut self, _since: f64, _until: f64) -> Result<Vec<HeardUtterance>, String> {
        self.0.clone()
    }

    fn voice_in(&mut self, turn: &HeardUtterance) -> Option<Voice> {
        turn.voice.clone()
    }
}
