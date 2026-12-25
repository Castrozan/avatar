use super::PlaybackFailure;
use crate::playback::PlaybackReport;

pub(super) fn seat_failure(report: &PlaybackReport) -> PlaybackFailure {
    let Some(status) = report.exit_status else {
        return Some("the seat player did not start".to_owned());
    };
    status
        .code()
        .filter(|code| *code != 0)
        .map(|code| format!("the seat player exited with {code}: {}", report.stderr))
}
