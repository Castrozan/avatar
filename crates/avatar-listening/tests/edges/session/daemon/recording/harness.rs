use std::io;
use std::path::Path;

use super::doubles::{Identities, Script, Shared, Ticks};
use super::spoken::Spoken;
use crate::edges::session::daemon::fakes::{Archive, Notes};
use avatar_listening::listener::daemon::{RecorderParts, SegmentRecorder, TranscriptRecorder};
use avatar_listening::listener::speaker_identity::Heard;
use avatar_transcript::archive::utterance::HeardUtterance;

pub(super) type Heards = Vec<(String, Option<String>)>;

fn script_of(heard: &Heards) -> Script {
    let outcomes = heard.iter().map(|(text, _)| Ok(text.clone())).collect();
    Script::new(outcomes, &Shared::default())
}

fn identities_of(heard: &Heards) -> Identities {
    let audible = heard.iter().filter(|(text, _)| !text.is_empty());
    let speakers = audible.map(|(_, speaker)| speaker.clone());
    Identities(
        speakers
            .map(|speaker| Heard {
                speaker,
                ..Heard::default()
            })
            .collect(),
    )
}

pub(super) fn recorder_in(root: &Path, heard: &Heards, archive: Archive) -> impl SegmentRecorder {
    TranscriptRecorder::new(RecorderParts {
        transcript_path: root.join("transcript.jsonl"),
        embeddings_path: root.join("embeddings.jsonl"),
        language: None,
        transcriber: script_of(heard),
        identifier: identities_of(heard),
        timing: Ticks::new(&Shared::default()),
        archive,
    })
}

pub(super) fn record_all(recorder: &mut impl SegmentRecorder, spoken: &[Spoken]) -> Vec<String> {
    let mut notes = Notes::default();
    for (index, item) in spoken.iter().enumerate() {
        assert!(recorder.record(&item.segment(index), &mut notes).is_ok());
    }
    notes.0
}

fn failing_or_working(failing: bool) -> Archive {
    Archive {
        failing,
        ..Archive::default()
    }
}

fn heards_of(spoken: &[Spoken]) -> Heards {
    let heard = spoken.iter().enumerate();
    heard
        .map(|(index, item)| (item.text(index), item.speaker.clone()))
        .collect()
}

pub(super) struct Run {
    pub(super) kept: Vec<HeardUtterance>,
    pub(super) notes: Vec<String>,
    pub(super) transcript: String,
}

fn finished(root: &Path, archive: &Archive, notes: Vec<String>) -> Run {
    let transcript = std::fs::read_to_string(root.join("transcript.jsonl")).unwrap_or_default();
    Run {
        kept: archive.kept.take(),
        notes,
        transcript,
    }
}

pub(super) fn run(spoken: &[Spoken], failing: bool) -> io::Result<Run> {
    let root = tempfile::tempdir()?;
    let archive = failing_or_working(failing);
    let heard = heards_of(spoken);
    let mut recorder = recorder_in(root.path(), &heard, archive.clone());
    let notes = record_all(&mut recorder, spoken);
    Ok(finished(root.path(), &archive, notes))
}
