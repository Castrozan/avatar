use std::fs;
use std::io;

use avatar_adapters::archive::recordings::{Recording, recordings_between, recordings_directory};
use avatar_seat::meetings::recording::ports::FinalTranscriber;
use avatar_transcript::archive::utterance::{HeardUtterance, Voice};
use avatar_transcript::echo::EchoFilter;
use avatar_transcription::{HexClient, ReqwestSender};
use tokio::runtime::{Builder, Runtime};

use super::spoken_spans::{SpokenSpan, spoken_spans};
use super::turn_voices::TurnVoices;
use crate::support::hex::discovery_file;

const NO_RECORDING: &str = "no sound was saved for this meeting";

pub(crate) struct HexFinalTranscriber {
    language: Option<String>,
    runtime: Runtime,
    hex: HexClient<ReqwestSender>,
    voices: TurnVoices,
}

fn utterance_of(source: &str, span: &SpokenSpan, text: String) -> HeardUtterance {
    HeardUtterance {
        started_at: span.started_at,
        ended_at: span.ended_at,
        source: source.to_owned(),
        text,
        voice: None,
    }
}

fn spans_of(recording: &Recording, window: (f64, f64)) -> io::Result<Vec<SpokenSpan>> {
    let pcm = fs::read(&recording.path)?;
    let mut spans = spoken_spans(&pcm, recording.started_at);
    spans.retain(|span| span.started_at <= window.1 && span.ended_at >= window.0);
    Ok(spans)
}

impl HexFinalTranscriber {
    pub(crate) fn new(language: Option<String>, voices: TurnVoices) -> io::Result<Self> {
        Ok(Self {
            language,
            runtime: Builder::new_multi_thread().enable_all().build()?,
            hex: HexClient::with_the_selected_model(ReqwestSender::default(), discovery_file()?),
            voices,
        })
    }

    fn utterance_in(&self, source: &str, span: &SpokenSpan) -> Result<HeardUtterance, String> {
        let heard = self.hex.transcribe(&span.pcm, self.language.as_deref());
        let text = self.runtime.block_on(heard);
        text.map(|text| utterance_of(source, span, text))
            .map_err(|failure| failure.to_string())
    }

    fn heard_in(
        &self,
        recording: &Recording,
        window: (f64, f64),
    ) -> Result<Vec<HeardUtterance>, String> {
        let spans = spans_of(recording, window).map_err(|failure| failure.to_string())?;
        let source = &recording.source;
        let heard = spans.iter().map(|span| self.utterance_in(source, span));
        heard.collect()
    }
}

fn recordings_in(since: f64, until: f64) -> Result<Vec<Recording>, String> {
    let recordings = recordings_between(&recordings_directory(), since, until)
        .map_err(|failure| failure.to_string())?;
    if recordings.is_empty() {
        return Err(NO_RECORDING.to_owned());
    }
    Ok(recordings)
}

fn without_echoes(mut heard: Vec<HeardUtterance>) -> Vec<HeardUtterance> {
    heard.sort_by(|left, right| left.ended_at.total_cmp(&right.ended_at));
    let mut echoes = EchoFilter::default();
    heard.retain(|line| {
        !line.text.is_empty() && !echoes.is_echo(&line.source, &line.text, line.ended_at)
    });
    heard
}

impl FinalTranscriber for HexFinalTranscriber {
    fn transcribe(&mut self, since: f64, until: f64) -> Result<Vec<HeardUtterance>, String> {
        let heard: Result<Vec<_>, String> = recordings_in(since, until)?
            .iter()
            .map(|recording| self.heard_in(recording, (since, until)))
            .collect();
        Ok(without_echoes(heard?.into_iter().flatten().collect()))
    }

    fn voice_in(&mut self, turn: &HeardUtterance) -> Option<Voice> {
        self.voices.voice_in(turn)
    }
}
