mod reach;

use std::error::Error;
use std::fs;
use std::process::{Command, Output};

use super::{Machine, TestResult, text};

pub(super) const STATUS: &str =
    "{\"open\": true, \"live\": false, \"seat\": \"room\", \"last_heard\": 0}";
const FORWARDED: &str = "-o BatchMode=yes -o ConnectTimeout=10 elsewhere env AVATAR_CALLER_HOLDS_INPUT=1 env HERDR_PANE_ID=p1 AVATAR_CALLER_HOST=here avatar say hi";
const OPENED: &str = "-o BatchMode=yes -o ConnectTimeout=10 chise avatar open --seat remote";

fn mac_configuration(name: &str) -> String {
    format!(
        r#"{{"machine": {{"role": "remote", "name": "{name}", "host": "chise", "browser_application": "/Applications/Chromium.app"}}}}"#
    )
}

pub(super) fn mac_machine(tools: &[(&str, &str)]) -> Result<Machine, Box<dyn Error>> {
    let machine = Machine::with_tools(tools)?;
    machine.configure(&mac_configuration("testroom"))?;
    Ok(machine)
}

pub(super) fn configured(machine: &Machine, arguments: &[&str]) -> Command {
    machine.command(arguments)
}

pub(super) fn mac_talk(machine: &Machine, arguments: &[&str]) -> Result<Output, Box<dyn Error>> {
    Ok(configured(machine, arguments).output()?)
}

pub(super) fn ssh_machine(ending: &str) -> Result<Machine, Box<dyn Error>> {
    let machine = mac_machine(&[])?;
    let log = machine.path("ssh.log");
    machine.install(
        "ssh",
        &format!("echo \"$@\" > {}\necho '{STATUS}'\n{ending}", log.display()),
    )?;
    Ok(machine)
}

pub(super) fn ssh_log(machine: &Machine) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(machine.path("ssh.log"))?
        .trim()
        .to_owned())
}

fn said_towards_another_room(machine: &Machine) -> Result<Output, Box<dyn Error>> {
    machine.configure(&mac_configuration("here"))?;
    let mut command = configured(machine, &["say", "hi"]);
    let said = command
        .env("AVATAR_ROOM", "elsewhere")
        .env("HERDR_PANE_ID", "p1");
    Ok(said.output()?)
}

#[test]
fn a_command_for_another_room_is_forwarded_and_its_status_is_returned() -> TestResult {
    let machine = ssh_machine("exit 7")?;
    let output = said_towards_another_room(&machine)?;
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(text(&output.stdout).trim(), STATUS);
    assert_eq!(ssh_log(&machine)?, FORWARDED);
    Ok(())
}

#[test]
fn opening_the_remote_seat_asks_the_avatar_host_and_prints_its_status() -> TestResult {
    let machine = ssh_machine("exit 0")?;
    let output = mac_talk(&machine, &["open", "--seat", "remote"])?;
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stdout).trim(), STATUS);
    assert_eq!(ssh_log(&machine)?, OPENED);
    Ok(())
}

#[test]
fn the_live_voice_opened_on_the_host_needs_an_agent_pane() -> TestResult {
    let machine = mac_machine(&[])?;
    let output = mac_talk(&machine, &["open", "--live", "--seat", "remote"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("must run from an agent's herdr pane or Rex block"));
    Ok(())
}

#[test]
fn a_conversation_on_a_mac_without_the_avatar_host_names_the_missing_setting() -> TestResult {
    let machine = Machine::with_tools(&[])?;
    machine.configure(r#"{"machine": {"role": "remote"}}"#)?;
    let output = machine.run(&["status"])?;
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output.stderr).contains("machine.host is not set"));
    Ok(())
}

#[test]
fn the_error_stream_of_the_room_is_shown_too() -> TestResult {
    let machine = mac_machine(&[("ssh", "echo refused >&2\nexit 1")])?;
    let mut command = configured(&machine, &["hear"]);
    let output = command.env("AVATAR_ROOM", "elsewhere").output()?;
    assert_eq!(
        (output.status.code(), text(&output.stderr).trim()),
        (Some(1), "refused")
    );
    Ok(())
}
