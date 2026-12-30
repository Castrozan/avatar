use std::collections::HashMap;
use std::io;

use serde::Deserialize;

const SETTINGS: &str = include_str!("../settings.json");

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub decides_on_this_machine: bool,
}

pub fn settings_of(machine: &str) -> io::Result<Settings> {
    let machines: HashMap<String, Settings> = serde_json::from_str(SETTINGS)?;
    machines.get(machine).copied().ok_or_else(|| {
        io::Error::other(format!("replay/spoken-lines/settings.json has no {machine}"))
    })
}
