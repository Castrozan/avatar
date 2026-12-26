use avatar_transcript::archive::line::{Line, SpeakerSource};
use avatar_transcript::archive::utterance::HeardUtterance;
use serde_json::{Value, json};

use super::super::ports::Ports;
use super::utterances::{audience_of, speaker_of};
use super::{Recorded, Recorder};

pub fn write_final_transcript(meeting: &Recorded, ports: &mut Ports) {
    let recorder = &meeting.recorder;
    let event = match final_lines(recorder, ports) {
        Ok(lines) => json!({"meeting": "final_transcript", "id": recorder.meeting, "lines": lines}),
        Err(reason) => failed(recorder.meeting, &reason),
    };
    ports.announcer.announce(&event);
}

fn failed(meeting: i64, reason: &str) -> Value {
    json!({"meeting": "final_transcript_failed", "id": meeting, "reason": reason})
}

fn final_lines(recorder: &Recorder, ports: &mut Ports) -> Result<usize, String> {
    let window = (recorder.started_at, recorder.heard_until);
    let heard = ports.final_transcriber.transcribe(window.0, window.1)?;
    let lines: Vec<Line> = heard
        .into_iter()
        .map(|utterance| named(recorder, utterance))
        .collect();
    let kept = ports.archive.keep_final_lines(recorder.meeting, &lines);
    kept.map(|()| lines.len())
        .map_err(|failure| failure.to_string())
}

fn unnamed(heard: HeardUtterance) -> Line {
    Line {
        started_at: heard.started_at,
        ended_at: heard.ended_at,
        source: heard.source,
        text: heard.text,
        ..Line::default()
    }
}

fn named(recorder: &Recorder, heard: HeardUtterance) -> Line {
    let speaker = speaker_of(recorder, &heard);
    Line {
        speaker_source: speaker.as_ref().map(|_| SpeakerSource::Captions),
        speaker,
        audience: audience_of(recorder, &heard),
        meeting: Some(recorder.meeting),
        ..unnamed(heard)
    }
}
