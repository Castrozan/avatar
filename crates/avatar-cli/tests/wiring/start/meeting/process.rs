use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;

use serde_json::Value;

use super::browser::{BROWSER_PATH, FakeCall};
use crate::Machine;

const EVENT_LIMIT: Duration = Duration::from_secs(30);
const LISTEN_PROGRAM: &str = r#"[ "$1" = listen ] || exit 1
shift
state="${0%/*}/../listening"
echo "$@" >> "${0%/*}/../listen.log"
case "$1" in
start) echo true > "$state" ;;
stop) echo false > "$state" ;;
status)
  heard=false
  [ -e "$state" ] && read -r heard < "$state"
  echo "{\"listening\": $heard, \"purpose\": \"meeting\"}" ;;
esac"#;

pub(super) struct Recording {
    child: Child,
    events: Receiver<Value>,
}

pub(super) fn machine_without_a_browser() -> Result<Machine, Box<dyn Error>> {
    Machine::with_tools(&[("avatar", LISTEN_PROGRAM)])
}

pub(super) fn machine_in_a_call(call: &FakeCall) -> Result<Machine, Box<dyn Error>> {
    let machine = machine_without_a_browser()?;
    fs::create_dir_all(machine.path("browser"))?;
    let active_port = format!("{}\n{BROWSER_PATH}\n", call.port);
    fs::write(machine.path("browser/DevToolsActivePort"), active_port)?;
    Ok(machine)
}

pub(super) fn meeting_command(machine: &Machine, arguments: &[&str]) -> Command {
    let mut command = machine.command(arguments);
    command.env("AVATAR_MEETING_BROWSER_DIRECTORY", machine.path("browser"));
    command
}

pub(super) fn start_arguments() -> [&'static str; 6] {
    ["meeting", "start", "--language", "pt", "--poll", "0.2"]
}

pub(super) fn start_meeting(machine: &Machine) -> Result<Recording, Box<dyn Error>> {
    start_command(meeting_command(machine, &start_arguments()))
}

pub(super) fn start_command(mut command: Command) -> Result<Recording, Box<dyn Error>> {
    let mut child = command.stdout(Stdio::piped()).spawn()?;
    let stdout = child.stdout.take();
    let events = events_of(stdout.ok_or("the meeting has no standard output")?);
    Ok(Recording { child, events })
}

fn events_of(stdout: ChildStdout) -> Receiver<Value> {
    let (sender, events) = mpsc::channel();
    thread::spawn(move || forward_events(stdout, &sender));
    events
}

fn forward_events(stdout: ChildStdout, sender: &Sender<Value>) {
    let lines = BufReader::new(stdout).lines().map_while(Result::ok);
    let mut events = lines.filter_map(|line| serde_json::from_str(&line).ok());
    let _ = events.try_for_each(|event| sender.send(event));
}

fn named(event: Option<&Value>, name: &str) -> bool {
    event.is_some_and(|event| event["meeting"] == name)
}

pub(super) fn events_until(recording: &Recording, name: &str) -> Vec<Value> {
    let mut seen = Vec::new();
    while !named(seen.last(), name)
        && let Ok(event) = recording.events.recv_timeout(EVENT_LIMIT)
    {
        seen.push(event);
    }
    seen
}

pub(super) struct Ended {
    pub(super) event: Value,
    pub(super) code: Option<i32>,
}

pub(super) fn ended(mut recording: Recording) -> Result<Ended, Box<dyn Error>> {
    let event = events_until(&recording, "ended").pop().unwrap_or_default();
    if event["meeting"] != "ended" {
        recording.child.kill()?;
    }
    let code = recording.child.wait()?.code();
    Ok(Ended { event, code })
}
