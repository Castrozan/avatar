use avatar_transcript::archive::error::ArchiveResult;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::MeetingRecorder;
use avatar_transcript::archive::utterance::HeardUtterance;
use serde_json::{Value, json};

use super::super::ports::Ports;
use super::naming::{name_of, turns_of};
use super::utterances::audience_of;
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
    let kept = keep_named(recorder, ports.archive, heard);
    kept.map_err(|failure| failure.to_string())
}

fn keep_named(
    recorder: &Recorder,
    archive: &dyn MeetingRecorder,
    heard: Vec<HeardUtterance>,
) -> ArchiveResult<usize> {
    let live = archive.named_lines(recorder.meeting)?;
    let heard = heard.into_iter();
    let turns = heard.flat_map(|heard| turns_of(recorder, heard));
    let lines: Vec<Line> = turns.map(|turn| named(recorder, &live, turn)).collect();
    archive.keep_final_lines(recorder.meeting, &lines)?;
    Ok(lines.len())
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

fn named(recorder: &Recorder, live: &[Line], heard: HeardUtterance) -> Line {
    let (speaker, speaker_source) = name_of(recorder, live, &heard).unzip();
    Line {
        speaker,
        speaker_source,
        audience: audience_of(recorder, &heard),
        meeting: Some(recorder.meeting),
        ..unnamed(heard)
    }
}
