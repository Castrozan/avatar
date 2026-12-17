use avatar_transcript::archive::utterance::HeardUtterance;

use super::super::boundaries::WakeEffects;
use super::super::records::audio_seconds;

const ROOM_SOURCE: &str = "room";

fn utterance_of(text: &str, (audio_bytes, received_at): (u32, f64)) -> HeardUtterance {
    HeardUtterance {
        started_at: received_at - audio_seconds(audio_bytes),
        ended_at: received_at,
        source: ROOM_SOURCE.to_owned(),
        text: text.to_owned(),
        voice: None,
    }
}

pub(super) fn keep_heard(effects: &dyn WakeEffects, text: &str, heard: (u32, f64)) {
    if let Err(failure) = effects.keep(&utterance_of(text, heard)) {
        let line = format!(
            "Could not keep an utterance in the archive: {}",
            failure.message()
        );
        effects.report(&line);
    }
}
