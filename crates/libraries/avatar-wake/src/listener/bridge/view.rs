use avatar_floor::addressee::Addressee;
use avatar_floor::channel::Spoken;
use avatar_floor::quiet::Seat;
use avatar_routing::addressing::decision::ConfidenceFloors;
use avatar_routing::names::session::Session;
use serde_json::Value;

use super::View;
use crate::addressing::{
    AddressingBoundaries, DecisionUnavailable, Dictation, Phase, Reply, SessionSource,
};
use crate::arbitration::room_holding::HoldingBoundaries;
use crate::listener::records::report_addressing;

impl SessionSource for View<'_> {
    fn known_sessions(&self) -> Vec<Session> {
        self.known()
    }

    fn refreshed_sessions(&self) -> Vec<Session> {
        self.refresh()
    }
}

impl View<'_> {
    fn only_member(&self) -> Option<Addressee> {
        let joined = self.boundaries.seat.sessions_to_tell(u64::MAX).ok()?;
        let [member] = joined.as_slice() else {
            return None;
        };
        let session = self
            .known()
            .into_iter()
            .find(|session| session.pane == member.pane)?;
        Some(Addressee {
            pane: session.pane,
            servant: session.servant,
            heard_through: 0,
            host: session.host,
        })
    }
}

fn named(spoken: Vec<Spoken>, sessions: &[Session]) -> Vec<Reply> {
    spoken
        .into_iter()
        .filter_map(|said| {
            let session = sessions.iter().find(|session| session.pane == said.pane)?;
            Some(Reply {
                at: said.at,
                servant: session.servant.clone(),
                text: said.text,
            })
        })
        .collect()
}

impl AddressingBoundaries for View<'_> {
    fn addressee(&self) -> Option<Addressee> {
        let held = self.boundaries.seat.addressee().ok().flatten();
        held.or_else(|| self.only_member())
    }

    fn open_seat(&self) -> Option<Seat> {
        self.boundaries.effects.open_seat()
    }

    fn now(&self) -> f64 {
        self.boundaries.effects.now()
    }

    fn decide(
        &self,
        phase: Phase,
        input: &Value,
        questions: &Value,
    ) -> Result<Value, DecisionUnavailable> {
        self.boundaries.effects.decide(phase, input, questions)
    }

    fn dictations(&self, since: f64, until: f64) -> Vec<Dictation> {
        self.boundaries.effects.dictations(since, until)
    }

    fn replies(&self, since: f64, until: f64) -> Vec<Reply> {
        match self.boundaries.seat.spoken(since, until) {
            Ok(spoken) if spoken.is_empty() => Vec::new(),
            Ok(spoken) => named(spoken, &self.known()),
            Err(failure) => {
                let line = format!("Could not read what was said aloud: {}", failure.message());
                self.boundaries.effects.report(&line);
                Vec::new()
            }
        }
    }

    fn confidence_floors(&self) -> ConfidenceFloors {
        self.boundaries.effects.confidence_floors()
    }

    fn report_text(&self, text: &str) {
        self.boundaries.effects.report(text);
    }

    fn report_record(&self, record: &Value) {
        report_addressing(self.boundaries.effects, record);
    }
}

impl HoldingBoundaries for View<'_> {
    fn discord_call_host(&self) -> Option<String> {
        self.boundaries.effects.discord_call_host()
    }

    fn now(&self) -> f64 {
        self.boundaries.effects.now()
    }

    fn claim_wake(&self, session: &Session, heard_within: f64) -> bool {
        self.boundaries.effects.claim_wake(session, heard_within)
    }

    fn report(&self, text: &str) {
        self.boundaries.effects.report(text);
    }
}
