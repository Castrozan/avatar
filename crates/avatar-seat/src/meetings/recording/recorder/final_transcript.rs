use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::utterance::HeardUtterance;
use serde_json::{Value, json};

use super::super::ports::{FinalTranscriber, Ports};
use super::naming::{Name, names_of};
use super::spoken_turns::turns_of;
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
    let turns = voiced_turns(recorder, ports.final_transcriber)?;
    let named = turns.iter().zip(names_of(recorder, &turns));
    let lines: Vec<Line> = named
        .map(|(turn, name)| line_of(recorder, turn, name))
        .collect();
    let kept = ports.archive.keep_final_lines(recorder.meeting, &lines);
    kept.map_err(|failure| failure.to_string())?;
    Ok(lines.len())
}

fn voiced_turns(
    recorder: &Recorder,
    transcriber: &mut dyn FinalTranscriber,
) -> Result<Vec<HeardUtterance>, String> {
    let heard = transcriber.transcribe(recorder.started_at, recorder.heard_until)?;
    let turns = heard
        .into_iter()
        .flat_map(|heard| turns_of(recorder, heard));
    let voiced = turns.map(|turn| HeardUtterance {
        voice: transcriber.voice_in(&turn),
        ..turn
    });
    Ok(voiced.collect())
}

fn unnamed(turn: &HeardUtterance) -> Line {
    Line {
        started_at: turn.started_at,
        ended_at: turn.ended_at,
        source: turn.source.clone(),
        text: turn.text.clone(),
        ..Line::default()
    }
}

fn line_of(recorder: &Recorder, turn: &HeardUtterance, name: Option<Name>) -> Line {
    let (speaker, speaker_source) = name.unzip();
    Line {
        speaker,
        speaker_source,
        audience: audience_of(recorder, turn),
        meeting: Some(recorder.meeting),
        ..unnamed(turn)
    }
}
