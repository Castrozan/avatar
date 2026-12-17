use avatar_transcript::archive::utterance::HeardUtterance;

use super::super::boundaries::WakeEffects;
use super::super::records::{audio_seconds, report_wake};
use crate::arbitration::room_holding::HeardSegment;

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

pub(super) fn recorded_nonempty(
    dry_run: bool,
    effects: &dyn WakeEffects,
    (heard, audio, received_at): (&str, &HeardSegment, f64),
) -> bool {
    report_wake(effects, heard, audio.audio_byte_count);
    if heard.is_empty() {
        effects.report("Ignored wake: empty transcript");
        return false;
    }
    if !dry_run {
        keep_heard(effects, heard, (audio.audio_byte_count, received_at));
    }
    true
}
