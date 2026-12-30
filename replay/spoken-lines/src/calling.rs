use std::io;

use avatar_routing::addressing::request::NOBODY;
use avatar_routing::hearing::wake_phrase::WakeMatch;
use avatar_routing::names::vocabulary::Vocabulary;
use avatar_wake::addressing::{AddressingState, VoiceAddressing};
use serde_json::{Value, json};

use crate::judging::lowest_confidence;
use crate::past::{Past, PastCall};
use crate::question::{described, part};
use crate::room::{Reply, Room};
use crate::settings::Settings;

pub struct Calling<'a> {
    past: &'a Past,
    room: Room<'a>,
    vocabulary: Option<Vocabulary>,
}

impl<'a> Calling<'a> {
    pub fn new(past: &'a Past, settings: Settings, vocabulary: Option<Vocabulary>) -> Self {
        Self {
            past,
            room: Room::new(past, settings),
            vocabulary,
        }
    }

    pub fn into_vocabulary(self) -> Option<Vocabulary> {
        self.vocabulary
    }

    pub fn answer(&mut self) -> io::Result<Value> {
        let Some((call, earlier)) = self.past.heard.split_last() else {
            return Err(io::Error::other("a past input holds no call"));
        };
        let mut state = AddressingState::default();
        self.room.empty(true);
        for before in earlier {
            state = self.heard(before, state, Reply::certain(NOBODY)).1;
        }
        self.room.empty(false);
        let found = self.heard(call, state.clone(), Reply::certain(NOBODY)).0;
        let reported = self.room.take_reported();
        let Some(asked) = self.room.take_asked() else {
            let verdict = found.map_or_else(|| ignored(reported), |wake| woke(&wake));
            return Ok(json!({"call": part(&verdict, "")}));
        };
        let question = described(self.past, &asked);
        let mut verdict = "asked".to_owned();
        for name in asked.choices().into_iter().filter(|name| *name != NOBODY) {
            let from = lowest_confidence(name, |reply| {
                self.heard(call, state.clone(), reply).0.is_some()
            });
            verdict += &format!(",{}-from-{from}", dashed(name));
        }
        verdict += &format!(",wording-{}", question.wording);
        Ok(json!({"call": part(&verdict, &question.everything)}))
    }

    fn heard(
        &mut self,
        call: &PastCall,
        state: AddressingState,
        reply: Reply,
    ) -> (Option<WakeMatch>, AddressingState) {
        self.room.prepare(call.ended, "", reply);
        let state = AddressingState {
            vocabulary: self.vocabulary.take(),
            ..state
        };
        let mut addressing = VoiceAddressing::resume(&self.room, &self.room, state);
        let found = addressing.wake_match(&call.line());
        let mut state = addressing.into_state();
        self.vocabulary = state.vocabulary.take();
        (found, state)
    }
}

fn woke(wake: &WakeMatch) -> String {
    format!("woke-{}", dashed(&wake.session.servant))
}

fn ignored(reported: Option<String>) -> String {
    let reason = reported.unwrap_or_default();
    format!("ignored-{}", dashed(reason.trim_start_matches("Ignored wake: ")))
}

fn dashed(words: &str) -> String {
    words.replace(' ', "-")
}
