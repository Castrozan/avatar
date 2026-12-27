use super::super::boundaries::WakeEffects;
use super::super::failure::Boundary;

const TRANSCRIBER_ATTEMPTS: usize = 5;
const TRANSCRIBER_RETRY_SECONDS: f64 = 0.4;

fn attempt(effects: &dyn WakeEffects, segment: &[u8]) -> Option<Boundary<String>> {
    match effects.transcribe(segment) {
        Err(failure) if failure.is_unavailable() => {
            effects.pause(TRANSCRIBER_RETRY_SECONDS);
            None
        }
        outcome => Some(outcome),
    }
}

fn persistently(effects: &dyn WakeEffects, segment: &[u8]) -> Boundary<String> {
    (1..TRANSCRIBER_ATTEMPTS)
        .find_map(|_| attempt(effects, segment))
        .unwrap_or_else(|| effects.transcribe(segment))
}

pub(super) fn transcribed(
    transcriber_is_silent: &mut bool,
    effects: &dyn WakeEffects,
    segment: &[u8],
) -> Boundary<String> {
    let outcome = if *transcriber_is_silent {
        effects.transcribe(segment)
    } else {
        persistently(effects, segment)
    };
    let was_silent = std::mem::replace(transcriber_is_silent, false);
    match &outcome {
        Err(failure) if failure.is_unavailable() => {
            *transcriber_is_silent = true;
            if !was_silent {
                effects.alert(&format!("I cannot hear you: {}", failure.message()));
            }
        }
        _ if was_silent => effects.report("The transcriber answers again"),
        _ => {}
    }
    outcome
}
