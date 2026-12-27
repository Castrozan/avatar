mod arithmetic;
mod configured;
mod enrollment;
mod error;
mod heard;
mod identifier;
mod listened;
mod room_hearing;
mod storage;
mod voice_labels;

pub use arithmetic::{cosine_similarity, mean_vector, python_hypot, python_sum, unit_vector};
pub use configured::configured_identifier;
pub use enrollment::{MINIMUM_ENROLLMENT_EMBEDDINGS, enroll};
pub use error::VoiceError;
pub use heard::Heard;
pub use identifier::{
    DisabledIdentifier, Embedder, EmbedderLoader, SpeakerIdentification, SpeakerIdentifier,
};
pub use listened::{ListenedVoices, enrolled_voices};
pub use room_hearing::RoomHearing;
pub use storage::{
    MATCH_THRESHOLD, VoiceProfile, VoiceProfiles, append_embedding, read_embeddings,
    validated_name, voices_directory,
};
pub use voice_labels::VoiceLabels;
