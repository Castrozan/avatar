pub const ROOM_SOURCE: &str = "human";
pub const AVATAR_SPEAKER: &str = "avatar";
pub const SPEECH_IN_PROGRESS_MARKER: &str = "speech-in-progress";

#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptEntry {
    pub source: Option<String>,
    pub speaker: Option<String>,
    pub speech_ended: Option<f64>,
    pub time: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListeningSnapshot {
    pub listening: bool,
    pub speech_in_progress: bool,
    pub entries: Vec<TranscriptEntry>,
}

#[must_use]
pub fn speech_ended_at(entry: &TranscriptEntry) -> f64 {
    entry
        .speech_ended
        .filter(|ended| *ended != 0.0)
        .unwrap_or(entry.time)
}

#[must_use]
pub fn spoken_by_the_room(entry: &TranscriptEntry) -> bool {
    entry.source.as_deref() == Some(ROOM_SOURCE) && entry.speaker.as_deref() != Some(AVATAR_SPEAKER)
}

#[must_use]
pub fn room_spoke_within(entries: &[TranscriptEntry], seconds: f64, now: f64) -> bool {
    entries
        .iter()
        .any(|entry| spoken_by_the_room(entry) && now - speech_ended_at(entry) <= seconds)
}

#[must_use]
pub fn heard_within(snapshot: &ListeningSnapshot, seconds: f64, now: f64) -> bool {
    if !snapshot.listening {
        return false;
    }
    snapshot.speech_in_progress || room_spoke_within(&snapshot.entries, seconds, now)
}
