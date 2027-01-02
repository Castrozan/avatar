use avatar_floor::channel::Spoken;
use serde_json::{Map, Value, json};

use super::SPEECH_TIMEOUT_SECONDS;
use super::turn::{remember_stopped_reply, withheld_reason, withhold};
use crate::talk::failure::TalkFailure;
use crate::talk::ports::exec::{check_status, run_unchecked};
use crate::talk::ports::{ActivityLog, Boundaries, Channel, Environment, Files, Subprocess};
use crate::talk::state::this_pane;
use crate::turn_taking::{WITHHELD_STATUS, WithheldReason, cut_off_complaint, outcome_stops_reply};
use crate::voice_turns::{acknowledgement, speech_moments, spoken_text};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletedSpeech {
    pub argv: Vec<String>,
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
    pub withheld: Option<WithheldReason>,
}

impl CompletedSpeech {
    fn withheld(argv: Vec<String>, line: &str, reason: WithheldReason) -> Self {
        Self {
            argv,
            status: 0,
            stdout: format!("{line}\n"),
            stderr: String::new(),
            withheld: Some(reason),
        }
    }

    pub fn check(&self) -> Result<(), TalkFailure> {
        check_status(&self.argv, self.status)
    }

    #[must_use]
    pub fn complaint(&self) -> Option<String> {
        if let Some(reason) = self.withheld {
            return Some(reason.complaint().to_owned());
        }
        let response = acknowledgement(&self.stdout)?;
        let stopped = outcome_stops_reply(response.get("status").and_then(Value::as_str));
        stopped.then(|| cut_off_complaint(response.get("heard").and_then(Value::as_str)))
    }

    #[must_use]
    pub fn status_text(&self) -> Option<String> {
        let response = acknowledgement(&self.stdout)?;
        response.get("status")?.as_str().map(str::to_owned)
    }
}

fn details_of<'key>(pairs: impl IntoIterator<Item = (&'key str, Value)>) -> Map<String, Value> {
    pairs
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect()
}

fn field(response: &Value, key: &str) -> Value {
    response.get(key).cloned().unwrap_or(Value::Null)
}

fn speech_details(invoked: f64, text: Option<&str>, response: &Value) -> Map<String, Value> {
    let fixed = [
        ("invoked", json!(invoked)),
        ("text", json!(text)),
        ("status", field(response, "status")),
        ("source", field(response, "source")),
    ];
    let moments = speech_moments(response)
        .into_iter()
        .map(|(moment, seconds)| (moment.name(), json!(seconds)));
    details_of(fixed.into_iter().chain(moments))
}

fn report_spoken(
    boundary: &mut (impl ActivityLog + Environment),
    invoked: f64,
    argv: &[String],
    stdout: &str,
) {
    let response = acknowledgement(stdout).unwrap_or_else(|| json!({}));
    let pane = this_pane(boundary);
    boundary.report_speech(
        pane.as_deref(),
        &speech_details(invoked, spoken_text(argv), &response),
    );
}

fn note_what_is_said(
    boundary: &mut (impl Channel + Environment),
    argv: &[String],
    invoked: f64,
) -> Result<(), TalkFailure> {
    let (Some(pane), Some(text)) = (this_pane(boundary), spoken_text(argv)) else {
        return Ok(());
    };
    boundary.note_spoken(&Spoken {
        pane,
        at: invoked,
        text: text.to_owned(),
    })
}

pub(super) fn spoken(
    boundary: &mut (impl Subprocess + ActivityLog + Channel + Environment),
    argv: Vec<String>,
    invoked: f64,
) -> Result<CompletedSpeech, TalkFailure> {
    note_what_is_said(boundary, &argv, invoked)?;
    let output = run_unchecked(boundary, &argv, Some(SPEECH_TIMEOUT_SECONDS))?;
    report_spoken(boundary, invoked, &argv, &output.stdout);
    Ok(CompletedSpeech {
        argv,
        status: output.status,
        stdout: output.stdout,
        stderr: output.stderr,
        withheld: None,
    })
}

fn withheld_speech(
    boundary: &mut (impl Files + ActivityLog + Environment),
    argv: Vec<String>,
    reason: WithheldReason,
    invoked: f64,
) -> CompletedSpeech {
    let line = withhold(boundary, reason);
    let details = details_of([
        ("invoked", json!(invoked)),
        ("status", json!(WITHHELD_STATUS)),
        ("reason", json!(reason.as_str())),
    ]);
    boundary.report_speech(this_pane(boundary).as_deref(), &details);
    CompletedSpeech::withheld(argv, &line, reason)
}

pub fn spoken_in_turn(
    boundary: &mut impl Boundaries,
    argv: Vec<String>,
) -> Result<CompletedSpeech, TalkFailure> {
    let invoked = boundary.wall();
    if let Some(reason) = withheld_reason(boundary)? {
        return Ok(withheld_speech(boundary, argv, reason, invoked));
    }
    let completed = spoken(boundary, argv, invoked)?;
    if outcome_stops_reply(completed.status_text().as_deref()) {
        remember_stopped_reply(boundary);
    }
    Ok(completed)
}
