use std::fs;
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::{Machine, TestResult};

pub(super) const PANES: [&str; 2] = ["w1:p1", "w1:p2"];
pub(super) const PANES_LISTING: &str = r#"echo '{"result": {"panes": [{"pane_id": "w1:p1", "cwd": "/x"}, {"pane_id": "w1:p2", "cwd": "/y"}]}}'"#;
pub(super) const SERVANTS_LISTING: &str = r#"echo '{"a": {"paneId": "w1:p1", "servant": "Circe"}, "b": {"paneId": "w1:p2", "servant": "Medea"}}'"#;
const WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(50);

pub(super) struct Follower {
    child: Child,
    lines: Receiver<String>,
}

impl Follower {
    pub(super) fn heard(&self) -> Result<String, mpsc::RecvTimeoutError> {
        self.lines.recv_timeout(WAIT)
    }
}

impl Drop for Follower {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn lines_of(stdout: ChildStdout) -> Receiver<String> {
    let (sender, lines) = mpsc::channel();
    thread::spawn(move || {
        BufReader::new(stdout)
            .lines()
            .map_while(Result::ok)
            .try_for_each(|line| sender.send(line))
    });
    lines
}

pub(super) fn open_conversation() -> Result<Machine, Box<dyn std::error::Error>> {
    let machine = Machine::with_tools(&[("systemctl", "exit 0")])?;
    let record = r#"{"purpose": "conversation"}"#;
    fs::write(machine.runtime().join("listener.json"), record)?;
    Ok(machine)
}

fn spawn_follower(machine: &Machine, pane: &str) -> std::io::Result<Child> {
    machine
        .command(&["talk", "follow"])
        .env("HERDR_PANE_ID", pane)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
}

fn members(machine: &Machine) -> Option<Value> {
    let text = fs::read_to_string(machine.runtime().join("members.json")).ok()?;
    serde_json::from_str(&text).ok()
}

fn has_joined(machine: &Machine, pane: &str) -> bool {
    members(machine)
        .and_then(|joined| joined.get(pane).cloned())
        .is_some()
}

fn wait_until(condition: impl Fn() -> bool) -> TestResult {
    let deadline = Instant::now() + WAIT;
    while !condition() && Instant::now() <= deadline {
        thread::sleep(POLL);
    }
    condition()
        .then_some(())
        .ok_or_else(|| "condition not met in time".into())
}

pub(super) fn follow_as(
    machine: &Machine,
    pane: &str,
) -> Result<Follower, Box<dyn std::error::Error>> {
    let mut child = spawn_follower(machine, pane)?;
    let stdout = child.stdout.take().ok_or("follower has no stdout")?;
    wait_until(|| has_joined(machine, pane))?;
    Ok(Follower {
        child,
        lines: lines_of(stdout),
    })
}

pub(super) fn follow_everywhere(
    machine: &Machine,
) -> Result<Vec<Follower>, Box<dyn std::error::Error>> {
    PANES.iter().map(|pane| follow_as(machine, pane)).collect()
}

pub(super) fn transcribe(machine: &Machine, text: &str) -> TestResult {
    let line = format!("{{\"sequence\": 1, \"text\": \"{text}\"}}\n");
    fs::write(machine.runtime().join("transcript.jsonl"), line)?;
    Ok(())
}
