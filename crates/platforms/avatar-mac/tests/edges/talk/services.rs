use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::{
    ActivityLog, Channel, ConsumerLock, Desktop, Floor, Invocation, ListenerSession,
    ListeningRequest, ProcessFailure, ProcessOutput, RoomClaim, RoomClaims, Subprocess,
};
use avatar_floor::addressee::Addressee;
use avatar_floor::channel::AddressedTo;
use serde_json::{Map, Value};

use super::AgentPane;
use super::fake::{Fake, grant_the_floor};

fn program_of(invocation: &Invocation) -> String {
    let own_command = invocation.argv.first().is_some_and(|word| word == "avatar");
    let words: Vec<String> = invocation
        .argv
        .iter()
        .take(if own_command { 2 } else { 1 })
        .cloned()
        .collect();
    words.join(" ")
}

impl Subprocess for Fake {
    fn run(&mut self, invocation: &Invocation) -> Result<ProcessOutput, ProcessFailure> {
        self.ran.push(invocation.argv.clone());
        let program = program_of(invocation);
        grant_the_floor(self, &program);
        let (status, stdout) = self.outputs.get(&program).cloned().unwrap_or_default();
        Ok(ProcessOutput { status, stdout })
    }

    fn relay(&mut self, invocation: &Invocation) -> Result<i32, ProcessFailure> {
        let output = self.run(invocation)?;
        self.out.push_str(&output.stdout);
        Ok(output.status)
    }
}

impl Desktop for Fake {
    fn present_avatar_window(&mut self) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn hide_avatar_window(&mut self) -> Result<(), TalkFailure> {
        Ok(())
    }
}

impl ListenerSession for Fake {
    fn begin_listening(&mut self, request: &ListeningRequest) -> Result<(), TalkFailure> {
        self.begun.push(request.clone());
        self.files.insert(
            "listener.json".to_owned(),
            r#"{"purpose": "live"}"#.to_owned(),
        );
        Ok(())
    }

    fn erase_session_records(&mut self) -> Result<(), TalkFailure> {
        Ok(())
    }
}

impl Floor for Fake {
    fn give_the_room_to(&mut self, _addressee: &Addressee) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn release_the_room(&mut self) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn hand_to_remote_agent(&mut self, _agent: &AgentPane) -> Result<bool, TalkFailure> {
        Ok(false)
    }
}

impl RoomClaims for Fake {
    fn claim_the_room(&mut self, _pane: &str) -> Result<RoomClaim, TalkFailure> {
        Ok(RoomClaim::Granted)
    }
}

impl ActivityLog for Fake {
    fn report_talk(&mut self, _action: &str, _pane: Option<&str>) {}

    fn report_speech(&mut self, _pane: Option<&str>, _details: &Map<String, Value>) {}
}

impl ConsumerLock for Fake {
    fn acquire(&mut self, _member: &str) -> Result<(), TalkFailure> {
        Ok(())
    }

    fn release(&mut self) {}
}

impl Channel for Fake {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        Ok(*self.members.entry(member.to_owned()).or_insert(cursor))
    }

    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure> {
        Ok(self.members.get(member).copied())
    }

    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure> {
        self.members.insert(member.to_owned(), sequence);
        Ok(())
    }

    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure> {
        self.members.remove(member);
        Ok(self.members.len())
    }

    fn addressed_to(&mut self, _sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        Ok(None)
    }
}
