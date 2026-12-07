pub const CONFIGURATION_FILE: &str = "listener.json";
pub const SPOKEN_FILE: &str = "spoken";
pub const TRANSCRIPT_FILE: &str = "transcript.jsonl";
pub const EMBEDDINGS_FILE: &str = "embeddings.jsonl";
pub const MEMBERS_FILE: &str = "members.json";
pub const ADDRESSED_FILE: &str = "addressed.jsonl";
pub const SPEECH_IN_PROGRESS_MARKER: &str = "speech-in-progress";
pub const SESSION_RECORDS: [&str; 5] = [
    TRANSCRIPT_FILE,
    EMBEDDINGS_FILE,
    MEMBERS_FILE,
    ADDRESSED_FILE,
    SPOKEN_FILE,
];
