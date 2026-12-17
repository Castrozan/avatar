use std::process::{Child, Stdio};

use super::archived::{assert_first_line, kept_within_a_minute};
use super::listener::sampled_machine;
use crate::{Machine, TestResult};

fn start_wake(machine: &Machine) -> std::io::Result<Child> {
    machine
        .command_with_system_tools(&["wake"])
        .stderr(Stdio::null())
        .spawn()
}

#[test]
fn the_wake_keeps_what_it_hears_in_the_archive_with_no_live_session() -> TestResult {
    let machine = sampled_machine()?;
    machine.install("systemctl", "exit 3")?;
    let mut child = start_wake(&machine)?;
    let kept = kept_within_a_minute(&machine);
    child.kill()?;
    child.wait()?;
    assert!(kept);
    assert_first_line(&machine, "room");
    Ok(())
}
