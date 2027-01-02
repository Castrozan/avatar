use std::thread;
use std::time::Duration;

use avatar_adapters::clock::{monotonic_seconds, wall_seconds};
use avatar_adapters::commands::{Programs, TalkProcess};
use avatar_adapters::decisions::CONVERSATION_PATIENCE;
use avatar_adapters::dictations::finished_between;
use avatar_conversation::talk::surfaces::discord::listener_left_the_call;
use avatar_floor::quiet::Seat;
use avatar_routing::addressing::decision::{CLOUD_FLOORS, ConfidenceFloors, LOCAL_FLOORS};
use avatar_routing::names::session::Session;
use avatar_transcript::archive::ports::UtteranceKeeper;
use avatar_transcript::archive::utterance::HeardUtterance;
use avatar_wake::addressing::{DecisionUnavailable, Dictation, HeldKeys, Phase, answers};
use avatar_wake::arbitration::pane_moves::AgentPane;
use avatar_wake::listener::{Boundary, BoundaryFailure, SpokenLine, WakeEffects};
use serde_json::Value;

use super::Machine;
use super::claims::{claimed_at_servant_machine, claimed_here};
use super::commands::{exit_status, on_host, unavailable};
use super::sessions::{agent_panes, local_sessions};
use super::transcriber::transcribed;
use crate::support::opening::{begin_opening, end_opening};
use crate::support::wake_log::{report_to_log, utc_timestamp};

const COMMAND_SECONDS: u64 = 120;

const fn alert_words(line: &str) -> [&str; 8] {
    if cfg!(target_os = "macos") {
        [
            "/usr/bin/osascript",
            "-e",
            "on run arguments",
            "-e",
            "display notification (item 1 of arguments) with title \"Avatar\" sound name \"Basso\"",
            "-e",
            "end run",
            line,
        ]
    } else {
        [
            "notify-send",
            "--app-name",
            "Avatar",
            "--urgency",
            "critical",
            "--",
            "Avatar",
            line,
        ]
    }
}

fn agent_command(host: Option<&str>, words: &[&str]) -> Boundary<i32> {
    exit_status(&on_host(host, words), COMMAND_SECONDS).map_err(|error| unavailable(&error))
}

pub(super) fn prompted(pane: &str, text: &str, host: Option<&str>) -> Boundary<bool> {
    let words = ["a2a", "send", "--sender", "voice", pane, text];
    agent_command(host, &words).map(|code| code == 0)
}

pub(super) fn notified(pane: &str, text: &str, host: Option<&str>) -> Boundary<()> {
    let words = ["a2a", "notify", "--sender", "voice", pane, text];
    let code = agent_command(host, &words)?;
    if code == 0 {
        return Ok(());
    }
    Err(BoundaryFailure::Unavailable(format!(
        "a2a notify exited with status {code}"
    )))
}

pub(super) fn alerted(line: &str) {
    report_to_log(line);
    if !matches!(agent_command(None, &alert_words(line)), Ok(0)) {
        report_to_log("Could not show the alert on the screen");
    }
}

impl WakeEffects for Machine {
    fn sessions(&self) -> Vec<Session> {
        let local = local_sessions(self.configuration().programs.focus_provider);
        avatar_wake::peer::listing::sessions_everywhere(&local, &self.peers.sessions())
    }

    fn discord_call_host(&self) -> Option<String> {
        self.peers.discord_call_host()
    }

    fn open_seat(&self) -> Option<Seat> {
        self.open_conversation_seat()
    }

    fn discord_call_ended(&self) -> bool {
        listener_left_the_call(&mut TalkProcess::new(Programs::on_path()))
    }

    fn transcribe(&self, segment: &[u8]) -> Boundary<String> {
        transcribed(&self.runtime, &self.transcriber, segment).map_err(BoundaryFailure::Unavailable)
    }

    fn decide(
        &self,
        phase: Phase,
        input: &Value,
        questions: &Value,
    ) -> Result<Value, DecisionUnavailable> {
        let decisions = match phase {
            Phase::Wake => self.decisions.clone(),
            Phase::Conversation => self.decisions.within(CONVERSATION_PATIENCE),
        };
        answers(&decisions, input, questions)
    }

    fn dictations(&self, since: f64, until: f64) -> Vec<Dictation> {
        if !self.decides_on_this_machine() {
            return Vec::new();
        }
        finished_between(since, until).unwrap_or_else(|error| {
            self.report(&format!("Could not read the Hex dictations: {error}"));
            Vec::new()
        })
    }

    fn confidence_floors(&self) -> ConfidenceFloors {
        if self.decides_on_this_machine() {
            LOCAL_FLOORS
        } else {
            CLOUD_FLOORS
        }
    }

    fn claim_wake(&self, session: &Session, heard_within: f64) -> bool {
        let room = self.room_name().unwrap_or_default();
        match session.host {
            Some(_) => claimed_at_servant_machine(session, &room, heard_within),
            None => claimed_here(self, session, &room),
        }
    }

    fn prompt_now(&self, pane: &str, text: &str, host: Option<&str>) -> Boundary<bool> {
        prompted(pane, text, host)
    }

    fn notify_at_idle(&self, pane: &str, text: &str, host: Option<&str>) -> Boundary<()> {
        notified(pane, text, host)
    }

    fn hand_over(&self, line: SpokenLine) {
        self.outbox.put(line);
    }

    fn agent_panes(&self) -> Option<Vec<AgentPane>> {
        agent_panes()
    }

    fn begin_opening(&self) -> Boundary<()> {
        begin_opening(&self.directory)
            .map_err(|error| BoundaryFailure::Unavailable(error.to_string()))
    }

    fn end_opening(&self) {
        end_opening(&self.directory);
    }

    fn speaks_first(&self) -> bool {
        crate::initiative::is_on()
    }

    fn close_conversation(&self) {
        drop(agent_command(None, &["avatar", "close"]));
    }

    fn keep(&self, utterance: &HeardUtterance) -> Boundary<()> {
        let kept = self.archive.keep(utterance);
        kept.map(drop)
            .map_err(|error| BoundaryFailure::Unavailable(error.to_string()))
    }

    fn held_keys(&self, from: f64, to: f64) -> HeldKeys {
        self.keyboard.held_between(from, to)
    }

    fn prepare_to_decide(&self, phase: Phase) {
        if phase == Phase::Conversation || !self.decides_on_this_machine() {
            self.decisions.warm();
        }
    }

    fn report(&self, line: &str) {
        report_to_log(line);
    }

    fn alert(&self, line: &str) {
        alerted(line);
    }

    fn room_name(&self) -> Option<String> {
        self.configuration.machine.name.clone()
    }

    fn timestamp(&self) -> String {
        utc_timestamp()
    }

    fn now(&self) -> f64 {
        monotonic_seconds()
    }

    fn wall_seconds(&self) -> f64 {
        wall_seconds()
    }

    fn monotonic(&self) -> f64 {
        monotonic_seconds()
    }

    fn sleep(&self, seconds: f64) {
        self.pause(seconds);
    }

    fn pause(&self, seconds: f64) {
        thread::sleep(Duration::try_from_secs_f64(seconds).unwrap_or_default());
    }
}
