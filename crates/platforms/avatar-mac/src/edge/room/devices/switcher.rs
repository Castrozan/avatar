use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::direction::Direction;
use crate::edge::stage::run_capturing;
use crate::failure::Failure;

const SWITCH_TIMEOUT: Duration = Duration::from_secs(10);

fn unreadable_device(direction: Direction) -> Failure {
    Failure::runtime(&format!(
        "The current default {} device of this Mac has no unique identifier",
        direction.name()
    ))
}

fn switch(switcher: &Path, arguments: &[&str]) -> Result<String, Failure> {
    let owned: Vec<String> = arguments.iter().map(|word| (*word).to_owned()).collect();
    run_capturing(switcher, &owned, SWITCH_TIMEOUT)
}

fn identifier_of(printed: &str) -> Option<String> {
    let device: Value = serde_json::from_str(printed.trim()).ok()?;
    device["uid"].as_str().map(str::to_owned)
}

pub(super) fn current(switcher: &Path, direction: Direction) -> Result<String, Failure> {
    let printed = switch(switcher, &["-c", "-t", direction.name(), "-f", "json"])?;
    identifier_of(&printed).ok_or_else(|| unreadable_device(direction))
}

pub(super) fn select(switcher: &Path, direction: Direction, device: &str) -> Result<(), Failure> {
    switch(switcher, &["-t", direction.name(), "-u", device]).map(drop)
}
