use std::error::Error;
use std::fs;
use std::sync::atomic::Ordering;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::browser::{FakeCall, serve_call};
use super::meeting::{Ended, ended, events_until, machine_in_a_call, start_notes};
use crate::{Machine, TestResult};

pub(super) struct NotedCall {
    pub(super) machine: Machine,
    pub(super) opening: Vec<Value>,
    pub(super) ending: Ended,
}

fn entry(sequence: i64, source: &str, text: &str, time: f64) -> String {
    let entry = json!({"sequence": sequence, "time": time, "speech_ended": time,
        "source": source, "text": text, "speaker": null, "turn_finished": true});
    format!("{entry}\n")
}

fn hear_the_meeting(machine: &Machine) -> TestResult {
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64();
    let heard = [
        entry(1, "meeting", "Zibble, wobber!", now),
        entry(2, "meeting", "plonk farrow", now),
        entry(3, "human", "quix", now),
    ];
    fs::write(machine.runtime().join("transcript.jsonl"), heard.concat())?;
    Ok(())
}

type Followed = (Vec<Value>, Ended);

fn follow_until_the_call_ends(
    call: &FakeCall,
    machine: &Machine,
) -> Result<Followed, Box<dyn Error>> {
    let taking = start_notes(machine, "notes")?;
    let opening = events_until(&taking, "page_attached");
    hear_the_meeting(machine)?;
    events_until(&taking, "digest");
    call.left.store(true, Ordering::SeqCst);
    Ok((opening, ended(taking)?))
}

pub(super) fn noted_call() -> Result<NotedCall, Box<dyn Error>> {
    let call = serve_call()?;
    let machine = machine_in_a_call(&call)?;
    let (opening, ending) = follow_until_the_call_ends(&call, &machine)?;
    Ok(NotedCall {
        machine,
        opening,
        ending,
    })
}

fn lines_of(digest: &fs::DirEntry) -> Vec<Value> {
    let text = fs::read_to_string(digest.path()).unwrap_or_default();
    let lines = text
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok());
    lines.collect()
}

pub(super) fn digest_lines(machine: &Machine) -> Result<Vec<Value>, Box<dyn Error>> {
    let listed = fs::read_dir(machine.path("notes/digests"))?;
    let mut digests: Vec<fs::DirEntry> = listed.collect::<Result<_, _>>()?;
    digests.sort_by_key(fs::DirEntry::file_name);
    Ok(digests.iter().flat_map(lines_of).collect())
}

pub(super) fn fields<'lines>(lines: &'lines [Value], field: &str) -> Vec<&'lines Value> {
    lines.iter().filter_map(|line| line.get(field)).collect()
}
