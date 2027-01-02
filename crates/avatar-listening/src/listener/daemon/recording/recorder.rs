use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::echo::EchoFilter;
use avatar_transcript::transcript::Transcript;
use avatar_transcript::transcript::store::FileTranscriptStore;

use super::archiving::{keep_in_archive, segment_opened};
use super::entry_details::{
    details_of, keep_embedding, non_empty, sequence_of, utterance_of, without_echo,
};
use super::error::RecordError;
use super::transcriber::{Transcriber, transcribe_when_ready};
use crate::listener::daemon::segments::QueuedSegment;
use crate::listener::daemon::timing::Timing;
use crate::listener::diagnostics::Diagnostics;
use crate::listener::speaker_identity::SpeakerIdentification;

pub trait SegmentRecorder {
    fn record(
        &mut self,
        segment: &QueuedSegment,
        notes: &mut dyn Diagnostics,
    ) -> Result<(), RecordError>;
}

pub struct TranscriptRecorder<Engine, Identity, Clock, Archive> {
    transcript: Transcript<FileTranscriptStore>,
    embeddings_path: PathBuf,
    language: Option<String>,
    marks_strangers: Arc<AtomicBool>,
    echoes: EchoFilter,
    transcriber: Engine,
    identifier: Identity,
    timing: Clock,
    archive: Archive,
}

pub struct RecorderParts<Engine, Identity, Clock, Archive> {
    pub transcript_path: PathBuf,
    pub embeddings_path: PathBuf,
    pub language: Option<String>,
    pub marks_strangers: Arc<AtomicBool>,
    pub transcriber: Engine,
    pub identifier: Identity,
    pub timing: Clock,
    pub archive: Archive,
}

impl<Engine, Identity, Clock, Archive> TranscriptRecorder<Engine, Identity, Clock, Archive> {
    pub fn new(parts: RecorderParts<Engine, Identity, Clock, Archive>) -> Self {
        Self {
            transcript: Transcript::new(FileTranscriptStore::new(parts.transcript_path)),
            embeddings_path: parts.embeddings_path,
            language: parts.language,
            marks_strangers: parts.marks_strangers,
            echoes: EchoFilter::default(),
            transcriber: parts.transcriber,
            identifier: parts.identifier,
            timing: parts.timing,
            archive: parts.archive,
        }
    }
}

impl<Engine: Transcriber, Identity: SpeakerIdentification, Clock: Timing, Archive: UtteranceKeeper>
    TranscriptRecorder<Engine, Identity, Clock, Archive>
{
    fn fresh_text(&mut self, segment: &QueuedSegment) -> Result<Option<String>, RecordError> {
        let language = self.language.as_deref();
        let audio = &segment.audio;
        let engine = &mut self.transcriber;
        let text = transcribe_when_ready(engine, &mut self.timing, audio, language)?;
        let (echoes, timing, source) = (&mut self.echoes, &mut self.timing, &segment.source);
        Ok(non_empty(text).and_then(|text| without_echo(echoes, timing, source, text)))
    }

    fn store(
        &mut self,
        segment: &QueuedSegment,
        text: String,
        started: f64,
        notes: &mut dyn Diagnostics,
    ) -> Result<(), RecordError> {
        let heard = self.identifier.identify(&segment.audio, notes);
        let is_stranger = self.marks_strangers.load(Ordering::Relaxed) && heard.label.is_some();
        keep_in_archive(&self.archive, (segment, &text, &heard), notes);
        let details = details_of(segment, &text, started, is_stranger);
        let utterance = utterance_of(segment, text, heard.speaker);
        let now = self.timing.wall_seconds();
        let entry = self.transcript.append(utterance, now, &details)?;
        keep_embedding(&self.embeddings_path, sequence_of(&entry), &heard.embedding)
    }
}

impl<Engine: Transcriber, Identity: SpeakerIdentification, Clock: Timing, Archive: UtteranceKeeper>
    SegmentRecorder for TranscriptRecorder<Engine, Identity, Clock, Archive>
{
    fn record(
        &mut self,
        segment: &QueuedSegment,
        notes: &mut dyn Diagnostics,
    ) -> Result<(), RecordError> {
        let started = self.timing.wall_seconds();
        let Some(text) = self.fresh_text(segment)? else {
            let seconds = segment.heard.speech_ended - segment_opened(segment);
            notes.note(&format!(
                "Wrote nothing for {seconds:.1} s of {} speech: no words, or an echo",
                segment.source
            ));
            return Ok(());
        };
        self.store(segment, text, started, notes)
    }
}
