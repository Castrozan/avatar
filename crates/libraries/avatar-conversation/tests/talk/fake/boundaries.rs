use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::{
    ActivityLog, AgentPane, ConsumerLock, Desktop, Floor, ListenerSession, ListeningRequest,
};
use avatar_floor::addressee::Addressee;
use avatar_listening::conversation_state::ListenerPurpose;
use serde_json::{Map, Value, json};

use super::World;

const BUSY_MESSAGE: &str = "Another avatar hear, ask or follow is already listening";

fn purpose_name(purpose: ListenerPurpose) -> &'static str {
    match purpose {
        ListenerPurpose::Conversation => "conversation",
        ListenerPurpose::Meeting => "meeting",
        ListenerPurpose::Live => "live",
    }
}

fn acquire_consumer(world: &mut World, member: &str) -> Result<(), TalkFailure> {
    let busy = world.scenario_field("consumer_busy") == &Value::Bool(true);
    if !busy {
        world.stamp(json!({"call": "consumer", "event": "acquire", "member": member}));
    }
    busy.then(|| TalkFailure::new(BUSY_MESSAGE))
        .map_or(Ok(()), Err)
}

impl ListenerSession for World {
    fn begin_listening(&mut self, request: &ListeningRequest) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "begin_listening", "purpose": purpose_name(request.purpose),
            "sources": {"human": request.human_source}, "settings": Value::Object(request.settings.clone())}));
        self.scripted("calls", "begin_listening").map(|_| ())
    }

    fn erase_session_records(&mut self) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "erase_session_records"}));
        self.scripted("calls", "erase_session_records").map(|_| ())
    }
}

impl Floor for World {
    fn give_the_room_to(&mut self, addressee: &Addressee) -> Result<(), TalkFailure> {
        self.stamp(
            json!({"call": "give_the_room_to", "pane": addressee.pane, "servant": addressee.servant,
            "heard_through": addressee.heard_through, "host": addressee.host}),
        );
        self.scripted("calls", "give_the_room_to").map(|_| ())
    }

    fn release_the_room(&mut self) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "release_the_room"}));
        self.scripted("calls", "release_the_room").map(|_| ())
    }

    fn hand_to_remote_agent(&mut self, agent: &AgentPane) -> Result<bool, TalkFailure> {
        self.stamp(json!({"call": "hand_to_remote_agent", "host": agent.host, "pane": agent.pane}));
        self.scripted("calls", "hand_to_remote_agent").map(|_| true)
    }
}

impl ActivityLog for World {
    fn report_talk(&mut self, action: &str, pane: Option<&str>) {
        self.stamp(json!({"call": "report_talk", "action": action, "pane": pane}));
    }

    fn report_speech(&mut self, pane: Option<&str>, details: &Map<String, Value>) {
        self.stamp(json!({"call": "report_speech", "pane": pane, "details": details}));
    }
}

impl ConsumerLock for World {
    fn acquire(&mut self, member: &str) -> Result<(), TalkFailure> {
        acquire_consumer(self, member)
    }

    fn release(&mut self) {
        self.stamp(json!({"call": "consumer", "event": "release"}));
    }
}

impl Desktop for World {
    fn present_avatar_window(&mut self) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "present_avatar_window"}));
        self.scripted("calls", "present_avatar_window").map(|_| ())
    }

    fn hide_avatar_window(&mut self) -> Result<(), TalkFailure> {
        self.stamp(json!({"call": "hide_avatar_window"}));
        self.scripted("calls", "hide_avatar_window").map(|_| ())
    }
}
