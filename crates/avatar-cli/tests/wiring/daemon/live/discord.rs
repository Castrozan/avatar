use std::error::Error;
use std::fs;
use std::io::{self, Read};
use std::os::unix::net::UnixListener;
use std::process::Output;
use std::thread::{self, JoinHandle};

use avatar_live::session::{Situation, instructions};
use serde_json::json;

use super::server::MockLive;
use super::{A2A, live_machine_with, spawn_live};
use crate::{Machine, TestResult, text};

pub(super) const HEARD_THEN_HELD: &str = "head -c 3200 /dev/zero; exec sleep 600";
const CALL_OVER: &str = "exit 0";
pub(super) const STREAM_REQUEST: &[u8] = b"{\"command\":\"stream\",\"rate\":24000}\n";
const SPOKEN_BYTES: usize = 4800;
const IN_THE_CALL: Situation<'static> = Situation {
    taking_over: false,
    in_a_call: true,
    brief: None,
};

pub(super) fn in_a_call(capture: &str) -> Result<Machine, Box<dyn Error>> {
    let machine = live_machine_with(A2A)?;
    let avatar = format!("[ \"$1 $2\" = \"discord-voice capture\" ] || exit 0\n{capture}");
    machine.install("avatar", &avatar)?;
    let configuration = machine.runtime().join("listener.json");
    fs::write(configuration, r#"{"seat":"discord"}"#)?;
    Ok(machine)
}

fn carried(listener: &UnixListener) -> Vec<u8> {
    let mut received = Vec::new();
    let accepted = listener.accept();
    let _ = accepted.map(|(mut stream, _)| stream.read_to_end(&mut received));
    received
}

pub(super) fn bridge(machine: &Machine) -> io::Result<JoinHandle<Vec<u8>>> {
    let listener = UnixListener::bind(machine.runtime().join("discord-voice.sock"))?;
    Ok(thread::spawn(move || carried(&listener)))
}

pub(super) fn session(machine: &Machine, server: &MockLive) -> io::Result<Output> {
    let endpoint = format!("http://{}", server.address);
    spawn_live(machine, &endpoint)?.wait_with_output()
}

#[test]
fn a_discord_seat_speaks_into_the_call_and_hears_it() -> TestResult {
    let machine = in_a_call(HEARD_THEN_HELD)?;
    let bridge = bridge(&machine)?;
    let server = MockLive::start()?;
    let output = session(&machine, &server)?;
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    let voice = bridge.join().map_err(|_| "the fake bridge failed")?;
    assert!(voice.starts_with(STREAM_REQUEST));
    assert_eq!(voice.len(), STREAM_REQUEST.len() + SPOKEN_BYTES);
    assert!(server.heard().streamed_audio());
    Ok(())
}

#[test]
fn a_discord_seat_starts_the_live_voice_with_the_call_policy() -> TestResult {
    let machine = in_a_call(HEARD_THEN_HELD)?;
    let _bridge = bridge(&machine)?;
    let server = MockLive::start()?;
    session(&machine, &server)?;
    let sent = server.heard().instructions();
    assert_eq!(sent, json!(instructions(IN_THE_CALL)));
    Ok(())
}

#[test]
fn a_call_that_ends_closes_the_live_voice_without_a_failure() -> TestResult {
    let machine = in_a_call(CALL_OVER)?;
    let _bridge = bridge(&machine)?;
    let output = session(&machine, &MockLive::start()?)?;
    assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
    Ok(())
}

#[test]
fn a_discord_seat_without_a_bridge_fails_naming_it() -> TestResult {
    let machine = in_a_call(HEARD_THEN_HELD)?;
    let output = session(&machine, &MockLive::start()?)?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("Discord bridge"));
    Ok(())
}
