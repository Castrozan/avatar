pub use avatar_floor::channel::{ADDRESSED_FILE, MEMBERS_FILE};

pub const CONFIGURATION_FILE: &str = "listener.json";
pub const TRANSCRIPT_FILE: &str = "transcript.jsonl";
pub const EMBEDDINGS_FILE: &str = "embeddings.jsonl";
pub const SPEECH_IN_PROGRESS_MARKER: &str = "speech-in-progress";
pub const ROOM_HEARING_FILE: &str = "room-hearing.json";
pub const DISCORD_BOTS_FILE: &str = "discord-bots.json";
pub const SESSION_RECORDS: [&str; 5] = [
    TRANSCRIPT_FILE,
    EMBEDDINGS_FILE,
    MEMBERS_FILE,
    ADDRESSED_FILE,
    ROOM_HEARING_FILE,
];
