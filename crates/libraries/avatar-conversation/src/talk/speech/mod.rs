mod say;
mod spoken;
mod turn;

pub use say::{print_completed, reply, say, speak_on_seat, speech_argv};
pub use spoken::{CompletedSpeech, spoken_in_turn};

pub const SPEECH_TIMEOUT_SECONDS: f64 = 310.0;
const WITHHELD_EXIT_STATUS: i32 = 1;
