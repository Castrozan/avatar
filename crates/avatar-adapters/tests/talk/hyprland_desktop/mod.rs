use std::collections::HashMap;

use avatar_adapters::commands::present_avatar_window;
use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::{
    Clock, Invocation, ProcessFailure, ProcessOutput, Subprocess,
};
use serde_json::{Value, json};

mod hiding;
mod presenting;

pub(super) const CLIENTS_QUERY: &str = "hyprctl --instance 0 -j clients";
pub(super) const MONITORS_QUERY: &str = "hyprctl --instance 0 -j monitors";

#[derive(Default)]
pub(super) struct HyprlandFake {
    answers: HashMap<String, String>,
    pub(super) ran: Vec<String>,
    pub(super) now: f64,
}

impl HyprlandFake {
    pub(super) fn answering(queries: &[(&str, Value)]) -> Self {
        let answers = queries
            .iter()
            .map(|(query, answer)| ((*query).to_owned(), answer.to_string()))
            .collect();
        Self {
            answers,
            ..Self::default()
        }
    }
}

impl Subprocess for HyprlandFake {
    fn run(&mut self, invocation: &Invocation) -> Result<ProcessOutput, ProcessFailure> {
        let command = invocation.argv.join(" ");
        let stdout = self.answers.get(&command).cloned().unwrap_or_default();
        self.ran.push(command);
        Ok(ProcessOutput { status: 0, stdout })
    }

    fn relay(&mut self, invocation: &Invocation) -> Result<i32, ProcessFailure> {
        self.run(invocation).map(|output| output.status)
    }
}

impl Clock for HyprlandFake {
    fn monotonic(&self) -> f64 {
        self.now
    }

    fn wall(&self) -> f64 {
        self.now
    }

    fn sleep(&mut self, seconds: f64) {
        self.now += seconds;
    }
}

pub(super) fn avatar_window(floating: bool) -> Value {
    json!({"class": "avatar-browser", "title": "Avatar", "address": "0xa", "floating": floating})
}

pub(super) fn controls_window() -> Value {
    json!({"class": "avatar-browser", "title": "localhost_/controls.html", "address": "0xc", "floating": false})
}

pub(super) fn presented(clients: &[Value]) -> Result<HyprlandFake, TalkFailure> {
    let monitors = json!([{"focused": false}, {"focused": true, "activeWorkspace": {"id": 4}}]);
    let mut desktop =
        HyprlandFake::answering(&[(CLIENTS_QUERY, json!(clients)), (MONITORS_QUERY, monitors)]);
    present_avatar_window(&mut desktop)?;
    Ok(desktop)
}
