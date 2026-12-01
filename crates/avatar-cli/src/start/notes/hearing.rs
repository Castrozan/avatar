use std::path::Path;

use avatar_seat::meetings::notes::ports::Hearing;
use avatar_transcript::transcript::Transcript;
use avatar_transcript::transcript::store::FileTranscriptStore;
use serde_json::Value;

use super::room::NotesRoom;

const TRANSCRIPT_FILE: &str = "transcript.jsonl";

pub(super) struct TranscriptHearing<'room> {
    transcript: Transcript<FileTranscriptStore>,
    room: &'room mut dyn NotesRoom,
}

impl<'room> TranscriptHearing<'room> {
    pub(super) fn new(session_directory: &Path, room: &'room mut dyn NotesRoom) -> Self {
        let store = FileTranscriptStore::new(session_directory.join(TRANSCRIPT_FILE));
        Self {
            transcript: Transcript::new(store),
            room,
        }
    }
}

impl Hearing for TranscriptHearing<'_> {
    fn heard_since(&mut self, sequence: i64) -> Vec<Value> {
        self.transcript.read_since(sequence).unwrap_or_default()
    }

    fn listening(&mut self) -> bool {
        self.room.hears_the_call()
    }
}
