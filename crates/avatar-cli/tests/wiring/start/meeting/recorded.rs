use std::error::Error;
use std::fs;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use avatar_adapters::archive::SqliteArchive;
use avatar_transcript::archive::line::Line;
use avatar_transcript::archive::ports::{ArchiveReader, UtteranceKeeper};
use avatar_transcript::archive::query::{MeetingChoice, Query};
use avatar_transcript::archive::utterance::HeardUtterance;
use serde_json::Value;

use super::browser::{FakeCall, serve_call};
use super::process::{Ended, ended, events_until, machine_in_a_call, start_meeting};
use crate::{Machine, TestResult};

const CAPTURE_LIMIT: Duration = Duration::from_secs(10);

pub(super) struct RecordedCall {
    pub(super) machine: Machine,
    pub(super) opening: Vec<Value>,
    pub(super) ending: Ended,
}

pub(super) fn archive_of(machine: &Machine) -> Result<SqliteArchive, Box<dyn Error>> {
    Ok(SqliteArchive::open(
        &machine.path("state/avatar/transcript.sqlite"),
    )?)
}

fn utterance(source: &str, text: &str, time: f64) -> HeardUtterance {
    HeardUtterance {
        started_at: time,
        ended_at: time,
        source: source.to_owned(),
        text: text.to_owned(),
        voice: None,
    }
}

fn heard_in_the_meeting(now: f64) -> [HeardUtterance; 3] {
    [
        utterance("meeting", "Zibble, wobber!", now),
        utterance("meeting", "plonk farrow", now),
        utterance("human", "quix", now),
    ]
}

pub(super) fn hear_the_meeting(machine: &Machine) -> TestResult {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64();
    let archive = archive_of(machine)?;
    let heard = heard_in_the_meeting(now);
    heard
        .iter()
        .try_for_each(|heard| archive.keep(heard).map(drop))?;
    Ok(())
}

pub(super) fn names_of(events: &[Value]) -> Vec<&Value> {
    events.iter().map(|event| &event["meeting"]).collect()
}

fn wait_for_the_capture(machine: &Machine, id: &Value) {
    let directory = machine.path(&format!("state/avatar/captures/{id}"));
    let taken = || fs::read_dir(&directory).is_ok_and(|mut files| files.next().is_some());
    let deadline = Instant::now() + CAPTURE_LIMIT;
    while !taken() && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
}

type Followed = (Vec<Value>, Ended);

fn follow_until_the_call_ends(
    call: &FakeCall,
    machine: &Machine,
) -> Result<Followed, Box<dyn Error>> {
    let recording = start_meeting(machine)?;
    let opening = events_until(&recording, "page_attached");
    hear_the_meeting(machine)?;
    wait_for_the_capture(machine, &opening[0]["id"]);
    call.left.store(true, Ordering::SeqCst);
    Ok((opening, ended(recording)?))
}

pub(super) fn recorded_call() -> Result<RecordedCall, Box<dyn Error>> {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    let (opening, ending) = follow_until_the_call_ends(&call, &machine)?;
    Ok(RecordedCall {
        machine,
        opening,
        ending,
    })
}

pub(super) fn meeting_lines(machine: &Machine) -> Result<Vec<Line>, Box<dyn Error>> {
    let query = Query {
        meeting: Some(MeetingChoice::Latest),
        ..Query::last(50)
    };
    Ok(archive_of(machine)?.lines(&query)?)
}
