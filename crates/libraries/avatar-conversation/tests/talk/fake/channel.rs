use avatar_conversation::talk::TalkFailure;
use avatar_conversation::talk::ports::Channel;
use avatar_floor::channel::AddressedTo;
use serde_json::json;

use super::World;

impl World {
    pub(super) fn load_initial_members(&mut self) {
        let members = self.scenario_field("members").as_object().cloned();
        let cursors = members.unwrap_or_default().into_iter();
        self.members
            .extend(cursors.map(|(member, cursor)| (member, cursor.as_u64().unwrap_or_default())));
    }

    fn note_channel(&mut self, event: &str, member: &str, sequence: u64) {
        self.stamp(
            json!({"call": "channel", "event": event, "member": member, "sequence": sequence}),
        );
    }
}

fn addressed_of(entry: &serde_json::Value) -> Option<AddressedTo> {
    match (entry["kind"].as_str()?, entry["servant"].as_str()) {
        ("servant", Some(servant)) => Some(AddressedTo::Servant(servant.to_owned())),
        ("everyone", _) => Some(AddressedTo::Everyone),
        _ => Some(AddressedTo::Unknown),
    }
}

impl Channel for World {
    fn join(&mut self, member: &str, cursor: u64) -> Result<u64, TalkFailure> {
        self.note_channel("join", member, cursor);
        Ok(*self.members.entry(member.to_owned()).or_insert(cursor))
    }

    fn cursor(&mut self, member: &str) -> Result<Option<u64>, TalkFailure> {
        Ok(self.members.get(member).copied())
    }

    fn advance(&mut self, member: &str, sequence: u64) -> Result<(), TalkFailure> {
        self.note_channel("advance", member, sequence);
        self.members
            .get_mut(member)
            .into_iter()
            .for_each(|cursor| *cursor = (*cursor).max(sequence));
        Ok(())
    }

    fn leave(&mut self, member: &str) -> Result<usize, TalkFailure> {
        self.note_channel("leave", member, 0);
        self.members.remove(member);
        Ok(self.members.len())
    }

    fn addressed_to(&mut self, sequence: u64) -> Result<Option<AddressedTo>, TalkFailure> {
        let recorded = self.scenario_field("addressed")[sequence.to_string()].clone();
        let entry = self.timeline(&recorded, &recorded);
        Ok(addressed_of(&entry))
    }
}
