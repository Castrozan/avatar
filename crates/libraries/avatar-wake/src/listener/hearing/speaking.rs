use avatar_listening::barge_in::decision::{SPEECH_FRAMES, SPEECH_PROBABILITY, VoiceActivity};
use avatar_listening::listener::capture::FRAME_BYTES;

pub(super) fn holds_speech(voice_activity: &mut dyn VoiceActivity, segment: &[u8]) -> bool {
    voice_activity.reset();
    segment
        .chunks(FRAME_BYTES)
        .filter(|frame| voice_activity.speech_probability(frame) >= SPEECH_PROBABILITY)
        .nth(SPEECH_FRAMES - 1)
        .is_some()
}
