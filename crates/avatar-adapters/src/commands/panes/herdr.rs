use std::time::Duration;

use serde_json::Value;

use crate::commands::programs::Programs;
use crate::process::run_captured;

const PANE_LIST_TIMEOUT: Duration = Duration::from_secs(2);

pub struct Herdr {
    programs: Programs,
}

impl Herdr {
    #[must_use]
    pub const fn new(programs: Programs) -> Self {
        Self { programs }
    }

    #[must_use]
    pub fn focused_pane(&self) -> Option<String> {
        let command = self.programs.words(&["herdr", "pane", "list"]);
        let captured = run_captured(&command, &[], PANE_LIST_TIMEOUT).ok()?;
        focused_in(&captured.stdout).filter(|_| captured.succeeded())
    }
}

fn focused_in(stdout: &[u8]) -> Option<String> {
    let document = serde_json::from_slice::<Value>(stdout).ok()?;
    let panes = document.pointer("/result/panes")?.as_array()?;
    let focused = panes
        .iter()
        .find(|pane| pane.get("focused") == Some(&Value::Bool(true)));
    Some(focused?.get("pane_id")?.as_str()?.to_owned())
}
